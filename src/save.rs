//! Sauvegarde de la progression : localStorage sur le web, un fichier JSON ailleurs.

use bouchon::campaign::CAMPAIGN_VERSION;
use nanoserde::{DeJson, SerJson};

#[derive(Clone, Debug, SerJson, DeJson)]
pub struct SaveData {
    /// Difficulté choisie (0 facile, 1 normal, 2 difficile).
    pub skill: u8,
    /// Code de langue choisi (« fr », « en »…), vide tant que le joueur n'a pas choisi.
    pub lang: String,
    /// Par difficulté : plus haut niveau de campagne débloqué (index 0).
    pub unlocked: Vec<u32>,
    /// Par difficulté : niveaux de campagne réussis.
    pub done: Vec<Vec<bool>>,
    /// Par difficulté : niveau courant du mode infini (1 = premier).
    pub endless: Vec<u32>,
    /// Par difficulté : meilleur niveau atteint en mode infini.
    pub endless_best: Vec<u32>,
    /// Bonus en réserve : annuler, place en plus, aimant.
    pub boosters: Vec<u32>,
    pub sound: bool,
    /// Formes sur les voitures, en plus des couleurs.
    pub symbols: bool,
    /// Conseils déjà montrés.
    pub hints: Vec<String>,
    /// Par difficulté : version de la campagne à laquelle se rapportent `unlocked` et `done`
    /// (voir [`CAMPAIGN_VERSION`]). Absente des sauvegardes de la v0.1 : version 1.
    #[nserde(default)]
    pub campaign_ver: Vec<u32>,
}

impl Default for SaveData {
    fn default() -> SaveData {
        SaveData {
            skill: 1,
            lang: String::new(),
            unlocked: vec![0; 3],
            done: vec![Vec::new(); 3],
            endless: vec![1; 3],
            endless_best: vec![0; 3],
            boosters: vec![3, 2, 2],
            sound: true,
            symbols: true,
            hints: Vec::new(),
            campaign_ver: CAMPAIGN_VERSION.to_vec(),
        }
    }
}

const KEY: &str = "bouchon_save_v2";

impl SaveData {
    pub fn load() -> SaveData {
        let mut s = backend::read(KEY).and_then(|t| SaveData::deserialize_json(&t).ok()).unwrap_or_default();
        if s.upgrade() {
            s.store();
        }
        s
    }

    /// Remet d'aplomb une sauvegarde lue : tailles des tableaux, bornes, et progression effacée pour
    /// chaque campagne dont les niveaux ont changé depuis. Renvoie `true` si une campagne a été remise
    /// à zéro.
    fn upgrade(&mut self) -> bool {
        let s = self;
        s.boosters.resize(3, 1);
        s.unlocked.resize(3, 0);
        s.done.resize(3, Vec::new());
        s.endless.resize(3, 1);
        s.endless_best.resize(3, 0);
        for e in &mut s.endless {
            *e = (*e).max(1);
        }
        s.skill = s.skill.min(2);
        s.campaign_ver.resize(3, 1);
        let mut reset = false;
        for sk in 0..3 {
            if s.campaign_ver[sk] != CAMPAIGN_VERSION[sk] {
                s.unlocked[sk] = 0;
                s.done[sk].clear();
                s.campaign_ver[sk] = CAMPAIGN_VERSION[sk];
                reset = true;
            }
        }
        reset
    }

    pub fn store(&self) {
        backend::write(KEY, &self.serialize_json());
    }

    pub fn sk(&self) -> usize {
        self.skill.min(2) as usize
    }

    pub fn is_done(&self, i: usize) -> bool {
        self.done[self.sk()].get(i).copied().unwrap_or(false)
    }

    pub fn set_done(&mut self, i: usize) {
        let sk = self.sk();
        let d = &mut self.done[sk];
        if d.len() <= i {
            d.resize(i + 1, false);
        }
        d[i] = true;
        self.unlocked[sk] = self.unlocked[sk].max(i as u32 + 1);
    }

    pub fn unlocked(&self) -> u32 {
        self.unlocked[self.sk()]
    }

    pub fn endless(&self) -> u32 {
        self.endless[self.sk()]
    }

    pub fn endless_won(&mut self, n: u32) {
        let sk = self.sk();
        self.endless[sk] = n + 1;
        self.endless_best[sk] = self.endless_best[sk].max(n);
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

/// Langue du système (navigateur ou variable d'environnement), si on peut la lire.
pub fn system_locale() -> Option<String> {
    backend::locale()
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
        fn bouchon_locale_get() -> u32;
    }

    fn take(n: u32) -> Option<String> {
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        unsafe { bouchon_storage_take(buf.as_mut_ptr(), n) };
        String::from_utf8(buf).ok()
    }

    pub fn read(key: &str) -> Option<String> {
        take(unsafe { bouchon_storage_get(key.as_ptr(), key.len() as u32) })
    }

    pub fn write(key: &str, value: &str) {
        unsafe { bouchon_storage_set(key.as_ptr(), key.len() as u32, value.as_ptr(), value.len() as u32) }
    }

    pub fn locale() -> Option<String> {
        take(unsafe { bouchon_locale_get() })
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

    pub fn locale() -> Option<String> {
        if cfg!(target_os = "android") {
            return None;
        }
        ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty() && v != "C" && v != "POSIX")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une sauvegarde de la v0.1 (sans `campaign_ver`) se lit encore ; seules les campagnes
    /// régénérées perdent leur progression, le reste est gardé.
    #[test]
    fn old_save_keeps_settings_and_resets_changed_campaigns() {
        let old = r#"{"skill":2,"lang":"fr","unlocked":[5,40,40],"done":[[true,true],[true],[true,true,true]],"endless":[1,3,4],"endless_best":[0,2,3],"boosters":[4,1,0],"sound":false,"symbols":true,"hints":["tap"]}"#;
        let mut s = SaveData::deserialize_json(old).expect("ancienne sauvegarde illisible");
        assert!(s.upgrade());
        assert_eq!((s.skill, s.lang.as_str(), s.sound), (2, "fr", false));
        assert_eq!(s.boosters, vec![4, 1, 0]);
        assert_eq!(s.endless, vec![1, 3, 4]);
        let before = [(5u32, 2usize), (40, 1), (40, 3)];
        for sk in 0..3 {
            if CAMPAIGN_VERSION[sk] != 1 {
                assert_eq!((s.unlocked[sk], s.done[sk].len()), (0, 0), "difficulté {sk}");
            } else {
                assert_eq!((s.unlocked[sk], s.done[sk].len()), before[sk], "difficulté {sk}");
            }
        }
        assert_eq!(s.campaign_ver, CAMPAIGN_VERSION.to_vec());
        // Une fois à jour, plus rien ne bouge.
        assert!(!s.upgrade());
        let again = SaveData::deserialize_json(&s.serialize_json()).unwrap();
        assert_eq!(again.campaign_ver, CAMPAIGN_VERSION.to_vec());
    }

    #[test]
    fn fresh_save_is_current() {
        let mut s = SaveData::default();
        assert!(!s.upgrade());
    }
}
