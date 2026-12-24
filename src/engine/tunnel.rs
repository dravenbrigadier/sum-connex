//! Tunnel: una porta di questo computer arriva a un servizio visto dall'apparecchio, dentro SSH.
//! Ascolta solo su 127.0.0.1: gli altri computer della rete non possono usarla.
use super::{book::{Device, Tunnel}, ssh, Core, Res};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use tokio::net::TcpListener;

pub struct Open {
    device: String,
    port: u16,
    uses: Arc<AtomicU64>,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Open {
    fn drop(&mut self) {
        self.task.abort()
    }
}

pub fn list(core: &Core) -> Vec<Value> {
    core.tunnels.lock().unwrap().iter().map(|(id, t)| json!({ "id": id, "device": t.device, "port": t.port, "uses": t.uses.load(Relaxed) })).collect()
}

pub async fn open(core: &Arc<Core>, d: &Device, t: &Tunnel) -> Res<u16> {
    if d.proto != "ssh" { return Err("I tunnel passano da SSH.".into()) }
    if d.hands_off() { return Err("È segnato \"Non toccare\".".into()) }
    if t.port == 0 || t.host.trim().is_empty() { return Err("Mancano l'indirizzo o la porta del servizio.".into()) }
    if let Some(o) = core.tunnels.lock().unwrap().get(&t.id) { return Ok(o.port) }
    // Prima il collegamento: se manca la password lo si scopre qui
    let first = ssh::connect(core, d).await?;
    let l = TcpListener::bind(("127.0.0.1", t.local)).await.map_err(|e| if e.kind() == std::io::ErrorKind::AddrInUse { format!("La porta {} di questo computer è già occupata: scegline un'altra, o lascia vuoto.", t.local) } else { format!("Porta {} non utilizzabile: {e}", t.local) })?;
    let port = l.local_addr().map_err(|e| e.to_string())?.port();
    let uses = Arc::new(AtomicU64::new(0));
    let (k, d2, t2, u) = (core.clone(), d.clone(), t.clone(), uses.clone());
    let task = tokio::spawn(async move {
        let mut conn = Some(first);
        // Chiudendo il tunnel si chiudono anche i collegamenti che ci passano dentro
        let mut set = tokio::task::JoinSet::new();
        loop {
            let (mut s, from) = tokio::select! {
                r = l.accept() => match r { Ok(x) => x, Err(_) => { tokio::time::sleep(std::time::Duration::from_millis(200)).await; continue } },
                Some(_) = set.join_next(), if !set.is_empty() => continue,
            };
            if conn.as_ref().is_none_or(|c| c.handle.is_closed()) {
                conn = match ssh::connect_quiet(&k, &d2).await {
                    Ok(c) => Some(c),
                    Err(e) => { k.ui.emit("notice", json!({ "text": format!("Tunnel {}: {e}", t2.name) })); None }
                };
            }
            let Some(c) = conn.clone() else { continue };
            let (k, t, u) = (k.clone(), t2.clone(), u.clone());
            set.spawn(async move {
                match c.handle.channel_open_direct_tcpip(t.host.trim(), t.port.into(), "127.0.0.1", from.port().into()).await {
                    Ok(ch) => {
                        u.fetch_add(1, Relaxed);
                        let mut r = ch.into_stream();
                        let _ = tokio::io::copy_bidirectional(&mut s, &mut r).await;
                    }
                    Err(_) => k.ui.emit("notice", json!({ "text": format!("Tunnel {}: l'apparecchio non raggiunge {} porta {}, oppure non permette i tunnel.", t.name, t.host, t.port) })),
                }
            });
        }
    });
    core.tunnels.lock().unwrap().insert(t.id.clone(), Open { device: d.id.clone(), port, uses, task });
    Ok(port)
}

pub fn close(core: &Core, id: &str) {
    core.tunnels.lock().unwrap().remove(id);
}

pub fn close_device(core: &Core, id: &str) {
    core.tunnels.lock().unwrap().retain(|_, t| t.device != id);
}

/// Porte in ascolto solo dentro l'apparecchio: (porta, programma se si può sapere).
pub fn hidden(out: &str) -> Vec<(u16, String)> {
    let mut v: Vec<(u16, String)> = vec![];
    for l in out.lines() {
        let Some((a, p)) = l.split_whitespace().find_map(|w| { let (a, p) = w.rsplit_once(':')?; Some((a.trim_matches(['[', ']']).to_string(), p.parse::<u16>().ok()?)) }) else { continue };
        if !(a.starts_with("127.") || a == "::1") || p == 53 || p == 631 { continue }
        let who = l.split("((\"").nth(1).and_then(|x| x.split('"').next()).map(|x| super::salute::clean(x, 30)).unwrap_or_default();
        if !v.iter().any(|x| x.0 == p) { v.push((p, who)) }
    }
    v.sort();
    v
}

pub async fn find(core: &Arc<Core>, d: &Device) -> Res<Vec<(u16, String)>> {
    if d.hands_off() { return Err("È segnato \"Non toccare\".".into()) }
    let c = ssh::connect(core, d).await?;
    let (o, _) = ssh::exec(&c, "PATH=\"$PATH:/sbin:/usr/sbin\"; ss -ltnp 2>/dev/null || netstat -ltn 2>/dev/null", 256 << 10, 20).await?;
    Ok(hidden(&String::from_utf8_lossy(&o)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn servizi_nascosti() {
        let t = "State Recv-Q Send-Q Local Address:Port Peer Address:Port\nLISTEN 0 128 0.0.0.0:22 0.0.0.0:*\nLISTEN 0 128 127.0.0.1:5432 0.0.0.0:* users:((\"postgres\",pid=1,fd=3))\nLISTEN 0 128 [::1]:5432 [::]:*\ntcp 0 0 127.0.0.1:8081 0.0.0.0:* LISTEN\nLISTEN 0 1 127.0.0.53%lo:53 0.0.0.0:*\n";
        assert_eq!(super::hidden(t), [(5432, "postgres".to_string()), (8081, String::new())]);
    }
}
