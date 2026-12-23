//! Condivisioni Windows e NAS (SMB 2 e 3). La radice "/" elenca le condivisioni,
//! poi i percorsi sono "/Condivisione/cartella/file".
use super::{book::Device, files::Entry, net_err, Core, Res};
use serde_json::json;
use smb2::{ClientConfig, ErrorKind, FileInfo, FileTimes, RenameOptions, SmbClient, Tree};
use smb2::pack::FileTime;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

struct Inner {
    client: SmbClient,
    trees: HashMap<String, Tree>,
}

pub struct Smb(tokio::sync::Mutex<Inner>);

pub fn err(e: smb2::Error) -> String {
    match e.kind() {
        ErrorKind::AuthRequired => "Utente o password non accettati.".into(),
        ErrorKind::GuestSessionRefused => "L'apparecchio offre solo l'accesso come ospite, senza password: per sicurezza non viene usato.".into(),
        ErrorKind::SignatureInvalid | ErrorKind::NegotiateValidationFailed => "La risposta dell'apparecchio non è firmata correttamente: collegamento interrotto.".into(),
        ErrorKind::AccessDenied => "Permesso negato dall'apparecchio.".into(),
        ErrorKind::NotFound => "Il file o la cartella non esiste.".into(),
        ErrorKind::AlreadyExists => "Esiste già un elemento con questo nome.".into(),
        ErrorKind::SharingViolation => "Il file è in uso da un altro programma.".into(),
        ErrorKind::DiskFull => "Il disco dell'apparecchio è pieno.".into(),
        ErrorKind::ConnectionLost | ErrorKind::SessionExpired => "La connessione con l'apparecchio è caduta.".into(),
        ErrorKind::TimedOut => "L'apparecchio non risponde.".into(),
        ErrorKind::InvalidName => "Nome non valido.".into(),
        _ => format!("Errore SMB: {e}"),
    }
}

/// "/Film/a/b" -> ("Film", "a/b")
pub fn split(p: &str) -> (String, String) {
    let t = p.trim_matches('/');
    let (a, b) = t.split_once('/').unwrap_or((t, ""));
    (a.into(), b.into())
}

/// Risolve "." e ".." come farebbe un server.
pub fn clean(p: &str) -> String {
    let mut v: Vec<&str> = vec![];
    for x in p.split('/') {
        match x {
            "" | "." => {}
            ".." => {
                v.pop();
            }
            x => v.push(x),
        }
    }
    format!("/{}", v.join("/"))
}

fn secs(t: FileTime) -> u64 {
    t.to_system_time().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}

fn attrs(a: smb2::FileAttributes) -> String {
    let b = a.bits();
    [(0x10, 'D'), (0x20, 'A'), (1, 'R'), (2, 'H'), (4, 'S')].iter().filter(|x| b & x.0 != 0).map(|x| x.1).collect()
}

fn from_info(name: String, i: &FileInfo) -> Entry {
    Entry { name, dir: i.is_directory, link: i.reparse_tag.is_some(), size: if i.is_directory { 0 } else { i.size }, time: secs(i.modified), mode: attrs(i.attributes) }
}

const ROOT: &str = "Qui ci sono solo le condivisioni: aprine una.";

impl Inner {
    async fn tree(&mut self, share: &str) -> Res<Tree> {
        if share.is_empty() {
            return Err(ROOT.into());
        }
        if let Some(t) = self.trees.get(share) {
            return Ok(t.clone());
        }
        let t = self.client.connect_share(share).await.map_err(err)?;
        self.trees.insert(share.into(), t.clone());
        Ok(t)
    }
}

impl Smb {
    pub async fn alive(&self) -> bool {
        !self.0.lock().await.client.is_disconnected()
    }

    pub async fn list(&self, path: &str) -> Res<Vec<Entry>> {
        let (share, dir) = split(path);
        let mut g = self.0.lock().await;
        if share.is_empty() {
            let v = g.client.list_shares().await.map_err(err)?;
            // Solo dischi, senza le condivisioni amministrative (C$, IPC$)
            return Ok(v.into_iter().filter(|s| s.share_type & 0xffff == 0 && !s.name.ends_with('$')).map(|s| Entry { name: s.name, dir: true, link: false, size: 0, time: 0, mode: String::new() }).collect());
        }
        let mut t = g.tree(&share).await?;
        let v = g.client.list_directory(&mut t, &dir).await.map_err(err)?;
        Ok(v.into_iter()
            .filter(|e| e.name != "." && e.name != ".." && !e.name.contains('/'))
            .map(|e| Entry { dir: e.is_directory, link: e.reparse_tag.is_some(), size: if e.is_directory { 0 } else { e.size }, time: secs(e.modified), mode: attrs(e.attributes), name: e.name })
            .collect())
    }

    pub async fn stat(&self, path: &str) -> Res<Option<Entry>> {
        let (share, p) = split(path);
        if p.is_empty() {
            return Ok(Some(Entry { name: share, dir: true, link: false, size: 0, time: 0, mode: String::new() }));
        }
        let mut g = self.0.lock().await;
        let mut t = g.tree(&share).await?;
        match g.client.stat(&mut t, &p).await {
            Ok(i) => Ok(Some(from_info(p.rsplit('/').next().unwrap_or("").into(), &i))),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(err(e)),
        }
    }

    pub async fn mkdir(&self, path: &str) -> Res<()> {
        let (share, p) = split(path);
        if p.is_empty() {
            return Err(ROOT.into());
        }
        let mut g = self.0.lock().await;
        let t = g.tree(&share).await?;
        g.client.create_directory(&t, &p).await.map_err(err)
    }

    pub async fn rename(&self, a: &str, b: &str, replace: bool) -> Res<()> {
        let ((s1, p1), (s2, p2)) = (split(a), split(b));
        if p1.is_empty() || p2.is_empty() || s1 != s2 {
            return Err(ROOT.into());
        }
        let mut g = self.0.lock().await;
        let t = g.tree(&s1).await?;
        g.client.rename_with(&t, &p1, &p2, RenameOptions::new().replace_if_exists(replace)).await.map_err(err)
    }

    /// `kind`: 0 file, 1 cartella vuota, 2 collegamento
    pub async fn remove(&self, path: &str, kind: u8) -> Res<()> {
        let (share, p) = split(path);
        if p.is_empty() {
            return Err("Una condivisione non si elimina da qui.".into());
        }
        let mut g = self.0.lock().await;
        let t = g.tree(&share).await?;
        match kind {
            1 => g.client.delete_directory(&t, &p).await,
            2 => g.client.delete_link(&t, &p).await,
            _ => g.client.delete_file(&t, &p).await,
        }
        .map_err(err)
    }

    pub async fn open(&self, path: &str) -> Res<smb2::FileDownload<'static>> {
        let (share, p) = split(path);
        let mut g = self.0.lock().await;
        let t = g.tree(&share).await?;
        g.client.open_file_download(&t, &p).await.map_err(err)
    }

    pub async fn create(&self, path: &str) -> Res<smb2::FileWriter> {
        let (share, p) = split(path);
        if p.is_empty() {
            return Err(ROOT.into());
        }
        let mut g = self.0.lock().await;
        let t = g.tree(&share).await?;
        g.client.create_file_writer(&t, &p).await.map_err(err)
    }

    pub async fn set_time(&self, path: &str, s: u64) {
        let (share, p) = split(path);
        let mut g = self.0.lock().await;
        if let Ok(t) = g.tree(&share).await {
            let when = FileTime::from_system_time(UNIX_EPOCH + Duration::from_secs(s));
            let _ = g.client.set_times(&t, &p, FileTimes::new().set_modified(when)).await;
        }
    }

    /// (totale, libero) in byte della condivisione.
    pub async fn space(&self, share: &str) -> Res<(u64, u64)> {
        let mut g = self.0.lock().await;
        let mut t = g.tree(share).await?;
        let i = g.client.fs_info(&mut t).await.map_err(err)?;
        Ok((i.total_bytes, i.free_bytes))
    }
}

pub async fn connect(core: &Arc<Core>, d: &Device) -> Res<Arc<Smb>> {
    if let Some(s) = core.smb.lock().await.get(&d.id).cloned() {
        if s.alive().await {
            return Ok(s);
        }
    }
    let host = d.host.trim();
    // Prima la porta: distingue "spento" da "password errata"
    drop(super::tcp(host, port(d)).await?);
    let user = if d.smb_user.trim().is_empty() { d.user.trim() } else { d.smb_user.trim() };
    let user = if user.is_empty() {
        core.ask("user", json!({ "device": d.label() })).await.and_then(|v| v.into_iter().next()).filter(|u| !u.is_empty()).ok_or("Collegamento annullato.")?
    } else {
        user.into()
    };
    let (domain, name) = user.split_once('\\').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((String::new(), user.clone()));
    let sk = format!("smb:{}", d.id);
    // Su un NAS la password è di solito la stessa di SSH: si prova una volta sola
    let mut stored = core.secrets.get(&sk).or_else(|| if user == d.user.trim() { core.secrets.get(&format!("pw:{}", d.id)) } else { None });
    let mut failed = false;
    for _ in 0..4 {
        let from_store = stored.is_some();
        let (pw, keep) = match stored.take() {
            Some(p) => (p, false),
            None => {
                let v = core.ask("password", json!({ "device": format!("{} (condivisioni)", d.label()), "user": user, "retry": failed, "can_save": !d.id.starts_with("tmp:") })).await.ok_or("Collegamento annullato.")?;
                (v.first().cloned().unwrap_or_default(), v.get(1).is_some_and(|s| s == "save"))
            }
        };
        let cfg = ClientConfig {
            addr: if host.contains(':') { format!("[{host}]:{}", port(d)) } else { format!("{host}:{}", port(d)) },
            timeout: Duration::from_secs(12),
            username: name.clone(),
            password: pw.clone(),
            domain: domain.clone(),
            auto_reconnect: true,
            // Un server non deve poterci mandare altrove con le nostre credenziali
            dfs_enabled: false,
            ..Default::default()
        };
        match SmbClient::connect(cfg).await {
            Ok(client) => {
                if keep {
                    if let Err(e) = core.secrets.set(&sk, &pw) {
                        core.ui.emit("notice", json!({ "text": e }));
                    }
                }
                let s = Arc::new(Smb(tokio::sync::Mutex::new(Inner { client, trees: HashMap::new() })));
                core.smb.lock().await.insert(d.id.clone(), s.clone());
                return Ok(s);
            }
            Err(e) if matches!(e.kind(), ErrorKind::AuthRequired | ErrorKind::AccessDenied) => {
                failed = true;
                if from_store {
                    core.secrets.delete(&sk);
                }
            }
            Err(smb2::Error::Io(e)) => return Err(net_err(&e, host)),
            Err(e) => return Err(err(e)),
        }
    }
    Err(format!("{} non ha accettato utente e password.", d.label()))
}

fn port(d: &Device) -> u16 {
    // La porta della scheda riguarda SMB solo se l'apparecchio è di sole condivisioni
    if d.proto == "smb" { d.port_or(445) } else { 445 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percorsi() {
        assert_eq!(split("/Film/a/b.mkv"), ("Film".into(), "a/b.mkv".into()));
        assert_eq!(split("/"), ("".into(), "".into()));
        assert_eq!(clean("/Film/a/../../../x"), "/x");
        assert_eq!(clean(""), "/");
    }
}
