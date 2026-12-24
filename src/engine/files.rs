//! Un'unica vista sui file: locali, SFTP o condivisioni SMB.
use super::{book::Device, smb, ssh, Core, Res};
use russh_sftp::client::{error::Error as SErr, SftpSession};
use russh_sftp::protocol::{FileAttributes, OpenFlags, StatusCode};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub struct Remote {
    pub conn: Arc<ssh::Conn>,
    pub s: SftpSession,
    pub home: String,
}

#[derive(Clone)]
pub enum Fs {
    Local,
    Sftp(Arc<Remote>),
    Smb(Arc<smb::Smb>),
}

#[derive(Serialize, Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    pub link: bool,
    pub size: u64,
    /// Secondi dal 1970, 0 se ignoto
    pub time: u64,
    /// rwxr-xr-x per SFTP, attributi per i file locali
    pub mode: String,
}

#[derive(Serialize)]
pub struct Listing {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<Entry>,
}

pub fn serr(e: SErr) -> String {
    match e {
        SErr::Status(s) => match s.status_code {
            StatusCode::NoSuchFile => "Il file o la cartella non esiste.".into(),
            StatusCode::PermissionDenied => "Permesso negato dall'apparecchio.".into(),
            StatusCode::OpUnsupported => "L'apparecchio non supporta questa operazione.".into(),
            _ => format!("L'apparecchio ha risposto: {}", s.error_message),
        },
        SErr::Timeout => "L'apparecchio non risponde.".into(),
        e => format!("Errore SFTP: {e}"),
    }
}

pub fn ioerr(e: std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        NotFound => "Il file o la cartella non esiste.".into(),
        PermissionDenied => "Windows non consente l'accesso.".into(),
        StorageFull => "Il disco è pieno.".into(),
        _ => e.to_string(),
    }
}

/// `dev` assente significa questo computer.
pub async fn get(core: &Arc<Core>, dev: Option<&Device>) -> Res<Fs> {
    let Some(d) = dev else { return Ok(Fs::Local) };
    if d.proto == "smb" || d.via == "smb" {
        return Ok(Fs::Smb(smb::connect(core, d).await?));
    }
    if d.proto != "ssh" {
        return Err("I file si aprono su apparecchi con SSH (SFTP) o condivisioni Windows (SMB).".into());
    }
    let mut g = core.sftp.lock().await;
    if let Some(r) = g.get(&d.id) {
        if !r.conn.handle.is_closed() {
            return Ok(Fs::Sftp(r.clone()));
        }
        g.remove(&d.id);
    }
    // Il blocco non resta preso mentre l'utente scrive la password
    drop(g);
    let conn = ssh::connect(core, d).await?;
    let ch = conn.handle.channel_open_session().await.map_err(ssh::err)?;
    ch.request_subsystem(true, "sftp").await.map_err(ssh::err)?;
    let s = SftpSession::new(ch.into_stream())
        .await
        .map_err(|_| format!("{} non offre SFTP. Su un NAS va attivato nelle impostazioni dei servizi file.", d.label()))?;
    s.set_timeout(30);
    let home = s.canonicalize(".").await.map(|p| p.to_string()).unwrap_or_else(|_| "/".into());
    let r = Arc::new(Remote { conn, s, home });
    core.sftp.lock().await.insert(d.id.clone(), r.clone());
    Ok(Fs::Sftp(r))
}

pub fn rwx(p: u32) -> String {
    (0..9).map(|i| if p & (0o400 >> i) != 0 { ['r', 'w', 'x'][i % 3] } else { '-' }).collect()
}

fn entry(name: String, a: &FileAttributes) -> Entry {
    Entry { name, dir: a.is_dir(), link: a.is_symlink(), size: a.size.unwrap_or(0), time: a.mtime.unwrap_or(0) as u64, mode: a.permissions.map(rwx).unwrap_or_default() }
}

fn local_entry(p: &Path) -> std::io::Result<Entry> {
    let l = std::fs::symlink_metadata(p)?;
    let m = if l.is_symlink() { std::fs::metadata(p).unwrap_or_else(|_| l.clone()) } else { l.clone() };
    let secs = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    Ok(Entry {
        name: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        dir: m.is_dir(),
        link: l.is_symlink(),
        size: if m.is_dir() { 0 } else { m.len() },
        time: secs,
        mode: attrs(&m),
    })
}

#[cfg(windows)]
fn attrs(m: &std::fs::Metadata) -> String {
    use std::os::windows::fs::MetadataExt;
    let a = m.file_attributes();
    [(0x10, 'D'), (0x20, 'A'), (1, 'R'), (2, 'H'), (4, 'S')].iter().filter(|x| a & x.0 != 0).map(|x| x.1).collect()
}
#[cfg(not(windows))]
fn attrs(m: &std::fs::Metadata) -> String {
    use std::os::unix::fs::PermissionsExt;
    rwx(m.permissions().mode())
}

/// Un nome scelto da un server può contenere percorsi o caratteri che Windows interpreta.
pub fn safe_local_name(n: &str) -> Res<String> {
    if n.is_empty() || n == "." || n == ".." {
        return Err(format!("Nome di file non valido: {n:?}"));
    }
    let mut s: String = n.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let t = s.trim_end_matches([' ', '.']).len();
    if t < s.len() {
        s.truncate(t);
        s.push('_');
    }
    let stem = s.split('.').next().unwrap_or("").trim_end().to_uppercase();
    let dev = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || (stem.chars().count() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit() || "¹²³".contains(c)));
    Ok(if dev { format!("_{s}") } else { s })
}

/// Nome scritto dall'utente per una cartella o una rinomina.
pub fn check_new_name(n: &str) -> Res<()> {
    if n.is_empty() || n == "." || n == ".." || n.contains(['/', '\\', '\0']) {
        return Err("Nome non valido.".into());
    }
    Ok(())
}

pub enum Reader {
    Io(Box<dyn AsyncRead + Send + Unpin>, Vec<u8>),
    Smb(Box<smb2::FileDownload<'static>>),
}

impl Reader {
    /// Il prossimo pezzo, `None` alla fine.
    pub async fn next(&mut self) -> Res<Option<Vec<u8>>> {
        match self {
            Reader::Io(r, buf) => {
                let n = r.read(buf).await.map_err(ioerr)?;
                Ok((n > 0).then(|| buf[..n].to_vec()))
            }
            Reader::Smb(d) => match d.next_chunk().await {
                None => Ok(None),
                Some(c) => c.map(Some).map_err(smb::err),
            },
        }
    }
}

pub enum Writer {
    Io(Box<dyn AsyncWrite + Send + Unpin>),
    Smb(Box<smb2::FileWriter>),
}

impl Writer {
    pub async fn write(&mut self, d: &[u8]) -> Res<()> {
        match self {
            Writer::Io(w) => w.write_all(d).await.map_err(ioerr),
            Writer::Smb(w) => w.write_chunk(d).await.map_err(smb::err),
        }
    }
    pub async fn abandon(self) {
        if let Writer::Smb(w) = self {
            let _ = tokio::time::timeout(std::time::Duration::from_secs(10), w.abort()).await;
        }
    }
    pub async fn finish(self) -> Res<()> {
        match self {
            Writer::Io(mut w) => {
                w.flush().await.map_err(ioerr)?;
                w.shutdown().await.map_err(ioerr)
            }
            Writer::Smb(w) => w.finish().await.map(|_| ()).map_err(smb::err),
        }
    }
}

impl Fs {
    pub fn join(&self, dir: &str, name: &str) -> String {
        match self {
            Fs::Local => Path::new(dir).join(name).to_string_lossy().into_owned(),
            _ => format!("{}/{name}", dir.trim_end_matches('/')),
        }
    }

    pub fn parent(&self, p: &str) -> Option<String> {
        match self {
            Fs::Local => Path::new(p).parent().map(|x| x.to_string_lossy().into_owned()).filter(|x| !x.is_empty()),
            _ => {
                let t = p.trim_end_matches('/');
                t.rfind('/').map(|i| if i == 0 { "/".into() } else { t[..i].to_string() })
            }
        }
    }

    pub fn base(p: &str) -> String {
        p.trim_end_matches(['/', '\\']).rsplit(['/', if cfg!(windows) { '\\' } else { '/' }]).next().unwrap_or("").to_string()
    }

    /// Percorso vuoto: la cartella personale.
    pub async fn list(&self, path: &str) -> Res<Listing> {
        let (path, mut entries) = match self {
            Fs::Local => {
                let p = if path.is_empty() { home() } else { PathBuf::from(path) };
                let q = p.clone();
                let v = tokio::task::spawn_blocking(move || {
                    Ok::<_, std::io::Error>(std::fs::read_dir(&q)?.flatten().filter_map(|e| local_entry(&e.path()).ok()).collect::<Vec<_>>())
                });
                (p.to_string_lossy().into_owned(), v.await.map_err(|e| e.to_string())?.map_err(ioerr)?)
            }
            Fs::Sftp(r) => {
                let p = if path.is_empty() { r.home.clone() } else { r.s.canonicalize(path).await.map_err(serr)?.to_string() };
                let mut v = vec![];
                for e in r.s.read_dir(p.as_str()).await.map_err(serr)? {
                    let name = e.file_name().to_string();
                    if name == "." || name == ".." || name.contains('/') {
                        continue;
                    }
                    let mut x = entry(name, &e.metadata());
                    if x.link {
                        // Serve sapere se il collegamento porta a una cartella
                        if let Ok(m) = r.s.metadata(self.join(&p, &x.name)).await {
                            x.dir = m.is_dir();
                            x.size = m.size.unwrap_or(0);
                        }
                    }
                    if x.dir {
                        x.size = 0
                    }
                    v.push(x);
                }
                (p, v)
            }
            Fs::Smb(r) => {
                let p = smb::clean(path);
                let v = r.list(&p).await?;
                (p, v)
            }
        };
        entries.sort_by_cached_key(|e| (!e.dir, e.name.to_lowercase()));
        Ok(Listing { parent: self.parent(&path), path, entries })
    }

    /// Senza seguire i collegamenti. `None` se non esiste.
    pub async fn stat(&self, p: &str) -> Res<Option<Entry>> {
        match self {
            Fs::Local => match local_entry(Path::new(p)) {
                Ok(e) => Ok(Some(e)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(ioerr(e)),
            },
            Fs::Sftp(r) => match r.s.symlink_metadata(p).await {
                Ok(a) => {
                    let mut e = entry(Self::base(p), &a);
                    if e.link {
                        if let Ok(m) = r.s.metadata(p).await {
                            e.dir = m.is_dir();
                            e.size = m.size.unwrap_or(0);
                        }
                    }
                    Ok(Some(e))
                }
                Err(SErr::Status(s)) if s.status_code == StatusCode::NoSuchFile => Ok(None),
                Err(e) => Err(serr(e)),
            },
            Fs::Smb(r) => r.stat(p).await,
        }
    }

    pub async fn mkdir(&self, p: &str) -> Res<()> {
        match self {
            Fs::Local => tokio::fs::create_dir(p).await.map_err(ioerr),
            Fs::Sftp(r) => r.s.create_dir(p).await.map_err(serr),
            Fs::Smb(r) => r.mkdir(p).await,
        }
    }

    /// Toglie una cartella solo se è vuota.
    pub async fn rmdir(&self, p: &str) -> Res<()> {
        match self {
            Fs::Local => tokio::fs::remove_dir(p).await.map_err(ioerr),
            Fs::Sftp(r) => r.s.remove_dir(p).await.map_err(serr),
            Fs::Smb(r) => r.remove(p, 1).await,
        }
    }

    /// Nomi come su Windows: maiuscole uguali alle minuscole e alcuni caratteri vietati
    pub fn windows(&self) -> bool {
        matches!(self, Fs::Smb(_)) || (cfg!(windows) && matches!(self, Fs::Local))
    }

    pub async fn rename(&self, a: &str, b: &str) -> Res<()> {
        if self.stat(b).await?.is_some() && a.to_lowercase() != b.to_lowercase() {
            return Err("Esiste già un elemento con questo nome.".into());
        }
        match self {
            Fs::Local => tokio::fs::rename(a, b).await.map_err(ioerr),
            Fs::Sftp(r) => r.s.rename(a, b).await.map_err(serr),
            Fs::Smb(r) => r.rename(a, b, false).await,
        }
    }

    /// Mette al suo posto un file appena trasferito, sostituendo quello vecchio.
    pub async fn replace(&self, tmp: &str, to: &str) -> Res<()> {
        match self {
            Fs::Local => tokio::fs::rename(tmp, to).await.map_err(ioerr),
            Fs::Sftp(r) => {
                if self.stat(to).await?.is_none() {
                    return r.s.rename(tmp, to).await.map_err(serr);
                }
                if let Ok(true) = r.s.posix_rename(tmp, to).await {
                    return Ok(());
                }
                // Senza rinomina atomica: il vecchio si toglie solo a copia finita
                r.s.remove_file(to).await.map_err(serr)?;
                r.s.rename(tmp, to).await.map_err(serr)
            }
            Fs::Smb(r) => r.rename(tmp, to, true).await,
        }
    }

    /// Locale: nel Cestino. Remoto: per sempre, senza seguire i collegamenti.
    pub async fn delete(&self, p: &str) -> Res<()> {
        match self {
            Fs::Local => {
                let p = p.to_string();
                tokio::task::spawn_blocking(move || trash::delete(&p)).await.map_err(|e| e.to_string())?.map_err(|e| format!("Non è stato possibile spostarlo nel Cestino: {e}"))
            }
            Fs::Sftp(r) => {
                let a = r.s.symlink_metadata(p).await.map_err(serr)?;
                if !a.is_dir() {
                    return r.s.remove_file(p).await.map_err(serr);
                }
                // Prima tutto il contenuto, poi le cartelle dalla più interna
                let (mut todo, mut dirs) = (vec![p.to_string()], vec![]);
                while let Some(d) = todo.pop() {
                    for e in r.s.read_dir(d.as_str()).await.map_err(serr)? {
                        let n = e.file_name().to_string();
                        if n == "." || n == ".." {
                            continue;
                        }
                        let q = self.join(&d, &n);
                        if e.metadata().is_dir() {
                            todo.push(q)
                        } else {
                            r.s.remove_file(q).await.map_err(serr)?
                        }
                    }
                    dirs.push(d);
                }
                for d in dirs.iter().rev() {
                    r.s.remove_dir(d.as_str()).await.map_err(serr)?;
                }
                Ok(())
            }
            Fs::Smb(r) => {
                let e = r.stat(p).await?.ok_or("Il file o la cartella non esiste.")?;
                if e.link || !e.dir {
                    return r.remove(p, if e.link { 2 } else { 0 }).await;
                }
                if smb::split(p).1.is_empty() {
                    return Err("Una condivisione non si elimina da qui.".into());
                }
                let (mut todo, mut dirs) = (vec![p.to_string()], vec![]);
                while let Some(d) = todo.pop() {
                    for e in r.list(&d).await? {
                        let q = self.join(&d, &e.name);
                        if e.link {
                            r.remove(&q, 2).await?
                        } else if e.dir {
                            todo.push(q)
                        } else {
                            r.remove(&q, 0).await?
                        }
                    }
                    dirs.push(d);
                }
                for d in dirs.iter().rev() {
                    r.remove(d, 1).await?;
                }
                Ok(())
            }
        }
    }

    pub async fn remove_quiet(&self, p: &str) {
        match self {
            Fs::Local => drop(tokio::fs::remove_file(p).await),
            Fs::Sftp(r) => drop(r.s.remove_file(p).await),
            Fs::Smb(r) => {
                for n in 0..5u64 {
                    if n > 0 {
                        tokio::time::sleep(std::time::Duration::from_millis(100 * n)).await;
                    }
                    if r.remove(p, 0).await.is_ok() || matches!(r.stat(p).await, Ok(None)) {
                        break;
                    }
                }
            }
        }
    }

    pub async fn chmod(&self, p: &str, mode: u32) -> Res<()> {
        match self {
            Fs::Local | Fs::Smb(_) => Err("I permessi si cambiano solo sugli apparecchi collegati con SSH.".into()),
            Fs::Sftp(r) => {
                let mut a = FileAttributes::empty();
                a.permissions = Some(mode & 0o7777);
                r.s.set_metadata(p, a).await.map_err(serr)
            }
        }
    }

    pub async fn reader(&self, p: &str) -> Res<Reader> {
        Ok(match self {
            Fs::Local => Reader::Io(Box::new(tokio::fs::File::open(p).await.map_err(ioerr)?), vec![0; 256 << 10]),
            Fs::Sftp(r) => Reader::Io(Box::new(r.s.open(p).await.map_err(serr)?), vec![0; 256 << 10]),
            Fs::Smb(r) => Reader::Smb(Box::new(r.open(p).await?)),
        })
    }

    pub async fn writer(&self, p: &str) -> Res<Writer> {
        Ok(match self {
            Fs::Local => Writer::Io(Box::new(tokio::fs::File::create(p).await.map_err(ioerr)?)),
            Fs::Sftp(r) => Writer::Io(Box::new(r.s.open_with_flags(p, OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE).await.map_err(serr)?)),
            Fs::Smb(r) => Writer::Smb(Box::new(r.create(p).await?)),
        })
    }

    /// Conserva la data; se non si può, il file resta comunque valido.
    pub async fn set_time(&self, p: &str, secs: u64) {
        if secs == 0 {
            return;
        }
        match self {
            Fs::Local => {
                let p = p.to_string();
                let _ = tokio::task::spawn_blocking(move || std::fs::File::options().write(true).open(p)?.set_modified(UNIX_EPOCH + Duration::from_secs(secs))).await;
            }
            Fs::Sftp(r) => {
                let mut a = FileAttributes::empty();
                a.mtime = u32::try_from(secs).ok();
                a.atime = a.mtime;
                let _ = r.s.set_metadata(p, a).await;
            }
            Fs::Smb(r) => r.set_time(p, secs).await,
        }
    }

    /// Legge al massimo `max` byte; il secondo valore dice se il file era più lungo.
    pub async fn read(&self, p: &str, max: usize) -> Res<(Vec<u8>, bool)> {
        let mut r = self.reader(p).await?;
        let mut v = vec![];
        while let Some(c) = r.next().await? {
            v.extend(c);
            if v.len() > max {
                v.truncate(max);
                return Ok((v, true));
            }
        }
        Ok((v, false))
    }

    /// Prime parti di un file, per F3.
    pub async fn peek(&self, p: &str) -> Res<(String, bool)> {
        let (v, cut) = self.read(p, 256 << 10).await?;
        if v.iter().take(8000).any(|&b| b == 0) {
            return Err("È un file binario: copialo con F5 e aprilo con il suo programma.".into());
        }
        Ok((String::from_utf8_lossy(&v).into_owned(), cut))
    }
}

pub fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_else(|| "/".into())
}

pub fn drives() -> Vec<String> {
    if cfg!(windows) {
        (b'A'..=b'Z').map(|c| format!("{}:\\", c as char)).filter(|d| std::fs::metadata(d).is_ok()).collect()
    } else {
        vec!["/".into()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nomi_ostili() {
        assert_eq!(safe_local_name("..\\..\\avvio.exe").unwrap(), ".._.._avvio.exe");
        assert!(safe_local_name("..").is_err());
        assert_eq!(safe_local_name("nul.txt").unwrap(), "_nul.txt");
        assert_eq!(safe_local_name("a:b").unwrap(), "a_b");
        assert_eq!(safe_local_name("fine. ").unwrap(), "fine_");
        assert_eq!(safe_local_name("Perché no.txt").unwrap(), "Perché no.txt");
    }
    #[test]
    fn permessi() {
        assert_eq!(rwx(0o100754), "rwxr-xr--");
    }
}
