//! Schedario degli apparecchi e chiavi degli host, in due file JSON leggibili.
use super::Res;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub group: String,
    pub icon: String,
    /// ssh, telnet, tcp, serial oppure web (solo pannello)
    pub proto: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key_path: String,
    /// Cifrature superate, solo per questo apparecchio
    pub legacy: bool,
    pub web: String,
    pub notes: String,
    pub baud: u32,
    pub bits: u8,
    pub parity: String,
    pub stop: u8,
    pub flow: String,
    pub phosphor: String,
    /// Condivisioni Windows (SMB), oltre a SSH o da sole
    pub smb: bool,
    pub smb_user: String,
    /// Scelto dall'interfaccia al momento: "smb" per aprire i file con SMB
    pub via: String,
    pub commands: Vec<Command>,
    /// Compare nel quadro di controllo
    pub watch: bool,
    /// Percorsi da copiare; una riga che inizia con "!" è un comando di cui si salva la risposta
    pub backup: Vec<String>,
    /// Ogni quanti giorni; 0 = solo a mano
    pub backup_days: u32,
    /// Si può accendere dalla rete; uno o più indirizzi MAC
    pub wake: bool,
    pub mac: String,
    /// "Non toccare": si guarda soltanto da fuori, senza consigli con comandi né procedure
    pub locked: bool,
    /// Cose che la visita segnala ma che l'utente vuole così
    pub wanted: Vec<Wanted>,
    pub tunnels: Vec<Tunnel>,
    /// È un server Proxmox: compare nella sezione delle macchine
    pub pve: bool,
}

/// Porta di questo computer che arriva dentro l'apparecchio, passando da SSH.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Tunnel {
    pub id: String,
    pub name: String,
    /// 0 = la sceglie il programma
    pub local: u16,
    pub host: String,
    pub port: u16,
    /// "", http oppure https
    pub web: String,
}

/// Coppia di cartelle da tenere uguali.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Pair {
    pub id: String,
    pub name: String,
    /// "" = questo computer, id dell'apparecchio, oppure "smb:id"
    pub a: String,
    pub a_dir: String,
    pub b: String,
    pub b_dir: String,
    /// copia, specchio, due
    pub mode: String,
    pub exclude: String,
    pub keep: bool,
    pub last: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Wanted {
    pub id: String,
    pub why: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Command {
    pub name: String,
    pub text: String,
    pub confirm: bool,
}

impl Device {
    pub fn port_or(&self, default: u16) -> u16 {
        if self.port == 0 { default } else { self.port }
    }
    /// Gli switch non si toccano mai: un errore lì stacca dalla rete.
    pub fn hands_off(&self) -> bool {
        self.locked || self.icon == "sw"
    }
    /// Indirizzo, ricavato dal pannello web se manca
    pub fn address(&self) -> String {
        if self.host.trim().is_empty() { self.web.split("://").nth(1).and_then(|x| x.split(['/', ':']).next()).unwrap_or("").to_string() } else { self.host.trim().to_string() }
    }
    pub fn label(&self) -> &str {
        if self.name.is_empty() { &self.host } else { &self.name }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct HostKey {
    pub algo: String,
    pub fingerprint: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Options {
    /// Controllo degli aggiornamenti all'avvio, al massimo una volta al giorno
    pub auto_update: bool,
    pub last_check: u64,
    /// Versione usata l'ultima volta, per dire quando è cambiata
    pub last_version: String,
    /// IA locale: spenta finché l'utente non la accende
    pub ai: bool,
    pub ai_url: String,
    pub ai_model: String,
    /// "" = automatico, "openai" o "anthropic"
    pub ai_api: String,
    /// Riepilogo del mattino: spento finché l'utente non lo accende
    pub morning: bool,
    /// Giorno dell'ultimo riepilogo, "2026-12-23"
    pub morning_last: String,
    pub pairs: Vec<Pair>,
}
impl Default for Options {
    fn default() -> Self {
        Options { auto_update: true, last_check: 0, last_version: String::new(), ai: false, ai_url: String::new(), ai_model: String::new(), ai_api: String::new(), morning: false, morning_last: String::new(), pairs: vec![] }
    }
}

pub struct Book {
    pub dir: PathBuf,
    options: Mutex<Options>,
    devices: Mutex<Vec<Device>>,
    keys: Mutex<BTreeMap<String, HostKey>>,
}

fn load<T: DeserializeOwned + Default>(p: &Path) -> Res<T> {
    match std::fs::read(p) {
        Ok(b) => serde_json::from_slice(&b).map_err(|e| {
            format!("Il file {} è danneggiato ({e}). Correggilo o spostalo, poi riapri il programma.", p.display())
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(format!("Impossibile leggere {}: {e}", p.display())),
    }
}

fn save<T: Serialize>(p: &Path, v: &T) -> Res<()> {
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(v).map_err(|e| e.to_string())?)
        .and_then(|_| std::fs::rename(&tmp, p))
        .map_err(|e| format!("Impossibile salvare {}: {e}", p.display()))
}

impl Book {
    pub fn open(dir: PathBuf) -> Res<Self> {
        std::fs::create_dir_all(&dir).map_err(|e| format!("Impossibile creare {}: {e}", dir.display()))?;
        Ok(Book {
            devices: Mutex::new(load(&dir.join("schedario.json"))?),
            keys: Mutex::new(load(&dir.join("chiavi-host.json"))?),
            options: Mutex::new(load(&dir.join("opzioni.json"))?),
            dir,
        })
    }

    pub fn options(&self) -> Options {
        self.options.lock().unwrap().clone()
    }

    pub fn set_options(&self, f: impl FnOnce(&mut Options)) -> Res<()> {
        let mut g = self.options.lock().unwrap();
        let mut o = g.clone();
        f(&mut o);
        save(&self.dir.join("opzioni.json"), &o)?;
        *g = o;
        Ok(())
    }

    pub fn devices(&self) -> Vec<Device> {
        self.devices.lock().unwrap().clone()
    }

    pub fn put(&self, d: Device) -> Res<()> {
        let mut g = self.devices.lock().unwrap();
        let mut v = g.clone();
        match v.iter_mut().find(|x| x.id == d.id) {
            Some(x) => *x = d,
            None => v.push(d),
        }
        save(&self.dir.join("schedario.json"), &v)?;
        *g = v;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Res<()> {
        let mut g = self.devices.lock().unwrap();
        let v: Vec<_> = g.iter().filter(|d| d.id != id).cloned().collect();
        save(&self.dir.join("schedario.json"), &v)?;
        *g = v;
        Ok(())
    }

    pub fn host_key(&self, addr: &str) -> Option<HostKey> {
        self.keys.lock().unwrap().get(addr).cloned()
    }

    pub fn set_host_key(&self, addr: &str, k: Option<HostKey>) -> Res<()> {
        let mut g = self.keys.lock().unwrap();
        let mut v = g.clone();
        match k {
            Some(k) => v.insert(addr.into(), k),
            None => v.remove(addr),
        };
        save(&self.dir.join("chiavi-host.json"), &v)?;
        *g = v;
        Ok(())
    }
}
