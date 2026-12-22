//! Password nel Gestore credenziali del sistema. Mai su file.
use super::Res;
use std::collections::HashMap;
use std::sync::Mutex;

const SERVICE: &str = "Sum Connex";

pub enum Secrets {
    System,
    /// Solo in memoria: per i collaudi.
    Memory(Mutex<HashMap<String, String>>),
}

impl Secrets {
    pub fn get(&self, key: &str) -> Option<String> {
        match self {
            Secrets::System => keyring::Entry::new(SERVICE, key).ok()?.get_password().ok(),
            Secrets::Memory(m) => m.lock().unwrap().get(key).cloned(),
        }
    }
    pub fn set(&self, key: &str, value: &str) -> Res<()> {
        match self {
            Secrets::System => keyring::Entry::new(SERVICE, key)
                .and_then(|e| e.set_password(value))
                .map_err(|e| format!("Password non salvata nel Gestore credenziali: {e}")),
            Secrets::Memory(m) => {
                m.lock().unwrap().insert(key.into(), value.into());
                Ok(())
            }
        }
    }
    pub fn delete(&self, key: &str) {
        match self {
            Secrets::System => {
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
