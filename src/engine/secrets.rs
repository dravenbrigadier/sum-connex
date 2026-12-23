//! Password e chiavi: nel Gestore credenziali di Windows. Quando è pieno (rifiuta con l'errore 8, capita
//! con centinaia di voci di altri programmi) si usa un file cifrato da Windows con DPAPI, leggibile
//! solo dallo stesso utente sullo stesso computer. In chiaro, mai.
use super::Res;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const SERVICE: &str = "Sum Connex";

pub enum Secrets {
    /// La cartella dei dati, per il file di riserva.
    System(Vault),
    /// Solo in memoria: per i collaudi.
    Memory(Mutex<HashMap<String, String>>),
}

impl Secrets {
    pub fn system(dir: &Path) -> Secrets {
        Secrets::System(Vault { file: dir.join("segreti.dat"), lock: Mutex::new(()) })
    }
    pub fn get(&self, key: &str) -> Option<String> {
        match self {
            // La riserva viene prima: se c'è, è stata scritta dopo un rifiuto del Gestore
            Secrets::System(v) => v.get(key).or_else(|| keyring::Entry::new(SERVICE, key).ok()?.get_password().ok()),
            Secrets::Memory(m) => m.lock().unwrap().get(key).cloned(),
        }
    }
    pub fn set(&self, key: &str, value: &str) -> Res<()> {
        match self {
            Secrets::System(v) => match keyring::Entry::new(SERVICE, key).and_then(|e| e.set_password(value)) {
                Ok(()) => {
                    v.delete(key);
                    Ok(())
                }
                Err(e) => v.set(key, value).map_err(|x| format!("Password non salvata. Gestore credenziali: {e}. File cifrato: {x}")),
            },
            Secrets::Memory(m) => {
                m.lock().unwrap().insert(key.into(), value.into());
                Ok(())
            }
        }
    }
    pub fn delete(&self, key: &str) {
        match self {
            Secrets::System(v) => {
                v.delete(key);
                if let Ok(e) = keyring::Entry::new(SERVICE, key) {
                    let _ = e.delete_credential();
                }
            }
            Secrets::Memory(m) => {
                m.lock().unwrap().remove(key);
            }
        }
    }
}

/// File di riserva: nome -> valore cifrato.
pub struct Vault {
    file: PathBuf,
    lock: Mutex<()>,
}

impl Vault {
    fn load(&self) -> Res<HashMap<String, Vec<u8>>> {
        match std::fs::read(&self.file) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("file danneggiato ({e})")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
            Err(e) => Err(e.to_string()),
        }
    }
    fn save(&self, m: &HashMap<String, Vec<u8>>) -> Res<()> {
        if m.is_empty() {
            return match std::fs::remove_file(&self.file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            };
        }
        let tmp = self.file.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec(m).map_err(|e| e.to_string())?).and_then(|_| std::fs::rename(&tmp, &self.file)).map_err(|e| e.to_string())
    }
    fn get(&self, key: &str) -> Option<String> {
        let _g = self.lock.lock().unwrap();
        String::from_utf8(crypt(self.load().ok()?.get(key)?, key, false).ok()?).ok()
    }
    fn set(&self, key: &str, value: &str) -> Res<()> {
        let c = crypt(value.as_bytes(), key, true)?;
        let _g = self.lock.lock().unwrap();
        let mut m = self.load()?;
        m.insert(key.into(), c);
        self.save(&m)
    }
    fn delete(&self, key: &str) {
        let _g = self.lock.lock().unwrap();
        if let Ok(mut m) = self.load() {
            if m.remove(key).is_some() {
                let _ = self.save(&m);
            }
        }
    }
}

/// Cifra o decifra con DPAPI. Il nome fa da sale: un valore non si può spostare sotto un altro nome.
#[cfg(windows)]
fn crypt(data: &[u8], key: &str, lock: bool) -> Res<Vec<u8>> {
    use std::ffi::c_void;
    #[repr(C)]
    struct Blob {
        n: u32,
        p: *mut u8,
    }
    type F = unsafe extern "system" fn(*const Blob, *mut c_void, *const Blob, *mut c_void, *mut c_void, u32, *mut Blob) -> i32;
    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(i: *const Blob, d: *mut c_void, e: *const Blob, r: *mut c_void, s: *mut c_void, f: u32, o: *mut Blob) -> i32;
        fn CryptUnprotectData(i: *const Blob, d: *mut c_void, e: *const Blob, r: *mut c_void, s: *mut c_void, f: u32, o: *mut Blob) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(p: *mut c_void) -> *mut c_void;
    }
    let salt = format!("{SERVICE}/{key}");
    let blob = |b: &[u8]| Blob { n: b.len() as u32, p: b.as_ptr() as *mut u8 };
    let (i, e, mut o) = (blob(data), blob(salt.as_bytes()), Blob { n: 0, p: std::ptr::null_mut() });
    let nul = std::ptr::null_mut;
    let f: F = if lock { CryptProtectData } else { CryptUnprotectData };
    // SAFETY: i buffer vivono per tutta la chiamata; l'uscita è di Windows e si libera con LocalFree.
    // 1 = nessuna finestra di richiesta
    unsafe {
        if f(&i, nul(), &e, nul(), nul(), 1, &mut o) == 0 || o.p.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let s = std::slice::from_raw_parts_mut(o.p, o.n as usize);
        let v = s.to_vec();
        s.fill(0);
        LocalFree(o.p.cast());
        Ok(v)
    }
}

#[cfg(not(windows))]
fn crypt(_: &[u8], _: &str, _: bool) -> Res<Vec<u8>> {
    Err("disponibile solo su Windows".into())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn riserva_cifrata() {
        let d = tempfile::tempdir().unwrap();
        let v = || Vault { file: d.path().join("segreti.dat"), lock: Mutex::new(()) };
        v().set("ia:chiave", "sk-prova-è").unwrap();
        v().set("pw:1", "due").unwrap();
        // Si rilegge dopo un riavvio, e sul disco non c'è nulla in chiaro
        assert_eq!(v().get("ia:chiave").as_deref(), Some("sk-prova-è"));
        let m = v().load().unwrap();
        assert!(!m["ia:chiave"].windows(8).any(|w| w == b"sk-prova"));
        assert!(crypt(&m["ia:chiave"], "pw:1", false).is_err(), "vale solo sotto il suo nome");
        v().delete("ia:chiave");
        assert!(v().get("ia:chiave").is_none() && v().get("pw:1").as_deref() == Some("due"));
        v().delete("pw:1");
        assert!(!d.path().join("segreti.dat").exists());
    }
}
