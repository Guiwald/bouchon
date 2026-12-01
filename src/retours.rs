//! Retours — le bouton « Donner mon avis », côté Rust. À copier tel quel dans `src/retours.rs` d'une création.
//! Aucune dépendance. Version 1.0.0 (module Retours, `~/Projets/retours/integration/`).
//!
//! ```ignore
//! let avis = retours::Avis { app: "notoca", nom: "Notoca", version: env!("CARGO_PKG_VERSION"),
//!                            plateforme: retours::plateforme(), contexte: &format!("niveau {n}"),
//!                            langue: "", couleur: "2B4C7E" };
//! #[cfg(target_arch = "wasm32")]  retours::ouvrir_calque(&avis);           // web : calque par-dessus le jeu
//! #[cfg(target_os = "android")]   crate::android::retours_ouvrir(&retours::lien(&avis));   // onglet Chrome
//! #[cfg(not(any(target_arch = "wasm32", target_os = "android")))] retours::ouvrir_navigateur(&retours::lien(&avis));
//! // à chaque image, sur le web : if retours::ouvert() { /* jeu en pause */ }
//! ```

/// L'adresse de la page commune.
pub const ADRESSE: &str = "https://retours.guiwald.me/";

/// Ce que la page reçoit. Tout est facultatif sauf `app` (minuscules, chiffres et tirets : « notoca », « bouchon »).
#[derive(Clone, Copy, Debug, Default)]
pub struct Avis<'a> {
    /// identifiant de la création, le même partout (registre du vault, agents)
    pub app: &'a str,
    /// nom affiché (« Notoca », « Bouchon ! »)
    pub nom: &'a str,
    /// version jouée : `env!("CARGO_PKG_VERSION")`
    pub version: &'a str,
    /// commit du code, figé à la compilation (voir `build.rs` dans `integration/README.md`) : `env!("RETOURS_COMMIT")`.
    /// Sert aux agents à lire le code exact du joueur (tous les projets n'ont pas de tags). Vide : inconnu.
    pub commit: &'a str,
    /// `android`, `web`, `macos`, `windows`, `linux` : [`plateforme`]
    pub plateforme: &'a str,
    /// où en est le joueur : écran, niveau, mode… (une ligne courte d'abord ; 2 000 signes au plus)
    pub contexte: &'a str,
    /// `fr`, `es`, `en` ; vide : la langue du téléphone
    pub langue: &'a str,
    /// teinte de la création, six chiffres hexadécimaux sans `#` ; vide : la teinte par défaut
    pub couleur: &'a str,
}

/// La plateforme, au sens de la page.
pub fn plateforme() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "web"
    } else if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "ios") {
        "ios"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

/// L'adresse de la page pour cet avis (Android, ordinateur).
pub fn lien(a: &Avis) -> String {
    let mut s = String::from(ADRESSE);
    let mut premier = true;
    for (k, v) in [("app", a.app), ("nom", a.nom), ("v", a.version), ("commit", a.commit), ("p", a.plateforme),
                   ("ctx", a.contexte), ("lang", a.langue), ("c", a.couleur)] {
        if v.is_empty() {
            continue;
        }
        s.push(if premier { '?' } else { '&' });
        premier = false;
        s.push_str(k);
        s.push('=');
        encoder(&mut s, &tronquer(v, if k == "ctx" { 2000 } else { 80 }));
    }
    s
}

/// Le même avis en JSON, pour le greffon miniquad de `calque.js` (web).
pub fn json(a: &Avis) -> String {
    let mut s = String::from("{");
    let mut premier = true;
    for (k, v) in [("app", a.app), ("nom", a.nom), ("version", a.version), ("commit", a.commit),
                   ("plateforme", a.plateforme), ("contexte", a.contexte), ("langue", a.langue), ("couleur", a.couleur)] {
        if v.is_empty() {
            continue;
        }
        if !premier {
            s.push(',');
        }
        premier = false;
        s.push('"');
        s.push_str(k);
        s.push_str("\":\"");
        for c in v.chars() {
            match c {
                '"' => s.push_str("\\\""),
                '\\' => s.push_str("\\\\"),
                '\n' => s.push_str("\\n"),
                '\r' => s.push_str("\\r"),
                '\t' => s.push_str("\\t"),
                c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
                c => s.push(c),
            }
        }
        s.push('"');
    }
    s.push('}');
    s
}

fn tronquer(v: &str, n: usize) -> String {
    v.chars().take(n).collect()
}

fn encoder(s: &mut String, v: &str) {
    for b in v.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => s.push(b as char),
            _ => s.push_str(&format!("%{b:02X}")),
        }
    }
}

// ------------------------------------------------------------------ web (macroquad / miniquad + calque.js)

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn retours_ouvrir(ptr: *const u8, len: usize);
    fn retours_ouvert() -> u32;
}

/// Ouvre la page par-dessus le jeu (le greffon de `calque.js` prend aussi l'image du jeu).
#[cfg(target_arch = "wasm32")]
pub fn ouvrir_calque(a: &Avis) {
    let j = json(a);
    unsafe { retours_ouvrir(j.as_ptr(), j.len()) }
}

/// Vrai tant que le calque est ouvert : le jeu se met en pause et ignore les touches.
#[cfg(target_arch = "wasm32")]
pub fn ouvert() -> bool {
    unsafe { retours_ouvert() == 1 }
}

/// Hors du web, aucun calque : le jeu repère la pause par la perte du premier plan (onglet Chrome, navigateur).
#[cfg(not(target_arch = "wasm32"))]
pub fn ouvert() -> bool {
    false
}

// ------------------------------------------------------------------ ordinateur

/// Ouvre la page dans le navigateur du système (Mac, Windows, Linux).
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub fn ouvrir_navigateur(url: &str) -> bool {
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    r.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lien_et_json() {
        let a = Avis { app: "notoca", nom: "Notoca", version: "1.3.0", commit: "9f3c2ab1d0e4", plateforme: "android",
                       contexte: "niveau 12\nmode « zen »", langue: "", couleur: "2B4C7E" };
        assert_eq!(lien(&a), "https://retours.guiwald.me/?app=notoca&nom=Notoca&v=1.3.0&commit=9f3c2ab1d0e4&p=android&ctx=niveau%2012%0Amode%20%C2%AB%20zen%20%C2%BB&c=2B4C7E");
        assert_eq!(json(&a), "{\"app\":\"notoca\",\"nom\":\"Notoca\",\"version\":\"1.3.0\",\"commit\":\"9f3c2ab1d0e4\",\"plateforme\":\"android\",\"contexte\":\"niveau 12\\nmode « zen »\",\"couleur\":\"2B4C7E\"}");
        let b = Avis { app: "bouchon", nom: "Bouchon !", contexte: "dit \"bonjour\"\\", ..Default::default() };
        assert_eq!(json(&b), "{\"app\":\"bouchon\",\"nom\":\"Bouchon !\",\"contexte\":\"dit \\\"bonjour\\\"\\\\\"}");
        assert_eq!(lien(&b), "https://retours.guiwald.me/?app=bouchon&nom=Bouchon%20%21&ctx=dit%20%22bonjour%22%5C");
        let long = "é".repeat(3000);
        assert_eq!(lien(&Avis { app: "x", contexte: &long, ..Default::default() }).matches("%C3%A9").count(), 2000);
    }
}
