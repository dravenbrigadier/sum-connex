//! Sessioni del terminale: un canale comune per SSH, Telnet, TCP e seriale.
use super::{book::Device, net_err, serial, ssh, tcp, telnet::*, Core, Res};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{mpsc, Notify};

pub enum Cmd {
    Data(Vec<u8>),
    Resize(u16, u16),
}

pub struct Handle {
    pub tx: mpsc::UnboundedSender<Cmd>,
    flow: Arc<Flow>,
    task: tokio::task::AbortHandle,
}

/// Limita i byte in attesa di essere disegnati, così un `cat` enorme non blocca la finestra.
#[derive(Default)]
struct Flow {
    pending: AtomicUsize,
    freed: Notify,
}
const MAX_PENDING: usize = 512 * 1024;

/// Uscita verso il terminale dell'interfaccia.
#[derive(Clone)]
pub struct Out {
    core: Arc<Core>,
    sid: u32,
    flow: Arc<Flow>,
}

impl Out {
    pub async fn write(&self, data: &[u8]) {
        if data.is_empty() {
            return;
        }
        loop {
            let freed = self.flow.freed.notified();
            if self.flow.pending.load(Ordering::Acquire) < MAX_PENDING {
                break;
            }
            freed.await;
        }
        self.flow.pending.fetch_add(data.len(), Ordering::AcqRel);
        self.core.ui.emit("out", json!({ "sid": self.sid, "b64": B64.encode(data) }));
    }
    fn state(&self, state: &str, text: &str) {
        self.core.ui.emit("session", json!({ "sid": self.sid, "state": state, "text": text }));
    }
}

/// Apre una sessione. Il numero `sid` lo sceglie l'interfaccia.
pub fn open(core: &Arc<Core>, sid: u32, dev: Device, cols: u16, rows: u16) {
    let (tx, rx) = mpsc::unbounded_channel();
    let flow = Arc::new(Flow::default());
    let out = Out { core: core.clone(), sid, flow: flow.clone() };
    let c = core.clone();
    // Si registra tenendo il blocco: la sessione non può chiudersi prima di esserci.
    let mut map = core.sessions.lock().unwrap();
    let task = tokio::spawn(async move {
        let r = match dev.proto.as_str() {
            "telnet" => run_telnet(&out, &dev, rx, cols, rows).await,
            "tcp" => run_tcp(&out, &dev, rx).await,
            "serial" => serial::run(&out, &dev, rx).await,
            _ => run_ssh(&c, &out, &dev, rx, cols, rows).await,
        };
        c.sessions.lock().unwrap().remove(&sid);
        match r {
            Ok(t) => out.state("closed", &t),
            Err(e) => out.state("error", &e),
        }
    });
    map.insert(sid, Handle { tx, flow, task: task.abort_handle() });
}

pub fn send(core: &Core, sid: u32, cmd: Cmd) -> Res<()> {
    let g = core.sessions.lock().unwrap();
    let h = g.get(&sid).ok_or("La sessione è chiusa.")?;
    h.tx.send(cmd).map_err(|_| "La sessione è chiusa.".into())
}

pub fn ack(core: &Core, sid: u32, n: usize) {
    if let Some(h) = core.sessions.lock().unwrap().get(&sid) {
        let _ = h.flow.pending.fetch_update(Ordering::AcqRel, Ordering::Acquire, |p| Some(p.saturating_sub(n)));
        h.flow.freed.notify_waiters();
    }
}

pub fn close(core: &Core, sid: u32) {
    let h = core.sessions.lock().unwrap().remove(&sid);
    if let Some(h) = h {
        h.task.abort();
    }
}

pub fn connected(out: &Out, info: &str) {
    out.state("open", info);
}

async fn run_ssh(core: &Arc<Core>, out: &Out, dev: &Device, mut rx: mpsc::UnboundedReceiver<Cmd>, cols: u16, rows: u16) -> Res<String> {
    use russh::ChannelMsg::*;
    let conn = ssh::connect(core, dev).await?;
    let ch = conn.handle.channel_open_session().await.map_err(ssh::err)?;
    ch.request_pty(false, "xterm-256color", cols as u32, rows as u32, 0, 0, &[]).await.map_err(ssh::err)?;
    ch.request_shell(false).await.map_err(ssh::err)?;
    if let Some(b) = conn.banner.lock().unwrap().take() {
        let b = b.replace("\r\n", "\n").replace('\n', "\r\n");
        core.ui.emit("banner", json!({ "sid": out.sid, "text": b }));
    }
    connected(out, &conn.info.lock().unwrap().clone());
    let (mut rd, wr) = ch.split();
    // Scrittura separata: Ctrl+C funziona anche mentre l'uscita è in attesa.
    let writer = async {
        while let Some(c) = rx.recv().await {
            let r = match c {
                Cmd::Data(d) => wr.data(&d[..]).await,
                Cmd::Resize(c, r) => wr.window_change(c as u32, r as u32, 0, 0).await,
            };
            if r.is_err() {
                break;
            }
        }
        std::future::pending::<()>().await
    };
    let reader = async {
        let mut code = None;
        while let Some(m) = rd.wait().await {
            match m {
                Data { data } => out.write(&data).await,
                ExtendedData { data, .. } => out.write(&data).await,
                ExitStatus { exit_status } => code = Some(exit_status),
                Close => break,
                _ => {}
            }
        }
        code
    };
    let code = tokio::select! { c = reader => c, _ = writer => None };
    match code {
        Some(_) => Ok("Sessione terminata.".into()),
        None if conn.handle.is_closed() => Err(conn.why()),
        None => Ok("Sessione terminata.".into()),
    }
}

async fn run_telnet(out: &Out, dev: &Device, mut rx: mpsc::UnboundedReceiver<Cmd>, cols: u16, rows: u16) -> Res<String> {
    let (mut rd, mut wr) = tcp(&dev.host, dev.port_or(23)).await?.into_split();
    connected(out, "Telnet, in chiaro");
    let tn = std::sync::Mutex::new(Telnet::new(cols, rows));
    let (rtx, mut rrx) = mpsc::unbounded_channel::<Vec<u8>>();
    let reader = async {
        let mut buf = vec![0; 32768];
        loop {
            match rd.read(&mut buf).await {
                Ok(0) => return Ok("L'apparecchio ha chiuso la connessione.".to_string()),
                Err(e) => return Err(net_err(&e, &dev.host)),
                Ok(n) => {
                    let (o, r) = tn.lock().unwrap().feed(&buf[..n]);
                    if !r.is_empty() {
                        let _ = rtx.send(r);
                    }
                    out.write(&o).await;
                }
            }
        }
    };
    let writer = async {
        let mut line = LineEdit::default();
        loop {
            let (echo, send) = tokio::select! {
                Some(r) = rrx.recv() => (vec![], r),
                c = rx.recv() => match c {
                    None => std::future::pending().await,
                    Some(Cmd::Resize(c, r)) => (vec![], tn.lock().unwrap().resize(c, r)),
                    Some(Cmd::Data(d)) => {
                        let t = tn.lock().unwrap();
                        if t.remote_echo() { (vec![], t.encode(&d)) } else { let (e, s) = line.feed(&d); (e, t.encode(&s)) }
                    }
                },
            };
            out.write(&echo).await;
            if let Err(e) = wr.write_all(&send).await {
                return Err(net_err(&e, &dev.host));
            }
        }
    };
    tokio::select! { r = reader => r, r = writer => r }
}

async fn run_tcp(out: &Out, dev: &Device, mut rx: mpsc::UnboundedReceiver<Cmd>) -> Res<String> {
    if dev.port == 0 {
        return Err("Per una connessione TCP diretta serve il numero di porta.".into());
    }
    let (mut rd, mut wr) = tcp(&dev.host, dev.port).await?.into_split();
    connected(out, "TCP diretto, in chiaro");
    let reader = async {
        let (mut buf, mut last) = (vec![0; 32768], 0u8);
        loop {
            match rd.read(&mut buf).await {
                Ok(0) => return Ok("L'apparecchio ha chiuso la connessione.".to_string()),
                Err(e) => return Err(net_err(&e, &dev.host)),
                Ok(n) => {
                    // Molti servizi usano solo LF: senza CR il testo scalerebbe a gradini
                    let mut o = Vec::with_capacity(n + 16);
                    for &b in &buf[..n] {
                        if b == b'\n' && last != b'\r' {
                            o.push(b'\r')
                        }
                        o.push(b);
                        last = b;
                    }
                    out.write(&o).await;
                }
            }
        }
    };
    let writer = async {
        let mut line = LineEdit::default();
        while let Some(c) = rx.recv().await {
            if let Cmd::Data(d) = c {
                let (echo, send) = line.feed(&d);
                out.write(&echo).await;
                let send: Vec<u8> = send.iter().flat_map(|&b| if b == b'\r' { vec![b'\r', b'\n'] } else { vec![b] }).collect();
                if let Err(e) = wr.write_all(&send).await {
                    return Err(net_err(&e, &dev.host));
                }
            }
        }
        std::future::pending().await
    };
    tokio::select! { r = reader => r, r = writer => r }
}

/// Raccoglie per pochi millisecondi i byte lenti, per non inviare un evento a carattere.
pub const COALESCE: Duration = Duration::from_millis(6);
