//! Retours 1.1.0 — le bouton « Donner mon avis » d'une création (module Retours, `~/Projets/retours/integration/`).
//!
//! **Ce dossier se copie tel quel dans `src/retours/` du projet hôte, et ne s'y modifie jamais.** Pour le mettre à
//! jour, on recopie le dossier entier. Il ne demande ni dépendance, ni `build.rs`, ni changement de la CI.
//!
//! Brancher (voir `integration/README.md`, « Brancher et débrancher ») :
//!
//! ```ignore
//! mod retours; // module-retours : le bouton « Donner mon avis »
//!
//! // module-retours : au clic sur le bouton (menu ou pause, jamais sur l'aire de jeu)
//! retours::ouvrir(&retours::Avis { app: "notoca", nom: "Notoca", version: env!("CARGO_PKG_VERSION"),
//!                                  contexte: &ctx, langue: "fr", couleur: "2B4C7E", ..Default::default() });
//!
//! // module-retours : à chaque image, le jeu ignore les gestes tant que la page est ouverte (web)
//! if retours::ouvert() { … }
//! ```
//!
//! Sur le web, la page du jeu charge aussi `retours_calque.js` (une ligne). Chaque ligne de branchement chez l'hôte
//! porte le marqueur `module-retours`. Débrancher : supprimer ce dossier, puis chaque ligne que liste
//! `git grep -n module-retours`.
//!
//! Selon la plateforme, une partie seulement du module sert : le reste est du code mort, toléré ici même pour que
//! l'hôte n'ait rien à ajouter.
#![allow(dead_code)]

#[cfg(target_os = "android")]
mod android;

/// La version du module (la même que celle de `retours_calque.js`).
pub const VERSION: &str = "1.1.0";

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
    /// commit du code ; vide : celui que le module a figé à la compilation ([`commit`]). Rien à remplir d'habitude.
    pub commit: &'a str,
    /// `android`, `web`, `macos`, `windows`, `linux`, `ios` ; vide : [`plateforme`]
    pub plateforme: &'a str,
    /// où en est le joueur : écran, niveau, mode… (une ligne courte d'abord ; 2 000 signes au plus)
    pub contexte: &'a str,
    /// `fr`, `es`, `en` ; vide : la langue du téléphone
    pub langue: &'a str,
    /// teinte de la création, six chiffres hexadécimaux sans `#` ; vide : la teinte par défaut. Sous Android, c'est
    /// aussi la couleur de la barre du panneau.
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

/// Le commit du code, figé à la compilation, sans rien demander à l'hôte :
/// 1. `RETOURS_COMMIT`, s'il est posé pendant la compilation (par la CI, ou par le `build.rs` facultatif décrit dans
///    `integration/README.md`, pour les versions construites à la main) ;
/// 2. sinon `GITHUB_SHA`, que GitHub Actions pose toujours : les versions publiées par la CI devraient le porter sans
///    rien changer à la CI (vérifié en local ; à vérifier sur la première version construite par une vraie CI) ;
/// 3. sinon rien (la page l'accepte vide).
pub fn commit() -> &'static str {
    if let Some(c) = option_env!("RETOURS_COMMIT") {
        let c = c.trim();
        if !c.is_empty() {
            return c;
        }
    }
    match option_env!("GITHUB_SHA") {
        Some(c) if c.len() >= 12 && c.is_char_boundary(12) => &c[..12],
        Some(c) => c.trim(),
        None => "",
    }
}

/// Le libellé du bouton, pour un hôte qui n'a pas le sien : « Donner mon avis », « Dar mi opinión », « Send feedback ».
pub fn libelle(langue: &str) -> &'static str {
    match langue {
        "fr" => "Donner mon avis",
        "es" => "Dar mi opinión",
        _ => "Send feedback",
    }
}

/// Les champs de l'avis, dans l'ordre, avec les valeurs par défaut du module :
/// (paramètre de l'adresse, clé du JSON, valeur).
fn champs<'a>(a: &Avis<'a>) -> [(&'static str, &'static str, &'a str); 8] {
    let commit: &'a str = if a.commit.is_empty() { commit() } else { a.commit };
    let plateforme: &'a str = if a.plateforme.is_empty() { plateforme() } else { a.plateforme };
    [
        ("app", "app", a.app),
        ("nom", "nom", a.nom),
        ("v", "version", a.version),
        ("commit", "commit", commit),
        ("p", "plateforme", plateforme),
        ("ctx", "contexte", a.contexte),
        ("lang", "langue", a.langue),
        ("c", "couleur", a.couleur),
    ]
}

/// L'adresse de la page pour cet avis (Android, ordinateur).
pub fn lien(a: &Avis) -> String {
    let mut s = String::from(ADRESSE);
    let mut premier = true;
    for (k, _, v) in champs(a) {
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

/// Le même avis en JSON, pour le greffon miniquad de `retours_calque.js` (web).
pub fn json(a: &Avis) -> String {
    let mut s = String::from("{");
    let mut premier = true;
    for (_, k, v) in champs(a) {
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

/// La couleur de la barre du panneau Android (ARGB), tirée de la teinte de la création.
pub fn couleur_barre(couleur: &str) -> u32 {
    match u32::from_str_radix(couleur, 16) {
        Ok(rgb) if couleur.len() == 6 => 0xFF00_0000 | rgb,
        _ => 0xFFF4_EEDC,
    }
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

// ------------------------------------------------------------------ ouvrir la page, selon la plateforme

/// Ouvre la page d'avis au premier plan : sur le web, un calque par-dessus le jeu (avec l'image du jeu) ; sous
/// Android, un onglet Chrome partiel qui monte du bas ; sur ordinateur, le navigateur. Rend vrai si quelque chose
/// s'est ouvert. Ne panique jamais : un bouton d'avis ne doit pas arrêter le jeu.
#[cfg(target_arch = "wasm32")]
pub fn ouvrir(a: &Avis) -> bool {
    ouvrir_calque(a);
    true
}

#[cfg(target_os = "android")]
pub fn ouvrir(a: &Avis) -> bool {
    android::ouvrir(&lien(a), couleur_barre(a.couleur))
}

#[cfg(target_os = "ios")]
pub fn ouvrir(_a: &Avis) -> bool {
    false
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub fn ouvrir(a: &Avis) -> bool {
    ouvrir_navigateur(&lien(a))
}

// ------------------------------------------------------------------ web (macroquad / miniquad + retours_calque.js)

// Fournies par le greffon miniquad de `retours_calque.js`. Si le script manque, miniquad 0.4 les remplace par des
// fonctions vides : le jeu tourne, le bouton ne fait rien. Le module d'import est nommé : l'hôte n'a besoin
// d'aucune option d'édition de liens pour elles (`--allow-undefined`).
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn retours_ouvrir(ptr: *const u8, len: usize);
    fn retours_ouvert() -> u32;
}

/// Ouvre la page par-dessus le jeu (le greffon de `retours_calque.js` prend aussi l'image du jeu).
#[cfg(target_arch = "wasm32")]
pub fn ouvrir_calque(a: &Avis) {
    let j = json(a);
    unsafe { retours_ouvrir(j.as_ptr(), j.len()) }
}

/// Vrai tant que le calque est ouvert, et encore une image après sa fermeture (la touche ou le clic qui le ferme ne
/// revient pas dans le jeu) : le jeu ignore alors les gestes et ne compte plus le temps.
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
