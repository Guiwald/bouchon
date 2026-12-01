//! Étape 0 de la Tournée : l'état après la Grue et après Mélanger est-il bien relu par le solveur ?
//!
//! Pour des niveaux aux réglages de la run (rampe 7 + 5i du mode infini Difficile, bande 0,70–0,80), on
//! joue une partie de la solution prouvée, puis on applique la Grue (sur chaque véhicule qu'elle peut
//! prendre) ou Mélanger (le plan complet, puis celui que propose `shuffle_choice`). On résout depuis cet
//! état avec `solve_state`. Si le solveur trouve une solution, on la rejoue dans le vrai moteur
//! (`GameState`) : elle doit gagner. Si `Model::from_state` lisait mal les couleurs ou les places, la
//! solution échouerait dans le moteur.
//!
//! cargo run --release --example _etape0_bonus -- <runs>

use bouchon::gen::{endless_params, generate};
use bouchon::logic::{GameState, TapResult};
use bouchon::rng::Rng;
use bouchon::skill::Skill;
use bouchon::solver::{shuffle_choice, solve, solve_state, Move, Solve};

fn level_seed(run: u64, i: usize) -> u64 {
    0x7041_0000_0000_0000u64 ^ (run << 16) ^ i as u64
}

fn replay_from(st: &GameState, path: &[Move]) -> bool {
    let mut s = st.clone();
    s.board_all();
    for &mv in path {
        if !mv.apply(&mut s) {
            return false;
        }
        s.board_all();
    }
    s.is_won()
}

#[derive(Default)]
struct Count {
    cases: usize,
    solved: usize,
    replay_ok: usize,
    unsolvable: usize,
    unknown: usize,
}

impl Count {
    fn add(&mut self, st: &GameState) {
        self.cases += 1;
        match solve_state(st, 300_000) {
            Solve::Solved(path) => {
                self.solved += 1;
                self.replay_ok += replay_from(st, &path) as usize;
            }
            Solve::Unsolvable => self.unsolvable += 1,
            Solve::Unknown => self.unknown += 1,
        }
    }
    fn print(&self, name: &str) {
        println!(
            "{name} : {} états ; solution trouvée {} (rejouée et gagnante dans le moteur : {}) ; prouvés perdus {} ; inconnus {}",
            self.cases, self.solved, self.replay_ok, self.unsolvable, self.unknown
        );
    }
}

fn main() {
    let runs: u64 = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(100);
    let mut rng = Rng::new(0xE7A9_E000);
    let (mut grue, mut melange_plein, mut melange_choisi) = (Count::default(), Count::default(), Count::default());
    let mut levels = 0;
    for run in 0..runs {
        for i in 0..8 {
            let mut p = endless_params(7 + 5 * i as u32, Skill::Hard);
            p.look = (0.70, 0.80);
            p.tier = 0;
            let l = generate(&p, level_seed(run, i));
            let Solve::Solved(path) = solve(&l, 300_000) else { continue };
            levels += 1;
            let k = rng.below(path.len().max(1) * 2 / 3 + 1);
            let mut s = GameState::new(&l);
            s.board_all();
            for mv in &path[..k.min(path.len())] {
                assert!(mv.apply(&mut s));
                s.board_all();
            }
            // La Grue, sur chaque véhicule qu'elle peut prendre.
            for id in s.crane_targets() {
                let mut g = s.clone();
                if let TapResult::Exit { .. } = g.crane(id) {
                    grue.add(&g);
                }
            }
            // Mélanger : le plan complet, puis le choix vérifié par le solveur.
            let plan = s.shuffle_plan(usize::MAX);
            if !plan.is_empty() {
                let mut m = s.clone();
                m.set_colors(&plan);
                melange_plein.add(&m);
            }
            if let Some(choice) = shuffle_choice(&s, 300_000) {
                let mut m = s.clone();
                m.set_colors(&choice);
                melange_choisi.add(&m);
            }
        }
    }
    println!("{levels} niveaux aux réglages de la run, partie jouée jusqu'à un point tiré dans les deux premiers tiers de la solution.");
    grue.print("Grue");
    melange_plein.print("Mélanger, plan complet");
    melange_choisi.print("Mélanger, choix vérifié (shuffle_choice)");
}
