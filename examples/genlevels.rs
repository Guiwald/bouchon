//! Génère les trois campagnes : `cargo run --release --example genlevels`.
//!
//! Écrit `assets/levels_easy.json`, `assets/levels_normal.json` et `assets/levels_hard.json`, puis
//! affiche, pour chaque niveau, ses paramètres et ses mesures de difficulté. Les niveaux 1 à 3 sont
//! les tutoriels faits main ; pour chacun des suivants, on génère plusieurs candidats (graines
//! fixes, donc fichier reproductible) et on garde le plus proche des cibles.

use bouchon::campaign::{tutorial_levels, CAMPAIGN_LEN};
use bouchon::gen::{campaign_params, generate_info, slot_band, target_band};
use bouchon::logic::LevelDef;
use bouchon::skill::Skill;
use bouchon::solver::{difficulty, solve, Difficulty, Solve};

/// Candidats générés par niveau.
const CANDIDATES: u64 = 12;
/// Parties simulées par joueur pour mesurer un candidat.
const PLAYOUTS: usize = 120;

fn name(skill: Skill) -> &'static str {
    match skill {
        Skill::Easy => "easy",
        Skill::Normal => "normal",
        Skill::Hard => "hard",
    }
}

/// Écart d'un candidat aux cibles (0 = parfait).
fn cost(d: &Difficulty, tightness: f32, open: usize) -> f32 {
    let (lo, hi) = target_band(tightness);
    let center = (lo + hi) / 2.0;
    let mut c = (d.score - center).abs();
    let (slo, shi) = slot_band(tightness, open);
    match d.min_slots {
        Some(m) if (m as usize) < slo => c += 0.15 * (slo - m as usize) as f32,
        Some(m) if (m as usize) > shi => c += 0.15 * (m as usize - shi) as f32,
        Some(_) => {}
        None => c += 0.1,
    }
    if tightness >= 0.3 && d.lookahead_win < 0.7 {
        c += 0.7 - d.lookahead_win;
    }
    c
}

fn kinds(l: &LevelDef) -> (usize, usize, usize) {
    let count = |k| l.vehicles.iter().filter(|v| v.kind == k).count();
    (count(0), count(1), count(2))
}

fn main() {
    let tutos = tutorial_levels();
    for skill in Skill::ALL {
        println!("\n=== {} ===", name(skill));
        println!(" n tier grille coul  P/F/B   gar  places pers dens  t    | hasard glouton anticip pic min nœuds");
        let mut levels: Vec<LevelDef> = Vec::with_capacity(CAMPAIGN_LEN);
        let mut by_tier = [(0usize, 0f32, 0f32, 0f32, 0f32); 3];
        for n in 1..=CAMPAIGN_LEN as u32 {
            let (level, tightness) = if n <= 3 {
                (tutos[n as usize - 1].clone(), 0.0)
            } else {
                let p = campaign_params(n, skill);
                let mut best: Option<(f32, LevelDef)> = None;
                for i in 0..CANDIDATES {
                    let seed = (skill.index() as u64) << 40 | (n as u64) << 20 | i;
                    let (l, _) = generate_info(&p, seed);
                    let d = difficulty(&l, PLAYOUTS, seed);
                    let c = cost(&d, p.tightness, p.slots as usize);
                    if best.as_ref().is_none_or(|b| c < b.0) {
                        best = Some((c, l));
                    }
                }
                (best.unwrap().1, p.tightness)
            };
            assert!(matches!(solve(&level, 300_000), Solve::Solved(_)), "{} {n} : non prouvé", name(skill));
            let d = difficulty(&level, PLAYOUTS, n as u64);
            let (cars, vans, buses) = kinds(&level);
            let cells: usize = level.vehicles.iter().map(|v| v.kind as usize + 1).sum::<usize>() + 2 * level.garages.len();
            let gar = level.garages.iter().map(|g| g.cars.len().to_string()).collect::<Vec<_>>().join("+");
            println!(
                "{n:2}  {}   {}x{}    {}   {:2}/{}/{}  {:5}  {}+{}   {:3}  {:3.0}% {:.2} | {:.2}   {:.2}    {:.2}    {}   {}  {}",
                level.tier,
                level.w,
                level.h,
                level.color_count(),
                cars,
                vans,
                buses,
                if gar.is_empty() { "-".to_string() } else { gar },
                level.slots,
                level.locked,
                level.queue.len(),
                100.0 * cells as f32 / (level.w * level.h) as f32,
                tightness,
                d.random_win,
                d.greedy_win,
                d.lookahead_win,
                d.peak_slots,
                d.min_slots.map_or("?".to_string(), |m| m.to_string()),
                d.solver_nodes,
            );
            if n > 3 {
                let t = &mut by_tier[level.tier as usize];
                t.0 += 1;
                t.1 += d.random_win;
                t.2 += d.greedy_win;
                t.3 += d.lookahead_win;
                t.4 += d.min_slots.unwrap_or(level.slots) as f32;
            }
            levels.push(level);
        }
        for (tier, t) in by_tier.iter().enumerate() {
            if t.0 > 0 {
                let k = t.0 as f32;
                println!(
                    "  tier {tier} ({} niveaux) : hasard {:.2}, glouton {:.2}, anticipateur {:.2}, places minimales {:.1}",
                    t.0,
                    t.1 / k,
                    t.2 / k,
                    t.3 / k,
                    t.4 / k
                );
            }
        }
        let json = format!("[\n{}\n]\n", levels.iter().map(|l| l.to_json()).collect::<Vec<_>>().join(",\n"));
        let path = format!("assets/levels_{}.json", name(skill));
        std::fs::write(&path, json).expect("écriture");
        println!("→ {path}");
    }
}
