//! Quadro di controllo: chi è acceso e, con SSH, carico, memoria, temperatura e dischi.
//! Non disturba mai l'utente e legge soltanto.
use super::{book::Device, copies::now, ssh, Core};
use serde::Serialize;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Serialize, Default, Debug, PartialEq)]
pub struct Disk {
    pub name: String,
    pub total: u64,
    pub used: u64,
}

#[derive(Serialize, Default, Debug)]
pub struct Probe {
    pub id: String,
    pub up: bool,
    pub ms: u32,
    pub time: u64,
    pub load: Option<f32>,
    pub cores: Option<u32>,
    pub mem: Option<f32>,
    pub temp: Option<f32>,
    pub uptime: Option<u64>,
    pub disks: Vec<Disk>,
    pub note: String,
}

/// Solo lettura, con comandi presenti anche su BusyBox e Synology.
const SCRIPT: &str = "echo @l; cat /proc/loadavg; echo @c; grep -c ^processor /proc/cpuinfo; echo @m; cat /proc/meminfo; echo @u; cat /proc/uptime; echo @t; cat /sys/class/thermal/thermal_zone*/temp /sys/class/hwmon/hwmon*/temp*_input 2>/dev/null; echo @d; df -Pk 2>/dev/null; echo @e";

pub fn parse(t: &str, p: &mut Probe) {
    let sec = |k: &str| t.split(&format!("@{k}\n")).nth(1).unwrap_or("").split("\n@").next().unwrap_or("");
    let first = |k: &str| sec(k).split_whitespace().next().unwrap_or("").to_string();
    p.load = first("l").parse().ok();
    p.cores = first("c").parse().ok().filter(|c| *c > 0);
    p.uptime = first("u").parse::<f64>().ok().map(|x| x as u64);
    let kb = |n: &str| sec("m").lines().find(|l| l.starts_with(n)).and_then(|l| l.split_whitespace().nth(1)?.parse::<f32>().ok());
    if let (Some(tot), Some(free)) = (kb("MemTotal:"), kb("MemAvailable:").or_else(|| Some(kb("MemFree:")? + kb("Cached:")?))) {
        p.mem = (tot > 0.0).then(|| (1.0 - free / tot).clamp(0.0, 1.0) * 100.0);
    }
    // Millesimi di grado; valori assurdi sono sensori assenti
    p.temp = sec("t").split_whitespace().filter_map(|x| x.parse::<f32>().ok()).map(|x| if x > 1000.0 { x / 1000.0 } else { x }).filter(|x| (5.0..125.0).contains(x)).reduce(f32::max);
    let mut seen = vec![];
    for l in sec("d").lines().skip(1) {
        let c: Vec<&str> = l.split_whitespace().collect();
        if c.len() < 6 || !c[0].starts_with('/') || seen.contains(&c[0]) {
            continue;
        }
        let m = c[5..].join(" ");
        let skip = ["/boot", "/etc", "/dev", "/run", "/snap", "/var/lib"].iter().any(|s| m.starts_with(s));
        if let (Ok(total), Ok(used), false) = (c[1].parse::<u64>(), c[2].parse::<u64>(), skip) {
            seen.push(c[0]);
            if total > 0 {
                p.disks.push(Disk { name: m, total: total * 1024, used: used * 1024 });
            }
        }
    }
    p.disks.truncate(6);
}

fn port(d: &Device) -> Option<u16> {
    match d.proto.as_str() {
        "ssh" => Some(d.port_or(22)),
        "telnet" => Some(d.port_or(23)),
        "smb" => Some(d.port_or(445)),
        "tcp" => (d.port > 0).then_some(d.port),
        "web" => {
            let r = d.web.split("://").nth(1)?.split('/').next()?;
            r.rsplit_once(':').and_then(|x| x.1.parse().ok()).or(Some(if d.web.starts_with("https") { 443 } else { 80 }))
        }
        _ => None,
    }
}

/// Acceso con il servizio attivo (`true`), acceso senza (`false`), nessuna risposta (`None`).
pub async fn alive(d: &Device) -> Option<bool> {
    let port = port(d)?;
    let host = if d.host.trim().is_empty() { d.web.split("://").nth(1).and_then(|x| x.split(['/', ':']).next()).unwrap_or("").to_string() } else { d.host.trim().to_string() };
    match tokio::time::timeout(Duration::from_secs(4), tokio::net::TcpStream::connect((host.as_str(), port))).await {
        Ok(Ok(_)) => Some(true),
        // Un rifiuto è comunque una risposta: l'apparecchio è acceso
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::ConnectionRefused => Some(false),
        _ => None,
    }
}

pub async fn probe(core: &Arc<Core>, d: &Device) -> Probe {
    let mut p = Probe { id: d.id.clone(), time: now(), ..Default::default() };
    if port(d).is_none() {
        p.note = "Una porta seriale non si può controllare a distanza.".into();
        return p;
    }
    let t = Instant::now();
    match alive(d).await {
        Some(true) => p.up = true,
        Some(false) => {
            p.up = true;
            p.note = "Acceso, ma il servizio non risponde.".into();
        }
        None => {}
    }
    p.ms = t.elapsed().as_millis() as u32;
    if !p.up || !p.note.is_empty() || d.proto != "ssh" {
        core.watched.lock().unwrap().remove(&d.id);
        return p;
    }
    let old = core.watched.lock().unwrap().get(&d.id).cloned().filter(|c| !c.handle.is_closed());
    let c = match old {
        Some(c) => c,
        None => match ssh::connect_quiet(core, d).await {
            Ok(c) => {
                core.watched.lock().unwrap().insert(d.id.clone(), c.clone());
                c
            }
            Err(e) => {
                p.note = e;
                return p;
            }
        },
    };
    match ssh::exec(&c, SCRIPT, 128 << 10, 15).await {
        Ok((o, _)) => {
            parse(&String::from_utf8_lossy(&o), &mut p);
            if p.load.is_none() {
                p.note = "Acceso. Non è Linux: niente misure.".into();
            }
        }
        Err(e) => p.note = e,
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn misure() {
        let t = "@l\n0.52 0.40 0.30 1/200 999\n@c\n4\n@m\nMemTotal: 8000 kB\nMemFree: 1000 kB\nMemAvailable: 6000 kB\n@u\n3600.5 100\n@t\n46500\n-274000\n@d\nFilesystem 1024-blocks Used Available Capacity Mounted on\n/dev/root 1000 250 750 25% /\ntmpfs 5 0 5 0% /run\n/dev/sda1 500 1 499 1% /boot/firmware\n/dev/vg1/volume_1 9000 4500 4500 50% /volume1\n@e\n";
        let mut p = Probe::default();
        parse(t, &mut p);
        assert_eq!((p.load, p.cores, p.mem, p.temp, p.uptime), (Some(0.52), Some(4), Some(25.0), Some(46.5), Some(3600)));
        assert_eq!(p.disks, [Disk { name: "/".into(), total: 1024000, used: 256000 }, Disk { name: "/volume1".into(), total: 9216000, used: 4608000 }]);
        let mut p = Probe::default();
        parse("% Invalid input", &mut p);
        assert!(p.load.is_none() && p.disks.is_empty());
    }
}
