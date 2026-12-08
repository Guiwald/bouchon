//! « Let's Start », le thème des menus sous licence (`assets/sous_licence/LISEZMOI.md`), se décode avec le décodeur
//! du jeu (lewton, que quad-snd appelle par audrey), et forme une boucle exacte.
//!
//! Sur Android et le bureau, un fichier que ce décodeur refuse fait planter le jeu au démarrage (quad-snd ne
//! renvoie pas d'erreur) : ce test l'attrape avant. Sans le fichier, il ne vérifie rien, sauf si
//! `BOUCHON_MUSIQUE_EXIGEE=1` (la CI) : il échoue alors, comme `build.rs`.

use lewton::inside_ogg::OggStreamReader;

const FICHIER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/sous_licence/lets_start.ogg");
/// Trames attendues (80,447 s à 44 100 Hz), lues par ffprobe le 09/12/2026 : la boucle d'origine, à l'échantillon près.
const TRAMES: usize = 3_547_710;

#[test]
fn lets_start_se_decode_en_boucle_exacte() {
    let Ok(octets) = std::fs::read(FICHIER) else {
        assert!(std::env::var("BOUCHON_MUSIQUE_EXIGEE").as_deref() != Ok("1"), "{FICHIER} manque");
        eprintln!("{FICHIER} absent : rien à vérifier");
        return;
    };
    let mut ogg = OggStreamReader::new(std::io::Cursor::new(octets)).expect("en-têtes Vorbis");
    assert_eq!((ogg.ident_hdr.audio_channels, ogg.ident_hdr.audio_sample_rate), (2, 44100));
    let mut g = Vec::new();
    let mut d = Vec::new();
    while let Some(paquet) = ogg.read_dec_packet().expect("paquet Vorbis") {
        g.extend(paquet[0].iter().map(|&x| x as f32 / 32768.0));
        d.extend(paquet[1].iter().map(|&x| x as f32 / 32768.0));
    }
    assert_eq!(g.len(), TRAMES, "longueur de la boucle");
    // Le raccord (de la dernière trame à la première) ne saute pas plus que le plus grand écart du morceau.
    let saut = |v: &[f32]| v.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    for v in [&g, &d] {
        let raccord = (v[0] - v[v.len() - 1]).abs();
        assert!(raccord <= saut(v), "raccord {raccord} > plus grand écart {}", saut(v));
    }
}
