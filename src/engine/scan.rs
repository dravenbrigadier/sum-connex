//! Ricerca semplice: prova le porte più comuni sugli indirizzi della rete di casa.
//! Parte solo su richiesta e accetta solo reti private.
use super::{Core, Res};
use serde_json::json;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

pub const PORTS: &[u16] = &[21, 22, 23, 80, 139, 443, 445, 548, 554, 631, 1883, 3389, 5000, 5001, 5900, 8006, 8080, 8123, 9100, 32400];

/// La rete /24 del collegamento principale. Non invia nulla: sceglie solo l'interfaccia.
pub fn default_net() -> Option<String> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(a) if a.is_private() => {
            let o = a.octets();
            Some(format!("{}.{}.{}.0/24", o[0], o[1], o[2]))
        }
        _ => None,
    }
}

pub fn parse(net: &str) -> Res<Vec<Ipv4Addr>> {
    let bad = || "Scrivi la rete così: 192.168.1.0/24. Sono ammesse solo reti private.".to_string();
    let base: Ipv4Addr = net.trim().strip_suffix("/24").unwrap_or(net.trim()).parse().map_err(|_| bad())?;
    if !base.is_private() {
        return Err(bad());
    }
    let o = base.octets();
    Ok((1..=254).map(|i| Ipv4Addr::new(o[0], o[1], o[2], i)).collect())
}

pub async fn run(core: &Arc<Core>, net: &str) -> Res<usize> {
    let hosts = parse(net)?;
    let sem = Arc::new(Semaphore::new(200));
    let mut set = tokio::task::JoinSet::new();
    let total = hosts.len();
    for ip in hosts {
        let sem = sem.clone();
        set.spawn(async move {
            let mut ps = tokio::task::JoinSet::new();
            for &p in PORTS {
                let sem = sem.clone();
                ps.spawn(async move {
                    let _g = sem.acquire_owned().await;
                    let c = tokio::net::TcpStream::connect(SocketAddr::from((ip, p)));
                    matches!(tokio::time::timeout(Duration::from_millis(600), c).await, Ok(Ok(_))).then_some(p)
                });
            }
            let mut open: Vec<u16> = vec![];
            while let Some(r) = ps.join_next().await {
                open.extend(r.ok().flatten());
            }
            open.sort_unstable();
            (ip, open)
        });
    }
    let (mut n, mut done) = (0, 0);
    while let Some(r) = set.join_next().await {
        done += 1;
        if let Ok((ip, open)) = r {
            if !open.is_empty() {
                n += 1;
                core.ui.emit("found", json!({ "host": ip.to_string(), "ports": open }));
            }
        }
        if done % 8 == 0 {
            core.ui.emit("scan", json!({ "done": done, "total": total }));
        }
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    #[test]
    fn solo_reti_private() {
        assert_eq!(super::parse("192.168.178.0/24").unwrap().len(), 254);
        assert!(super::parse("8.8.8.0/24").is_err());
        assert!(super::parse("casa").is_err());
    }
}
