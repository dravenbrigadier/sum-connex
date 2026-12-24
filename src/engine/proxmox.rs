//! Vista Proxmox: elenco di macchine e container, console, avvio e arresto.
//! Passa da SSH con i comandi di Proxmox (`pvesh`, `pct`, `qm`): non servono altri accessi.
use super::{book::Device, diario, salute, ssh, Core, Res};
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Guest {
    pub id: u32,
    /// lxc oppure qemu
    pub kind: String,
    pub name: String,
    pub node: String,
    pub status: String,
    pub cpu: f64,
    pub cpus: u32,
    pub mem: u64,
    pub mem_max: u64,
    pub disk: u64,
    pub disk_max: u64,
    pub up: u64,
    pub template: bool,
    pub tags: String,
    /// Si trova sul nodo a cui siamo collegati: solo qui si può comandare
    pub here: bool,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct View {
    pub node: String,
    pub version: String,
    pub guests: Vec<Guest>,
    /// nome, acceso, cpu (0-1), memoria usata, totale
    pub nodes: Vec<(String, bool, f64, u64, u64)>,
    /// nome, nodo, usato, totale
    pub stores: Vec<(String, String, u64, u64)>,
}

pub fn parse(node: &str, version: &str, json: &str) -> Res<View> {
    let bad = || "Proxmox ha risposto in un modo che non capisco.".to_string();
    let a = json.find('[').ok_or_else(bad)?;
    let v: Vec<Value> = serde_json::from_str(json[a..].trim()).map_err(|_| bad())?;
    let mut w = View { node: salute::clean(node, 60), version: salute::clean(version, 60), ..Default::default() };
    for x in &v {
        let s = |k: &str| salute::clean(x[k].as_str().unwrap_or(""), 80);
        let n = |k: &str| x[k].as_f64().or_else(|| x[k].as_str()?.parse().ok()).unwrap_or(0.0);
        match x["type"].as_str() {
            Some(k @ ("lxc" | "qemu")) => {
                let id = n("vmid") as u32;
                if id == 0 { continue }
                w.guests.push(Guest { id, kind: k.into(), name: s("name"), here: s("node") == w.node, node: s("node"), status: s("status"), cpu: n("cpu"), cpus: n("maxcpu") as u32, mem: n("mem") as u64, mem_max: n("maxmem") as u64, disk: n("disk") as u64, disk_max: n("maxdisk") as u64, up: n("uptime") as u64, template: n("template") > 0.0, tags: s("tags") });
            }
            Some("node") => w.nodes.push((s("node"), s("status") == "online", n("cpu"), n("mem") as u64, n("maxmem") as u64)),
            Some("storage") if n("maxdisk") > 0.0 => w.stores.push((s("storage"), s("node"), n("disk") as u64, n("maxdisk") as u64)),
            _ => {}
        }
    }
    w.guests.sort_by_key(|g| (!g.here, g.node.clone(), g.id));
    w.stores.sort();
    Ok(w)
}

fn allowed(d: &Device) -> Res<()> {
    if d.proto != "ssh" { return Err("La vista Proxmox passa da SSH.".into()) }
    if d.hands_off() { return Err("È segnato \"Non toccare\".".into()) }
    Ok(())
}

const ROOT: &str = "S=; [ \"$(id -u)\" = 0 ] || S='sudo -n'; export LC_ALL=C PATH=\"$PATH:/usr/sbin:/sbin\"; ";

pub async fn view(core: &Arc<Core>, d: &Device) -> Res<View> {
    allowed(d)?;
    let c = ssh::connect(core, d).await?;
    // La connessione resta aperta finché la vista è in uso: niente accessi ripetuti
    core.pve.lock().unwrap().insert(d.id.clone(), c.clone());
    let (o, code) = ssh::exec(&c, &format!("{ROOT}command -v pvesh >/dev/null || exit 44; hostname -s; pveversion 2>/dev/null | head -1; $S pvesh get /cluster/resources --output-format json"), 4 << 20, 40).await?;
    let t = String::from_utf8_lossy(&o);
    match code {
        Some(0) => {
            let (n, r) = t.split_once('\n').unwrap_or_default();
            let (v, j) = r.split_once('\n').unwrap_or_default();
            parse(n, v.split('/').nth(1).map(|x| format!("Proxmox VE {x}")).as_deref().unwrap_or("Proxmox VE"), j)
        }
        Some(44) => Err("Su questo apparecchio non c'è Proxmox.".into()),
        _ => Err("Proxmox non ha risposto: serve l'utente root, oppure sudo senza password.".into()),
    }
}

/// `act`: start, shutdown, reboot, stop. Si controlla di nuovo che la macchina esista e sia quella.
pub async fn act(core: &Arc<Core>, d: &Device, id: u32, name: &str, act: &str) -> Res<()> {
    allowed(d)?;
    if !["start", "shutdown", "reboot", "stop"].contains(&act) { return Err("Azione sconosciuta.".into()) }
    let v = view(core, d).await?;
    let g = v.guests.iter().find(|g| g.id == id).ok_or("Questa macchina non c'è più.")?;
    if g.name != name { return Err(format!("La {id} adesso si chiama {}: aggiorna l'elenco e riprova.", g.name)) }
    if g.template { return Err("È un modello, non si avvia.".into()) }
    if !g.here { return Err(format!("Sta sul nodo {}: collegati a quello.", g.node)) }
    let c = ssh::connect(core, d).await?;
    let tool = if g.kind == "lxc" { "pct" } else { "qm" };
    diario::note(core, &d.id, "comando", &format!("{tool} {act} {id} ({name})"));
    let (o, code) = ssh::exec_tail(&c, &format!("{ROOT}$S {tool} {act} {id}"), 4096, Duration::from_secs(400)).await?;
    if code == Some(0) { return Ok(()) }
    let t = salute::clean(&String::from_utf8_lossy(&o), 300);
    Err(if t.is_empty() { "Proxmox non ha eseguito il comando.".into() } else { format!("Proxmox ha risposto: {t}") })
}

pub fn leave(core: &Core) {
    core.pve.lock().unwrap().clear();
}

#[cfg(test)]
mod tests {
    #[test]
    fn elenco() {
        let v = super::parse("pve", "Proxmox VE 9", r#"[{"type":"lxc","vmid":143,"name":"cockpit","node":"pve","status":"running","cpu":0.02,"maxcpu":2,"mem":1000,"maxmem":4000,"disk":5,"maxdisk":10,"uptime":60,"template":0},{"type":"qemu","vmid":"100","name":"ha\u001b[31m","node":"pve2","status":"stopped"},{"type":"node","node":"pve","status":"online","cpu":0.1,"mem":1,"maxmem":2},{"type":"storage","storage":"local","node":"pve","disk":1,"maxdisk":2},{"type":"sdn"}]"#).unwrap();
        assert_eq!((v.guests.len(), v.guests[0].id, v.guests[0].here, v.guests[1].here), (2, 143, true, false));
        assert_eq!(v.guests[1].name, "ha [31m");
        assert_eq!((v.nodes.len(), v.stores.len()), (1, 1));
        assert!(super::parse("a", "b", "errore").is_err());
    }
}
