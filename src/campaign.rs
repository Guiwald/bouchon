//! Niveaux de la campagne, embarqués dans le binaire : un fichier par niveau de difficulté
//! (`assets/levels_easy.json`, `levels_normal.json`, `levels_hard.json`), tableaux JSON de
//! [`LevelDef`] produits par `cargo run --release --example genlevels`.
//!
//! Les quatre campagnes ont le même nombre de niveaux et le même ordre d'apparition des mécaniques ;
//! les niveaux 41 et 46, qui présentent les groupes et les barrières ([`chapter2_intro_levels`]), et le
//! niveau 61, qui présente le banc ([`bench_intro_level`]), sont identiques.
//!
//! Le tutoriel ([`tutorial_levels`]) se joue à part, au premier lancement (v0.4.1). Avant, il formait les
//! niveaux 1 à 3 de chaque campagne ; ceux-ci sont désormais générés pour chaque difficulté ([`OPENERS`]).
//!
//! Le chapitre 1 compte les niveaux 1 à 40 ([`CHAPTER1_LEN`]), le chapitre 2 les niveaux 41 à 60, le
//! chapitre 3 (v0.5, le banc) les niveaux 61 à 80. Les niveaux 4 à 40 n'ont pas changé depuis la v0.2.3,
//! les niveaux 1 à 60 depuis la v0.4.1 : la progression des joueurs reste valable. Celle des niveaux 1 à
//! 3 aussi : ils ont changé en v0.4.1, mais un joueur qui les avait gagnés garde sa victoire et ses
//! étoiles (`CAMPAIGN_VERSION` ne bouge pas).

use nanoserde::DeJson;

use crate::logic::{BarrierDef, Dir, Kind, LevelDef, VehicleDef};
use crate::skill::Skill;

/// Nombre de niveaux de chaque campagne.
pub const CAMPAIGN_LEN: usize = 80;
/// Nombre de niveaux du chapitre 1 (le chapitre 2 suit).
pub const CHAPTER1_LEN: usize = 40;
/// Dernier niveau du chapitre 2 (le chapitre 3 suit, jusqu'à [`CAMPAIGN_LEN`]).
pub const CHAPTER2_END: usize = 60;
/// Début de chaque chapitre (index du premier niveau), et la fin de la campagne.
pub const CHAPTER_STARTS: [usize; 4] = [0, CHAPTER1_LEN, CHAPTER2_END, CAMPAIGN_LEN];
/// Niveau (numéroté à partir de 1) qui présente le banc.
pub const BENCH_INTRO: usize = 61;
/// Niveaux qui ouvrent chaque campagne (v0.4.1). Ils remplacent les trois tutoriels, qui se jouent
/// désormais à part ([`tutorial_levels`]).
pub const OPENERS: usize = 3;
/// Niveau (numéroté à partir de 1) qui présente les groupes de voyageurs.
pub const GROUPS_INTRO: usize = 41;
/// Niveau (numéroté à partir de 1) qui présente les barrières de couleur.
pub const BARRIERS_INTRO: usize = 46;

/// Version du contenu de chaque campagne (Facile, Normal, Difficile, Expert). À monter quand on régénère une
/// campagne avec d'autres niveaux : la sauvegarde efface alors la progression de cette campagne-là,
/// dont les étoiles se rapportaient aux anciens niveaux.
pub const CAMPAIGN_VERSION: [u32; Skill::COUNT] = [1, 2, 2, 1];

const EASY: &str = include_str!("../assets/levels_easy.json");
const NORMAL: &str = include_str!("../assets/levels_normal.json");
const HARD: &str = include_str!("../assets/levels_hard.json");
const EXPERT: &str = include_str!("../assets/levels_expert.json");

/// Les niveaux de la campagne d'un niveau de difficulté, dans l'ordre.
pub fn campaign(skill: Skill) -> Vec<LevelDef> {
    let src = match skill {
        Skill::Easy => EASY,
        Skill::Normal => NORMAL,
        Skill::Hard => HARD,
        Skill::Expert => EXPERT,
    };
    Vec::<LevelDef>::deserialize_json(src).expect("assets/levels_*.json illisible")
}

fn car(x: i32, y: i32, dir: Dir, color: u8) -> VehicleDef {
    VehicleDef { x, y, dir: dir.to_u8(), kind: Kind::Car.to_u8(), color }
}

/// Les trois écrans du tutoriel, joué à part au premier lancement et rejoué depuis le menu.
/// 1. Deux voitures libres : toucher une voiture, elle sort et embarque sa couleur.
/// 2. Une voiture bloquée doit attendre que la voiture devant elle soit partie.
/// 3. La couleur de tête est enterrée : il faut garer un bloqueur en attendant son tour.
pub fn tutorial_levels() -> Vec<LevelDef> {
    let level = |w, h, vehicles, queue| LevelDef { w, h, vehicles, slots: 4, locked: 0, queue, ..Default::default() };
    let run = |c: u8, n: usize| std::iter::repeat(c).take(n);
    vec![
        level(3, 3, vec![car(0, 1, Dir::Left, 0), car(2, 1, Dir::Right, 1)], run(0, 4).chain(run(1, 4)).collect()),
        level(
            3,
            3,
            vec![car(1, 1, Dir::Up, 0), car(1, 0, Dir::Left, 1), car(2, 2, Dir::Right, 0)],
            run(1, 4).chain(run(0, 8)).collect(),
        ),
        level(
            4,
            4,
            vec![
                car(1, 1, Dir::Up, 0),
                car(1, 0, Dir::Right, 1),
                car(3, 3, Dir::Down, 2),
                car(0, 3, Dir::Left, 1),
                car(3, 1, Dir::Up, 2),
            ],
            run(0, 4).chain(run(1, 8)).chain(run(2, 8)).collect(),
        ),
    ]
}

fn vehicle(x: i32, y: i32, dir: Dir, kind: Kind, color: u8) -> VehicleDef {
    VehicleDef { x, y, dir: dir.to_u8(), kind: kind.to_u8(), color }
}

/// Les deux niveaux qui présentent les mécaniques du chapitre 2, communs aux quatre campagnes (5 places
/// ouvertes et 2 cadenassées, comme une respiration) :
/// - niveau 41 ([`GROUPS_INTRO`]) : une voiture et une camionnette vertes, toutes deux libres, et une
///   file de verts en groupes 3, 3, puis 2, 2. Camionnette d'abord : les
///   deux 3 la remplissent, puis les deux 2 la voiture. Voiture d'abord : le premier 3 lui laisse un
///   siège que personne ne remplira ;
/// - niveau 46 ([`BARRIERS_INTRO`]) : une barrière rouge, k = 1, coupe la voie de la seule voiture
///   bleue ; une voiture rouge est libre ; la file : 4 rouges, puis 4 bleus. Toucher la bleue d'abord
///   la fait cogner.
pub fn chapter2_intro_levels() -> [LevelDef; 2] {
    let run = |c: u8, n: usize| std::iter::repeat(c).take(n);
    let (red, blue, green) = (0, 1, 3);
    let groups = LevelDef {
        w: 4,
        h: 5,
        vehicles: vec![vehicle(1, 1, Dir::Up, Kind::Van, green), vehicle(2, 3, Dir::Down, Kind::Car, green)],
        slots: 5,
        locked: 2,
        queue: run(green, 10).collect(),
        groups: vec![3, 3, 2, 2],
        ..Default::default()
    };
    let barriers = LevelDef {
        w: 4,
        h: 5,
        vehicles: vec![vehicle(1, 2, Dir::Up, Kind::Car, blue), vehicle(3, 3, Dir::Right, Kind::Car, red)],
        slots: 5,
        locked: 2,
        queue: run(red, 4).chain(run(blue, 4)).collect(),
        barriers: vec![BarrierDef { x: 1, y: 0, color: red, k: 1 }],
        ..Default::default()
    };
    [groups, barriers]
}

/// Le niveau 61 ([`BENCH_INTRO`]), qui présente le banc, commun aux quatre campagnes : une grille 4×5,
/// trois voitures libres (rouge, bleue, verte), 2 places ouvertes et aucune cadenassée. La file : rouge,
/// bleu, vert, puis 3 bleus, 3 verts, 3 rouges. Sans banc, il faudrait trois places ; avec, deux
/// suffisent. Le jeu le plus naturel le montre : on gare la rouge, puis la bleue ; le vert arrive, les
/// places sont pleines, on l'assoit.
pub fn bench_intro_level() -> LevelDef {
    let run = |c: u8, n: usize| std::iter::repeat(c).take(n);
    let (red, blue, green) = (0, 1, 3);
    LevelDef {
        w: 4,
        h: 5,
        vehicles: vec![car(0, 1, Dir::Left, red), car(3, 3, Dir::Right, blue), car(2, 4, Dir::Down, green)],
        slots: 2,
        locked: 0,
        queue: [red, blue, green].into_iter().chain(run(blue, 3)).chain(run(green, 3)).chain(run(red, 3)).collect(),
        bench: true,
        ..Default::default()
    }
}

/// Niveau fait main de numéro `n` (à partir de 1), s'il y en a un : les niveaux 41, 46 et 61.
pub fn handmade_level(n: usize) -> Option<LevelDef> {
    match n {
        GROUPS_INTRO => Some(chapter2_intro_levels()[0].clone()),
        BARRIERS_INTRO => Some(chapter2_intro_levels()[1].clone()),
        BENCH_INTRO => Some(bench_intro_level()),
        _ => None,
    }
}

/// Chapitre (0, 1 ou 2) du niveau d'index `i`.
pub fn chapter_of(i: usize) -> usize {
    (1..CHAPTER_STARTS.len()).find(|&c| i < CHAPTER_STARTS[c]).map_or(CHAPTER_STARTS.len() - 2, |c| c - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::{self, Move, Solve};

    use crate::gen::{bench_counts, chapter2_mechanics, chapter3_mechanics, grouped_mask};
    use crate::logic::{Blocker, Defeat, GameState, SitRefusal, TapResult};

    /// Le tutoriel et les niveaux faits main (41, 46, 61) : valides, prouvés par le solveur et rejoués
    /// gagnants dans le moteur.
    #[test]
    fn tutorials_are_valid_and_solvable() {
        for l in tutorial_levels().iter().chain(chapter2_intro_levels().iter()).chain(std::iter::once(&bench_intro_level())) {
            l.validate().unwrap();
            match solver::solve(l, 10_000) {
                Solve::Solved(p) => assert!(solver::replay(l, &p), "{}", l.to_json()),
                r => panic!("{r:?} : {}", l.to_json()),
            }
        }
    }

    /// Niveau 41 : camionnette d'abord, on gagne ; voiture d'abord, siège perdu.
    #[test]
    fn groups_intro_teaches_the_van_first() {
        let l = &chapter2_intro_levels()[0];
        assert!(solver::replay(l, &[Move::Tap(0), Move::Tap(1)]));
        let mut s = GameState::new(l);
        assert!(matches!(s.tap(1), TapResult::Exit { .. }));
        s.board_all();
        assert_eq!(s.defeat(), Some(Defeat::LostSeat(1)));
        assert_eq!(s.vehicles[1].remaining(), 1);
        assert_eq!(crate::gen::fill_traps(l, 10_000), 1);
    }

    /// Niveau 46 : la bleue cogne la barrière ; un rouge parti, elle passe.
    #[test]
    fn barriers_intro_teaches_the_bump() {
        let l = &chapter2_intro_levels()[1];
        let mut s = GameState::new(l);
        assert_eq!(s.tap(0), TapResult::Blocked { id: 0, blocker: Blocker::Barrier(0), free: 1 });
        assert!(solver::replay(l, &[Move::Tap(1), Move::Tap(0)]));
        assert_eq!(crate::gen::barred_decoys(l), 1);
    }

    /// Niveau 61 : sans banc, trois places ; avec, deux suffisent. Le jeu naturel (la rouge, puis la
    /// bleue) remplit les places devant le vert : on l'assoit et on gagne ; sans banc, on perd.
    #[test]
    fn bench_intro_teaches_the_bench() {
        let l = bench_intro_level();
        match solver::solve(&l, 10_000) {
            Solve::Solved(p) => assert!(p.contains(&Move::Sit)),
            r => panic!("{r:?}"),
        }
        let without = LevelDef { bench: false, ..l.clone() };
        assert_eq!(solver::solve(&without, 10_000), Solve::Unsolvable);
        assert!(matches!(solver::solve(&LevelDef { slots: 3, ..without.clone() }, 10_000), Solve::Solved(_)));
        assert!(bench_counts(&l, 10_000));
        let natural = [Move::Tap(0), Move::Tap(1), Move::Sit, Move::Tap(2)];
        assert!(solver::replay(&l, &natural));
        assert!(!solver::replay(&without, &natural));
        let mut s = GameState::new(&without);
        s.tap(0);
        s.board_all();
        s.tap(1);
        s.board_all();
        assert_eq!(s.defeat(), Some(Defeat::SlotsFull));
        assert_eq!(s.sit(), Err(SitRefusal::NoBench));
        assert_eq!(chapter_of(BENCH_INTRO - 1), 2);
        assert_eq!((chapter_of(0), chapter_of(39), chapter_of(40), chapter_of(59), chapter_of(79)), (0, 0, 1, 1, 2));
    }

    /// Empreinte d'une suite de niveaux, sans les champs des mécaniques (vides au chapitre 1, et le
    /// banc de la v0.5 n'existait pas).
    fn fingerprint(levels: &[LevelDef]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for l in levels {
            let j = LevelDef { groups: vec![], barriers: vec![], bench: false, ..l.clone() }.to_json();
            let j = j.trim_end_matches(r#","groups":[],"barriers":[],"bench":false}"#);
            for b in j.bytes() {
                h = (h ^ b as u64).wrapping_mul(0x0100_0000_01B3);
            }
        }
        h
    }

    /// Les niveaux 1 à 60 sont ceux de la v0.4.2, au bit près (groupes, barrières et par compris) : le
    /// chapitre 3 s'ajoute à la suite. L'empreinte est prise sur le JSON sans le champ `bench` de la v0.5.
    #[test]
    fn chapters_1_and_2_are_unchanged() {
        for skill in Skill::ALL {
            let mut h = 0xCBF2_9CE4_8422_2325u64;
            for l in &campaign(skill)[..CHAPTER2_END] {
                assert!(!l.bench);
                for b in l.to_json().replace(r#","bench":false}"#, "}").bytes() {
                    h = (h ^ b as u64).wrapping_mul(0x0100_0000_01B3);
                }
            }
            assert_eq!(h, LEVELS_1_60_V042[skill.index()], "{skill:?}");
        }
    }

    /// Les niveaux 4 à 40 sont ceux de la v0.2.3, au bit près : `CAMPAIGN_VERSION` n'a pas bougé et la
    /// progression des joueurs reste valable.
    #[test]
    fn chapter1_is_unchanged() {
        const V023: [u64; Skill::COUNT] = LEVELS_4_40_FINGERPRINTS;
        for skill in Skill::ALL {
            let levels = campaign(skill);
            assert_eq!(fingerprint(&levels[OPENERS..CHAPTER1_LEN]), V023[skill.index()], "{skill:?}");
            assert!(levels[..CHAPTER1_LEN].iter().all(|l| l.groups.is_empty() && l.barriers.is_empty()), "{skill:?}");
        }
        assert_eq!(CAMPAIGN_VERSION, [1, 2, 2, 1]);
    }

    /// Chaque niveau des quatre campagnes est valide, prouvé résoluble avec ses seules places
    /// ouvertes (solution rejouée dans le moteur), et la campagne suit la structure prévue.
    #[test]
    fn campaigns_are_valid_solvable_and_well_formed() {
        let tutos = tutorial_levels();
        let intros = chapter2_intro_levels();
        let mut greedy_mean = Vec::new();
        for skill in Skill::ALL {
            let levels = campaign(skill);
            assert_eq!(levels.len(), CAMPAIGN_LEN, "{skill:?}");
            // Les niveaux faits main, au par près (calculé par l'outil de campagne).
            let unpar = |l: &LevelDef| LevelDef { par: 0, ..l.clone() };
            // Les niveaux 1 à 3 ne sont plus le tutoriel ; ils montent en taille jusqu'au niveau 4.
            assert!(levels[..OPENERS].iter().all(|l| !tutos.contains(&unpar(l))), "{skill:?}");
            let sizes: Vec<usize> = levels[..=OPENERS].iter().map(|l| l.queue.len()).collect();
            assert!(sizes.windows(2).all(|w| w[0] <= w[1]), "{skill:?} : {sizes:?}");
            assert_eq!(unpar(&levels[GROUPS_INTRO - 1]), intros[0], "{skill:?}");
            assert_eq!(unpar(&levels[BARRIERS_INTRO - 1]), intros[1], "{skill:?}");
            assert_eq!(unpar(&levels[BENCH_INTRO - 1]), bench_intro_level(), "{skill:?}");
            assert!(levels.iter().all(|l| l.par >= 1 && l.par <= l.slots), "{skill:?} : par manquant");
            let mut greedy = 0.0;
            for (i, l) in levels.iter().enumerate() {
                let n = i as u32 + 1;
                l.validate().unwrap_or_else(|e| panic!("{skill:?} {n} : {e:?}"));
                match solver::solve(l, 300_000) {
                    Solve::Solved(p) => assert!(solver::replay(l, &p), "{skill:?} {n}"),
                    r => panic!("{skill:?} {n} : {r:?}"),
                }
                assert!(l.w <= 7 && l.h <= 9 && l.color_count() <= 7, "{skill:?} {n}");
                assert!(l.garages.iter().all(|g| g.cars.len() <= 4), "{skill:?} {n}");
                let later = if skill == Skill::Expert && n as usize != GROUPS_INTRO && n as usize != BARRIERS_INTRO { (4, 3) } else { (5, 2) };
                let slots = match n as usize {
                    BENCH_INTRO => (2, 0),
                    _ if n < 8 => (4, 0),
                    _ => later,
                };
                assert_eq!((l.slots, l.locked), slots, "{skill:?} {n}");
                assert!(n >= 6 || l.vehicles.iter().all(|v| v.kind == 0), "{skill:?} {n}");
                assert!(n >= 11 || l.garages.is_empty(), "{skill:?} {n}");
                assert_eq!(l.tier > 0, n % 5 == 0, "{skill:?} {n}");
                if n > 3 && n as usize <= CHAPTER1_LEN {
                    let (m, st) = solver::Model::from_level(l).unwrap();
                    greedy += m.playouts(&st, 40, &mut crate::rng::Rng::new(n as u64)).1 as f32 / 40.0;
                }
                // Chapitres 2 et 3 : les mécaniques prévues, au plus 2 par niveau (garages compris) ; au
                // chapitre 3, le banc fait gagner au moins une place sur le par.
                assert_eq!(l.bench, n as usize > CHAPTER2_END, "{skill:?} {n}");
                if n as usize > CHAPTER1_LEN {
                    let want = if n as usize > CHAPTER2_END { chapter3_mechanics(n, skill) } else { chapter2_mechanics(n, skill) };
                    let groups = grouped_mask(l).count_ones() as u8;
                    assert_eq!(groups, want.grouped, "{skill:?} {n}");
                    assert_eq!(l.barriers.len(), want.barriers as usize, "{skill:?} {n}");
                    assert!(l.barriers.iter().all(|b| b.k == want.barrier_k), "{skill:?} {n}");
                    assert!(want.barriers == 0 || crate::gen::barred_decoys(l) > 0, "{skill:?} {n}");
                    let mechanics = (!l.garages.is_empty()) as u8 + (groups > 0) as u8 + (!l.barriers.is_empty()) as u8 + l.bench as u8;
                    assert!(mechanics <= 2, "{skill:?} {n}");
                    if l.bench {
                        // Preuve : sans banc, le par du niveau avec banc ne suffit pas.
                        let without = LevelDef { bench: false, slots: l.par, ..l.clone() };
                        assert_eq!(solver::solve(&without, 2_000_000), Solve::Unsolvable, "{skill:?} {n} : le banc ne gagne aucune place");
                    }
                    if want.practice && handmade_level(n as usize).is_none() {
                        // Une marge d'au moins 2 places : le niveau se gagne avec 2 places de moins.
                        let tight = LevelDef { slots: l.slots - 2, ..l.clone() };
                        assert!(matches!(solver::solve(&tight, 300_000), Solve::Solved(_)), "{skill:?} {n} : marge");
                    }
                }
            }
            greedy_mean.push(greedy / (CHAPTER1_LEN - 3) as f32);
        }
        // Le glouton gagne de moins en moins souvent de Facile à Expert.
        assert!(greedy_mean[0] > greedy_mean[1] && greedy_mean[1] > greedy_mean[2] && greedy_mean[2] >= greedy_mean[3], "{greedy_mean:?}");
    }

    /// Imprime les empreintes des niveaux 4 à 40 :
    /// `cargo test --release --lib print_fingerprints -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn print_fingerprints() {
        for skill in Skill::ALL {
            println!("{skill:?} 0x{:016X}", fingerprint(&campaign(skill)[OPENERS..CHAPTER1_LEN]));
        }
    }
}

/// Empreintes des niveaux 1 à 60 de la v0.4.2 (Facile, Normal, Difficile, Expert), JSON complet de chaque
/// niveau à la suite, prises le 30/11/2026 avant le banc.
#[cfg(test)]
const LEVELS_1_60_V042: [u64; Skill::COUNT] = [0x6CFF_384B_333C_5092, 0x8BA2_15D7_2F5E_91B8, 0x1F57_0C56_BCC1_F33D, 0xA905_FEE2_4B73_9203];

/// Empreintes des niveaux 4 à 40 de la v0.2.3 (Facile, Normal, Difficile, Expert), prises en v0.4.0. Celles
/// des niveaux 1 à 40, avant le remplacement des tutoriels : 0xEC66_C056_CC09_5B14, 0xB0C9_5CB2_A171_5384,
/// 0x4275_4614_C0F8_CAC5, 0xD731_6CB2_DC58_4E22.
#[cfg(test)]
const LEVELS_4_40_FINGERPRINTS: [u64; Skill::COUNT] = [0xF68D_0FA6_3241_0B67, 0xCF28_5521_F2F0_C5BD, 0xFF1F_2939_77A5_8DDC, 0x251A_7ACE_42D9_BCB7];
