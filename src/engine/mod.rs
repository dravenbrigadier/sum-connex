//! Sessioni, file e schedario. L'interfaccia riceve eventi tramite [`Ui`] e risponde
//! alle domande (password, chiavi host) con [`Core::answer`].
pub mod ai;
pub mod book;
pub mod copies;
pub mod diario;
pub mod files;
pub mod medico;
pub mod monitor;
pub mod procedura;
pub mod proxmox;
pub mod salute;
pub mod scan;
pub mod secrets;
pub mod serial;
pub mod session;
pub mod sincro;
pub mod smb;
pub mod ssh;
pub mod telnet;
pub mod tunnel;
pub mod transfer;
pub mod update;
pub mod wol;

use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;

pub type Res<T> = Result<T, String>;

pub trait Ui: Send + Sync + 'static {
    fn emit(&self, event: &str, payload: Value);
}

type Answer = Option<Vec<String>>;

pub struct Core {
    pub ui: Box<dyn Ui>,
    pub book: book::Book,
    pub secrets: secrets::Secrets,
    asks: Mutex<HashMap<u64, oneshot::Sender<Answer>>>,
    next: AtomicU64,
    pub sessions: Mutex<HashMap<u32, session::Handle>>,
    pub ssh: Mutex<HashMap<String, Arc<ssh::Slot>>>,
    pub sftp: tokio::sync::Mutex<HashMap<String, Arc<files::Remote>>>,
    pub smb: tokio::sync::Mutex<HashMap<String, Arc<smb::Smb>>>,
    pub jobs: transfer::Jobs,
    pub quiet: ssh::Quiet,
    /// Connessioni tenute aperte dal quadro di controllo
    pub watched: Mutex<HashMap<String, Arc<ssh::Conn>>>,
    pub copies: tokio::sync::Mutex<()>,
    pub ai_stop: std::sync::atomic::AtomicU64,
    pub ai_last: std::sync::Mutex<Option<String>>,
    pub diary: Mutex<HashMap<String, diario::Live>>,
    pub plans: Mutex<HashMap<u64, procedura::Plan>>,
    pub syncs: Mutex<HashMap<u64, sincro::Ready>>,
    pub sync_stop: AtomicU64,
    pub tunnels: Mutex<HashMap<String, tunnel::Open>>,
    pub pve: Mutex<HashMap<String, Arc<ssh::Conn>>>,
}

impl Core {
    pub fn new(ui: Box<dyn Ui>, dir: PathBuf, secrets: secrets::Secrets) -> Res<Arc<Self>> {
        Ok(Arc::new(Core {
            ui,
            book: book::Book::open(dir)?,
            secrets,
            asks: Default::default(),
            next: AtomicU64::new(1),
            sessions: Default::default(),
            ssh: Default::default(),
            sftp: Default::default(),
            smb: Default::default(),
            jobs: Default::default(),
            quiet: Default::default(),
            watched: Default::default(),
            copies: Default::default(),
            ai_stop: Default::default(), ai_last: Default::default(),
            diary: Default::default(),
            plans: Default::default(),
            syncs: Default::default(),
            sync_stop: Default::default(),
            tunnels: Default::default(),
            pve: Default::default(),
        }))
    }

    pub fn id(&self) -> u64 {
        self.next.fetch_add(1, Ordering::Relaxed)
    }

    /// Pone una domanda all'utente e aspetta. `None` se annulla.
    pub async fn ask(&self, kind: &str, mut data: Value) -> Answer {
        let id = self.id();
        let (tx, rx) = oneshot::channel();
        self.asks.lock().unwrap().insert(id, tx);
        // Se chi chiede viene interrotto, la finestra di dialogo va tolta.
        struct AskGuard<'a>(&'a Core, u64);
        impl Drop for AskGuard<'_> {
            fn drop(&mut self) {
                if self.0.asks.lock().unwrap().remove(&self.1).is_some() {
                    self.0.ui.emit("ask-end", json!({ "id": self.1 }));
                }
            }
        }
        let _guard = AskGuard(self, id);
        data["id"] = json!(id);
        data["kind"] = json!(kind);
        self.ui.emit("ask", data);
        rx.await.ok().flatten()
    }

    pub fn answer(&self, id: u64, values: Answer) {
        if let Some(tx) = self.asks.lock().unwrap().remove(&id) {
            let _ = tx.send(values);
        }
    }
}

/// Messaggi di rete comprensibili.
pub fn net_err(e: &std::io::Error, host: &str) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        ConnectionRefused => format!("{host} ha rifiutato la connessione: il servizio non è attivo su quella porta."),
        TimedOut => format!("{host} non risponde. È acceso e collegato alla rete?"),
        ConnectionReset | ConnectionAborted | UnexpectedEof | BrokenPipe => format!("{host} ha interrotto la connessione."),
        HostUnreachable | NetworkUnreachable => format!("{host} non è raggiungibile dalla rete."),
        _ => format!("Connessione a {host} non riuscita: {e}"),
    }
}

pub async fn tcp(host: &str, port: u16) -> Res<tokio::net::TcpStream> {
    if host.trim().is_empty() {
        return Err("Manca l'indirizzo dell'apparecchio.".into());
    }
    let wait = std::time::Duration::from_secs(12);
    match tokio::time::timeout(wait, tokio::net::TcpStream::connect((host.trim(), port))).await {
        Err(_) => Err(format!("{host} non risponde. È acceso e collegato alla rete?")),
        Ok(Err(e)) => Err(net_err(&e, host)),
        Ok(Ok(s)) => {
            let _ = s.set_nodelay(true);
            Ok(s)
        }
    }
}
