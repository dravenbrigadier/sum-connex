//! Versioni conservate su questo computer: copie delle configurazioni e versioni
//! precedenti dei file modificati. Una versione nuova si salva solo se il contenuto è cambiato.
use super::{book::Device, files, ssh, Core, Res};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

const KEEP: usize = 40;
const MAX_FILE: usize = 5 << 20;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Version {
    pub time: u64,
    pub size: u64,
    pub sha: String,
    /// "copia" oppure "modifica" (com'era prima di una modifica)
    pub why: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Item {
    pub path: String,
    /// Ultimo controllo riuscito, anche se non era cambiato nulla
    pub checked: u64,
    pub versions: Vec<Version>,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub(crate) fn hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// Id e percorsi arrivano da fuori: nelle cartelle si usano solo le loro impronte.
fn dir(core: &Core, dev: &str, path: &str) -> PathBuf {
    core.book.dir.join("copie").join(&hex(dev.as_bytes())[..16]).join(&hex(path.as_bytes())[..20])
}

fn load(d: &std::path::Path) -> Option<Item> {
    serde_json::from_slice(&std::fs::read(d.join("indice.json")).ok()?).ok()
}

/// Restituisce `true` se il contenuto era nuovo.
pub fn store(core: &Core, dev: &str, path: &str, data: &[u8], why: &str) -> Res<bool> {
    let e = |e: std::io::Error| format!("Copia non salvata: {e}");
    let d = dir(core, dev, path);
    std::fs::create_dir_all(&d).map_err(e)?;
    let mut it = load(&d).unwrap_or_default();
    it.path = path.into();
    it.checked = now();
    let sha = hex(data);
    let new = it.versions.last().map(|v| &v.sha) != Some(&sha);
    if new {
        std::fs::write(d.join(&sha), data).map_err(e)?;
        it.versions.push(Version { time: now(), size: data.len() as u64, sha, why: why.into() });
        while it.versions.len() > KEEP {
            let old = it.versions.remove(0);
            if !it.versions.iter().any(|v| v.sha == old.sha) {
                let _ = std::fs::remove_file(d.join(old.sha));
            }
        }
    }
    let tmp = d.join("indice.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&it).unwrap_or_default()).and_then(|_| std::fs::rename(&tmp, d.join("indice.json"))).map_err(e)?;
    Ok(new)
}

pub fn list(core: &Core, dev: &str) -> Vec<Item> {
    let d = core.book.dir.join("copie").join(&hex(dev.as_bytes())[..16]);
    let mut v: Vec<Item> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| load(&e.path())).collect();
    v.sort_by(|a, b| a.path.cmp(&b.path));
    v
}

pub fn read(core: &Core, dev: &str, path: &str, sha: &str) -> Res<Vec<u8>> {
    if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Versione non valida.".into());
    }
    let v = std::fs::read(dir(core, dev, path).join(sha)).map_err(|e| format!("Versione non leggibile: {e}"))?;
    if hex(&v) != sha {
        return Err("Questa versione è rovinata sul disco.".into());
    }
    Ok(v)
}

/// Copia tutti i percorsi indicati nella scheda. (nuove versioni, controllati, problemi)
pub async fn run(core: &Arc<Core>, d: &Device, quiet: bool) -> Res<(usize, usize, Vec<String>)> {
    let _one = core.copies.lock().await;
    if d.backup.is_empty() {
        return Err("Nella scheda non è indicato nessun percorso da copiare.".into());
    }
    // La connessione resta viva finché serve
    let conn = if d.proto == "ssh" { Some(if quiet { ssh::connect_quiet(core, d).await? } else { ssh::connect(core, d).await? }) } else { None };
    if quiet && conn.is_none() {
        return Err(ssh::NEEDS_USER.into());
    }
    let mut fs = None;
    let (mut new, mut seen, mut bad) = (0, 0, vec![]);
    for p in d.backup.iter().map(|p| p.trim()).filter(|p| !p.is_empty()) {
        let mut part = vec![];
        let r: Res<Vec<(String, Vec<u8>)>> = async {
            if let Some(cmd) = p.strip_prefix('!') {
                let c = conn.as_ref().ok_or("i comandi richiedono SSH.")?;
                let (o, code) = ssh::exec(c, cmd.trim(), MAX_FILE, 30).await?;
                if code.unwrap_or(0) != 0 || o.is_empty() {
                    return Err("il comando non è riuscito.".into());
                }
                return Ok(vec![(p.to_string(), o)]);
            }
            if fs.is_none() {
                fs = Some(files::get(core, Some(d)).await?);
            }
            let f = fs.as_ref().unwrap();
            let e = f.stat(p).await?.ok_or("non esiste.")?;
            let mut out = vec![];
            if !e.dir {
                let (v, cut) = f.read(p, MAX_FILE).await?;
                if cut {
                    return Err("supera i 5 MB.".into());
                }
                out.push((p.to_string(), v));
            } else {
                // Di una cartella solo i file diretti e non enormi
                for c in f.list(p).await?.entries.into_iter().filter(|c| !c.dir && c.size <= 1 << 20).take(200) {
                    let q = f.join(p, &c.name);
                    // Un file non leggibile non deve far perdere gli altri
                    match f.read(&q, MAX_FILE).await {
                        Ok(v) => out.push((q, v.0)),
                        Err(e) => part.push(format!("{q}: {e}")),
                    }
                }
            }
            Ok(out)
        }
        .await;
        bad.append(&mut part);
        match r {
            Err(e) => bad.push(format!("{p}: {e}")),
            Ok(v) => {
                for (q, data) in v {
                    seen += 1;
                    new += store(core, &d.id, &q, &data, "copia")? as usize;
                }
            }
        }
    }
    Ok((new, seen, bad))
}

/// Apparecchi la cui copia periodica è scaduta.
pub fn due(core: &Core) -> Vec<Device> {
    let t = now();
    core.book
        .devices()
        .into_iter()
        .filter(|d| d.backup_days > 0 && !d.backup.is_empty())
        .filter(|d| {
            let last = list(core, &d.id).iter().filter(|i| i.versions.iter().any(|v| v.why == "copia")).map(|i| i.checked).max().unwrap_or(0);
            t.saturating_sub(last) >= d.backup_days as u64 * 86_400
        })
        .collect()
}

pub struct Text {
    pub text: String,
    pub crlf: bool,
    pub bom: bool,
}

/// Testo modificabile: solo UTF-8, con i fine riga ricordati per rimetterli uguali.
pub fn to_text(v: &[u8]) -> Res<Text> {
    let bom = v.starts_with(&[0xef, 0xbb, 0xbf]);
    let s = std::str::from_utf8(if bom { &v[3..] } else { v }).map_err(|_| "Non è un file di testo UTF-8: modificarlo qui potrebbe rovinarlo. Copialo con F5.")?;
    if s.contains('\0') {
        return Err("È un file binario: copialo con F5 e aprilo con il suo programma.".into());
    }
    let crlf = s.contains("\r\n");
    if crlf && s.replace("\r\n", "").contains('\n') || s.replace("\r\n", "").contains('\r') {
        return Err("Il file mescola fine riga diversi: per non cambiarli va modificato con un altro programma.".into());
    }
    Ok(Text { text: s.replace("\r\n", "\n"), crlf, bom })
}

pub fn from_text(t: &str, crlf: bool, bom: bool) -> Vec<u8> {
    let t = t.replace("\r\n", "\n");
    let t = if crlf { t.replace('\n', "\r\n") } else { t };
    let mut v = if bom { vec![0xef, 0xbb, 0xbf] } else { vec![] };
    v.extend(t.as_bytes());
    v
}

/// Scrive un file già esistente al suo posto, così proprietario e permessi non cambiano.
/// La versione di prima viene conservata su questo computer. `sha`: contenuto atteso, per
/// accorgersi se nel frattempo qualcun altro lo ha cambiato.
pub async fn save(core: &Arc<Core>, dev: Option<&Device>, path: &str, data: &[u8], sha: Option<&str>) -> Res<String> {
    let f = files::get(core, dev).await?;
    let (old, cut) = f.read(path, MAX_FILE).await?;
    if cut {
        return Err("Il file supera i 5 MB.".into());
    }
    if sha.is_some_and(|s| s != hex(&old)) {
        return Err("CAMBIATO".into());
    }
    store(core, dev.map_or("locale", |d| &d.id), path, &old, "modifica")?;
    let mut w = f.writer(path).await?;
    w.write(data).await?;
    w.finish().await?;
    let (back, _) = f.read(path, MAX_FILE + 1).await?;
    if back != data {
        return Err("Il file scritto non corrisponde: la versione di prima è tra le copie, ripristinala da lì.".into());
    }
    Ok(hex(data))
}

pub fn sha(v: &[u8]) -> String {
    hex(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fine_riga_conservati() {
        for v in ["a\nb\n", "a\r\nb\r\n", "\u{feff}a\r\nb", ""] {
            let t = to_text(v.as_bytes()).unwrap();
            assert!(!t.text.contains('\r'));
            assert_eq!(from_text(&t.text, t.crlf, t.bom), v.as_bytes());
        }
        assert!(to_text(b"a\r\nb\n").is_err());
        assert!(to_text(&[0xe8, b'a']).is_err());
        assert!(to_text(b"a\0b").is_err());
    }
}
