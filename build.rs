//! Le thème des menus sous licence : « Let's Start » (Daniel Nunez, GameDev Market).
//!
//! Le fichier `assets/sous_licence/lets_start.ogg` n'est **jamais** dans ce dépôt, qui est public : git l'ignore.
//! La CI le prend dans le dépôt privé `Guiwald/assets-jeux` ; en local, on l'y copie à la main
//! (`assets/sous_licence/LISEZMOI.md`).
//!
//! - Fichier présent : il est vérifié (Ogg Vorbis, sans piste vidéo), puis le cfg `bouchon_lets_start` le fait
//!   embarquer dans le binaire par `src/sfx.rs` (`include_bytes!`).
//! - Fichier absent : un avertissement Cargo, et le jeu garde le thème des menus synthétisé.
//! - Fichier absent alors que `BOUCHON_MUSIQUE_EXIGEE=1` (la CI) : la construction échoue. Ainsi, une version
//!   publiée a toujours sa musique.

use std::path::Path;

const DOSSIER: &str = "assets/sous_licence";
const FICHIER: &str = "assets/sous_licence/lets_start.ogg";

fn main() {
    // Le dossier est dans le dépôt (son LISEZMOI) : Cargo surveille ce qu'il contient, sans relancer ce script à
    // chaque construction.
    println!("cargo::rerun-if-changed={DOSSIER}");
    retours_commit(); // module-retours : le commit des avis (facultatif)
    println!("cargo::rerun-if-env-changed=BOUCHON_MUSIQUE_EXIGEE");
    println!("cargo::rustc-check-cfg=cfg(bouchon_lets_start)");
    let exigee = std::env::var("BOUCHON_MUSIQUE_EXIGEE").is_ok_and(|v| v == "1");
    match std::fs::read(Path::new(FICHIER)) {
        Ok(octets) => {
            if let Err(e) = verifier(&octets) {
                panic!("{FICHIER} : {e}. Voir {DOSSIER}/LISEZMOI.md.");
            }
            println!("cargo::rustc-cfg=bouchon_lets_start");
        }
        Err(_) if exigee => panic!(
            "{FICHIER} manque, et BOUCHON_MUSIQUE_EXIGEE=1 : une version publiée doit avoir le thème des menus. \
             Voir {DOSSIER}/LISEZMOI.md."
        ),
        Err(_) => println!(
            "cargo::warning={FICHIER} absent : le thème des menus sera la boucle synthétisée (voir {DOSSIER}/LISEZMOI.md)."
        ),
    }
}

/// Le décodeur du jeu (audrey, lewton) n'accepte qu'un flux Vorbis seul, et fait planter le jeu sinon : le
/// fichier d'origine porte aussi une image Theora, que `outils/musique_essai/preparer.sh` retire.
fn verifier(o: &[u8]) -> Result<(), &'static str> {
    let contient = |motif: &[u8]| o.windows(motif.len()).any(|w| w == motif);
    if !o.starts_with(b"OggS") {
        return Err("ce n'est pas un fichier Ogg");
    }
    if !contient(b"\x01vorbis") {
        return Err("pas de flux Vorbis");
    }
    if contient(b"\x80theora") {
        return Err("il contient une piste vidéo Theora, que le jeu ne sait pas décoder");
    }
    Ok(())
}
include!("src/retours/build.rs"); // module-retours : le commit des avis (facultatif)
