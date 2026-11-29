//! Niveaux de la campagne, embarqués dans le binaire : un fichier par niveau de difficulté
//! (`assets/levels_easy.json`, `levels_normal.json`, `levels_hard.json`), tableaux JSON de
//! [`LevelDef`] produits par `cargo run --release --example genlevels`.
//!
//! Les trois campagnes ont le même nombre de niveaux et le même ordre d'apparition des mécaniques ;
//! les niveaux 1 à 3 (tutoriels faits main, [`tutorial_levels`]) sont identiques.

use nanoserde::DeJson;

use crate::logic::{Dir, Kind, LevelDef, VehicleDef};
use crate::skill::Skill;

/// Nombre de niveaux de chaque campagne.
pub const CAMPAIGN_LEN: usize = 40;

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

/// Les trois tutoriels, communs aux trois campagnes.
/// 1. Deux voitures libres : toucher une voiture, elle sort et embarque sa couleur.
/// 2. Une voiture bloquée doit attendre que la voiture devant elle soit partie.
/// 3. La couleur de tête est enterrée : il faut garer un bloqueur en attendant son tour.
pub fn tutorial_levels() -> Vec<LevelDef> {
    let level = |w, h, vehicles, queue| LevelDef { w, h, vehicles, garages: vec![], slots: 4, locked: 0, queue, tier: 0, par: 0, groups: vec![], barriers: vec![] };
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::{self, Solve};

    #[test]
    fn tutorials_are_valid_and_solvable() {
        for l in tutorial_levels() {
            l.validate().unwrap();
            assert!(matches!(solver::solve(&l, 10_000), Solve::Solved(_)));
        }
    }

    /// Chaque niveau des trois campagnes est valide, prouvé résoluble avec ses seules places
    /// ouvertes (solution rejouée dans le moteur), et la campagne suit la structure prévue.
    #[test]
    fn campaigns_are_valid_solvable_and_well_formed() {
        let tutos = tutorial_levels();
        let mut greedy_mean = Vec::new();
        for skill in Skill::ALL {
            let levels = campaign(skill);
            assert_eq!(levels.len(), CAMPAIGN_LEN, "{skill:?}");
            // Les tutoriels, au par près (calculé par l'outil de campagne).
            let head: Vec<LevelDef> = levels[..3].iter().map(|l| LevelDef { par: 0, ..l.clone() }).collect();
            assert_eq!(&head[..], &tutos[..], "{skill:?}");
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
                let later = if skill == Skill::Expert { (4, 3) } else { (5, 2) };
                assert_eq!((l.slots, l.locked), if n < 8 { (4, 0) } else { later }, "{skill:?} {n}");
                assert!(n >= 6 || l.vehicles.iter().all(|v| v.kind == 0), "{skill:?} {n}");
                assert!(n >= 11 || l.garages.is_empty(), "{skill:?} {n}");
                assert_eq!(l.tier > 0, n % 5 == 0, "{skill:?} {n}");
                if n > 3 {
                    let (m, st) = solver::Model::from_level(l).unwrap();
                    greedy += m.playouts(&st, 40, &mut crate::rng::Rng::new(n as u64)).1 as f32 / 40.0;
                }
            }
            greedy_mean.push(greedy / (CAMPAIGN_LEN - 3) as f32);
        }
        // Le glouton gagne de moins en moins souvent de Facile à Expert.
        assert!(greedy_mean[0] > greedy_mean[1] && greedy_mean[1] > greedy_mean[2] && greedy_mean[2] >= greedy_mean[3], "{greedy_mean:?}");
    }
}
