//! Sauvegarde de la progression : localStorage sur le web, un fichier JSON ailleurs.

use nanoserde::{DeJson, SerJson};

#[derive(Clone, Debug, SerJson, DeJson)]
pub struct SaveData {
    /// Plus haut niveau de campagne débloqué (index 0).
    pub unlocked: u32,
    /// Niveaux de campagne réussis.
    pub done: Vec<bool>,
    /// Niveau courant du mode infini (1 = premier).
    pub endless: u32,
    /// Meilleur niveau atteint en mode infini.
    pub endless_best: u32,
    /// Bonus en réserve : annuler, place en plus, aimant.
    pub boosters: Vec<u32>,
    pub sound: bool,
    /// Formes sur les voitures, en plus des couleurs.
    pub symbols: bool,
    /// Conseils déjà montrés.
    pub hints: Vec<String>,
}

impl Default for SaveData {
    fn default() -> SaveData {
        SaveData {
            unlocked: 0,
            done: Vec::new(),
            endless: 1,
            endless_best: 0,
            boosters: vec![3, 2, 2],
            sound: true,
            symbols: true,
            hints: Vec::new(),
        }
    }
}

const KEY: &str = "bouchon_save_v1";

impl SaveData {
    pub fn load() -> SaveData {
        let mut s = backend::read(KEY).and_then(|t| SaveData::deserialize_json(&t).ok()).unwrap_or_default();
        while s.boosters.len() < 3 {
            s.boosters.push(1);
        }
        s
    }

    pub fn store(&self) {
        backend::write(KEY, &self.serialize_json());
    }

    pub fn is_done(&self, i: usize) -> bool {
        self.done.get(i).copied().unwrap_or(false)
    }

    pub fn set_done(&mut self, i: usize) {
        if self.done.len() <= i {
            self.done.resize(i + 1, false);
        }
        self.done[i] = true;
    }

    pub fn seen(&self, hint: &str) -> bool {
        self.hints.iter().any(|h| h == hint)
    }

    pub fn mark_seen(&mut self, hint: &str) {
        if !self.seen(hint) {
            self.hints.push(hint.to_string());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod backend {
    /// Version du plugin JS `bouchon_storage` (vérifiée par le chargeur de miniquad).
    #[no_mangle]
    pub extern "C" fn bouchon_storage_crate_version() -> u32 {
        1
    }

    extern "C" {
        fn bouchon_storage_get(key_ptr: *const u8, key_len: u32) -> u32;
        fn bouchon_storage_take(dst: *mut u8, len: u32);
        fn bouchon_storage_set(key_ptr: *const u8, key_len: u32, val_ptr: *const u8, val_len: u32);
    }

    pub fn read(key: &str) -> Option<String> {
        unsafe {
            let n = bouchon_storage_get(key.as_ptr(), key.len() as u32);
            if n == 0 {
                return None;
            }
            let mut buf = vec![0u8; n as usize];
            bouchon_storage_take(buf.as_mut_ptr(), n);
            String::from_utf8(buf).ok()
        }
    }

    pub fn write(key: &str, value: &str) {
        unsafe { bouchon_storage_set(key.as_ptr(), key.len() as u32, value.as_ptr(), value.len() as u32) }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod backend {
    use std::path::PathBuf;

    fn dir() -> Option<PathBuf> {
        if cfg!(target_os = "android") {
            return Some(PathBuf::from("/data/data/fr.guiwald.bouchon/files"));
        }
        let home = std::env::var_os("HOME")?;
        let mut p = PathBuf::from(home);
        if cfg!(target_os = "macos") {
            p.push("Library/Application Support/bouchon");
        } else {
            p.push(".local/share/bouchon");
        }
        Some(p)
    }

    pub fn read(key: &str) -> Option<String> {
        std::fs::read_to_string(dir()?.join(format!("{key}.json"))).ok()
    }

    pub fn write(key: &str, value: &str) {
        if let Some(d) = dir() {
            let _ = std::fs::create_dir_all(&d);
            let tmp = d.join(format!("{key}.json.tmp"));
            if std::fs::write(&tmp, value).is_ok() {
                let _ = std::fs::rename(&tmp, d.join(format!("{key}.json")));
            }
        }
    }
}
