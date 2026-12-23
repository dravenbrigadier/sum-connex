//! Wake on LAN: accende un apparecchio spento inviando il "pacchetto magico" sulla rete locale.
use super::Res;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;
use tokio::net::UdpSocket;

pub type Mac = [u8; 6];

/// Uno o più indirizzi separati da virgola o spazio: un NAS con più porte può averne diversi.
pub fn parse(t: &str) -> Res<Vec<Mac>> {
    let mut v = vec![];
    for x in t.split([',', ';', ' ', '\n']).map(str::trim).filter(|x| !x.is_empty()) {
        let hex: String = x.chars().filter(|c| !matches!(c, ':' | '-' | '.')).collect();
        let bad = || format!("\"{x}\" non è un indirizzo MAC. Esempio: 00:11:22:33:44:55");
        if hex.len() != 12 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(bad());
        }
        let mut m = [0; 6];
        for (i, b) in m.iter_mut().enumerate() {
            *b = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|_| bad())?;
        }
        // Gli indirizzi di gruppo e quello vuoto non appartengono a un apparecchio
        if m[0] & 1 == 1 || m == [0; 6] {
            return Err(bad());
        }
        if !v.contains(&m) {
            v.push(m);
        }
    }
    Ok(v)
}

pub fn show(m: &Mac) -> String {
    m.map(|b| format!("{b:02X}")).join(":")
}

pub fn magic(m: &Mac) -> Vec<u8> {
    let mut p = vec![0xff; 6];
    for _ in 0..16 {
        p.extend(m);
    }
    p
}

/// Le reti locali di questo computer: indirizzo, maschera e indirizzo di diffusione.
fn nets() -> Vec<(Ipv4Addr, Ipv4Addr, Ipv4Addr)> {
    let all = if_addrs::get_if_addrs().unwrap_or_default();
    all.into_iter()
        .filter_map(|i| match i.addr {
            if_addrs::IfAddr::V4(a) if !a.ip.is_loopback() && !a.ip.is_unspecified() => {
                Some((a.ip, a.netmask, a.broadcast.unwrap_or(Ipv4Addr::from(u32::from(a.ip) | !u32::from(a.netmask)))))
            }
            _ => None,
        })
        .collect()
}

/// Gli indirizzi di questo computer nelle reti private.
pub fn mine() -> Vec<Ipv4Addr> {
    nets().into_iter().map(|n| n.0).filter(|a| a.is_private()).collect()
}

async fn resolve(host: &str) -> Option<Ipv4Addr> {
    let f = tokio::net::lookup_host((host.trim(), 9));
    tokio::time::timeout(Duration::from_secs(3), f).await.ok()?.ok()?.find_map(|a| match a.ip() {
        IpAddr::V4(x) => Some(x),
        _ => None,
    })
}

/// Invia il pacchetto da ogni scheda di rete: Windows altrimenti ne userebbe una sola.
/// Restituisce un avviso quando l'apparecchio risulta fuori dalle reti di questo computer.
pub async fn wake(macs: &str, host: &str) -> Res<String> {
    let macs = parse(macs)?;
    if macs.is_empty() {
        return Err("Manca l'indirizzo MAC: aprine la scheda, premi Modifica e poi Rileva mentre l'apparecchio è acceso.".into());
    }
    let (nets, ip) = (nets(), resolve(host).await);
    let mut out: Vec<(UdpSocket, Vec<SocketAddr>)> = vec![];
    for (a, _, b) in &nets {
        if let Ok(s) = UdpSocket::bind((*a, 0)).await {
            if s.set_broadcast(true).is_ok() {
                out.push((s, vec![(*b, 9).into(), (*b, 7).into(), (Ipv4Addr::BROADCAST, 9).into()]));
            }
        }
    }
    if let (Some(ip), Ok(s)) = (ip, UdpSocket::bind("0.0.0.0:0").await) {
        out.push((s, vec![(ip, 9).into()]));
    }
    let (mut sent, mut err) = (0, String::from("nessuna scheda di rete attiva"));
    for n in 0..3 {
        if n > 0 {
            tokio::time::sleep(Duration::from_millis(120)).await;
        }
        for (s, to) in &out {
            for m in &macs {
                for t in to {
                    match s.send_to(&magic(m), *t).await {
                        Ok(_) => sent += 1,
                        Err(e) => err = e.to_string(),
                    }
                }
            }
        }
    }
    if sent == 0 {
        return Err(format!("Il pacchetto di accensione non è partito: {err}"));
    }
    let near = |ip: Ipv4Addr| ip.is_loopback() || nets.iter().any(|(a, m, _)| u32::from(ip) & u32::from(*m) == u32::from(*a) & u32::from(*m));
    Ok(match ip {
        Some(ip) if !near(ip) => format!("{ip} è in una rete diversa da quella di questo computer: l'accensione di solito non attraversa il router."),
        _ => String::new(),
    })
}

/// L'indirizzo MAC di un apparecchio acceso nella stessa rete.
pub async fn find(host: &str) -> Res<String> {
    let no = || "Non riesco a leggere l'indirizzo MAC. L'apparecchio deve essere acceso e nella stessa rete di questo computer.".to_string();
    let ip = resolve(host).await.ok_or("Indirizzo non trovato.")?;
    if nets().iter().any(|(a, ..)| *a == ip) || ip.is_loopback() {
        return Err("Questo è il computer che stai usando.".into());
    }
    let m = tokio::time::timeout(Duration::from_secs(6), lookup(ip)).await.ok().flatten().ok_or_else(no)?;
    parse(&show(&m)).map(|v| show(&v[0])).map_err(|_| no())
}

#[cfg(windows)]
async fn lookup(ip: Ipv4Addr) -> Option<Mac> {
    #[link(name = "iphlpapi")]
    extern "system" {
        fn SendARP(dest: u32, src: u32, mac: *mut u8, len: *mut u32) -> u32;
    }
    tokio::task::spawn_blocking(move || {
        let (mut b, mut n) = ([0u8; 8], 6u32);
        // Gli indirizzi viaggiano nell'ordine di rete, cioè con i byte così come sono scritti
        let r = unsafe { SendARP(u32::from_ne_bytes(ip.octets()), 0, b.as_mut_ptr(), &mut n) };
        (r == 0 && n == 6).then(|| b[..6].try_into().unwrap())
    })
    .await
    .ok()?
}

#[cfg(not(windows))]
async fn lookup(ip: Ipv4Addr) -> Option<Mac> {
    // Un pacchetto qualsiasi basta a far comparire l'apparecchio nella tabella ARP
    let s = UdpSocket::bind("0.0.0.0:0").await.ok()?;
    for _ in 0..8 {
        let _ = s.send_to(&[0], (ip, 9)).await;
        tokio::time::sleep(Duration::from_millis(150)).await;
        let t = tokio::fs::read_to_string("/proc/net/arp").await.ok()?;
        let m = t.lines().skip(1).map(|l| l.split_whitespace().collect::<Vec<_>>()).find(|c| c.len() > 3 && c[0] == ip.to_string() && c[3] != "00:00:00:00:00:00");
        if let Some(m) = m {
            return parse(m[3]).ok()?.first().copied();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indirizzi() {
        let a = [0, 0x11, 0x32, 0xab, 0xcd, 0xef];
        for t in ["00:11:32:ab:cd:ef", "00-11-32-AB-CD-EF", "0011.32ab.cdef", "001132ABCDEF", " 00:11:32:ab:cd:ef, 00-11-32-ab-cd-ef"] {
            assert_eq!(parse(t).unwrap(), [a], "{t}");
        }
        assert_eq!(parse("00:11:32:ab:cd:ef, 00:11:32:ab:cd:f0").unwrap().len(), 2);
        assert!(parse("").unwrap().is_empty());
        for t in ["00:11:32:ab:cd", "zz:11:32:ab:cd:ef", "ff:ff:ff:ff:ff:ff", "00:00:00:00:00:00", "èè11:32:ab:cd:ef"] {
            assert!(parse(t).is_err(), "{t}");
        }
        assert_eq!(show(&a), "00:11:32:AB:CD:EF");
    }
    #[test]
    fn pacchetto() {
        let m = [2, 1, 2, 3, 4, 5];
        let p = magic(&m);
        assert_eq!(p.len(), 102);
        assert!(p[..6].iter().all(|b| *b == 0xff) && p[6..].chunks(6).all(|c| c == m));
    }
}
