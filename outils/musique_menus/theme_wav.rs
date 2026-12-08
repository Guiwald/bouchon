//! Écrit le thème des menus synthétisé (`src/music.rs`) dans un WAV mono 16 bits, tel que le jeu le charge.
//! `outils/musique_menus/preparer.sh` le compile avec rustc seul (pas de Cargo) pour mesurer son volume perçu :
//! « Let's Start », qui le remplace, est égalisé sur lui.
//!
//! Usage : theme_wav <sortie.wav>
#![allow(dead_code)]

#[path = "../../src/music.rs"]
mod music;

fn main() {
    let sortie = std::env::args().nth(1).expect("usage : theme_wav <sortie.wav>");
    let s = music::render_loop(music::LOOP_MENU);
    std::fs::write(&sortie, music::wav(&s, music::RATE)).expect("écriture du WAV");
    println!("{sortie} : {} échantillons, {:.2} s", s.len(), s.len() as f32 / music::RATE as f32);
}
