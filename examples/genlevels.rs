//! Génère les campagnes : `cargo run --release --example genlevels [easy] [normal] [hard]`
//! (sans argument : les trois).
//!
//! Écrit `assets/levels_<difficulté>.json`, puis affiche, pour chaque niveau, ses paramètres et ses
//! mesures de difficulté. Les niveaux 1 à 3 sont les tutoriels faits main ; pour chacun des suivants,
//! on génère plusieurs candidats (graines fixes, donc fichier reproductible), mesurés en parallèle, et
//! on garde le plus proche des cibles. Après une régénération, monter la version de la campagne dans
//! `campaign::CAMPAIGN_VERSION`.

use bouchon::campaign::{campaign, tutorial_levels, CAMPAIGN_LEN};
use bouchon::gen::{campaign_params, compute_par, generate_info, slot_band, target_band, GenParams};
use bouchon::logic::LevelDef;
use bouchon::skill::Skill;
use bouchon::solver::{difficulty, solve, Difficulty, Solve};

/// Candidats générés par niveau : peu en Facile (une seule contrainte, l'ancienne), beaucoup quand
/// l'anticipateur doit tomber dans une bande étroite.
fn candidates(skill: Skill) -> u64 {
    match skill {
        Skill::Easy => 12,
        Skill::Expert => 240,
        _ => 160,
    }
}
/// Parties simulées par joueur pour mesurer un candidat.
const PLAYOUTS: usize = 120;
/// Budget du solveur pour le par d'un niveau de campagne.
const PAR_BUDGET: usize = 300_000;

fn write(skill: Skill, levels: &[LevelDef]) {
    let json = format!("[\n{}\n]\n", levels.iter().map(|l| l.to_json()).collect::<Vec<_>>().join(",\n"));
    let path = format!("assets/levels_{}.json", name(skill));
    std::fs::write(&path, json).expect("écriture");
    println!("→ {path}");
}

/// `--par` : recalcule seulement le par des niveaux existants (les niveaux ne changent pas, la
/// progression des joueurs reste valable).
fn par_only(skill: Skill) {
    let mut levels = campaign(skill);
    for l in &mut levels {
        l.par = compute_par(l, PAR_BUDGET);
    }
    println!("{} : par {:?}", name(skill), levels.iter().map(|l| l.par).collect::<Vec<_>>());
    write(skill, &levels);
}

fn name(skill: Skill) -> &'static str {
    match skill {
        Skill::Easy => "easy",
        Skill::Normal => "normal",
        Skill::Hard => "hard",
        Skill::Expert => "expert",
    }
}

/// Écart d'un candidat aux cibles (0 = parfait).
fn cost(d: &Difficulty, p: &GenParams) -> f32 {
    let (tightness, open) = (p.tightness, p.slots as usize);
    let (llo, lhi) = p.look;
    if lhi < 1.0 {
        // Normal et Difficile : d'abord la bande de l'anticipateur (et son centre), puis la marge.
        let center = (llo + lhi) / 2.0;
        let out = (llo - d.lookahead_win).max(d.lookahead_win - lhi).max(0.0);
        let mut c = 2.0 * out + 0.3 * (d.lookahead_win - center).abs();
        let (slo, _) = slot_band(tightness, open);
        match d.min_slots {
            Some(m) if (m as usize) < slo => c += 0.15 * (slo - m as usize) as f32,
            Some(_) => {}
            None => c += 0.1,
        }
        return c;
    }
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let only_par = args.iter().any(|a| a == "--par");
    let args: Vec<String> = args.into_iter().filter(|a| a != "--par").collect();
    for skill in Skill::ALL {
        if !args.is_empty() && !args.iter().any(|a| a == name(skill)) {
            continue;
        }
        if only_par {
            par_only(skill);
            continue;
        }
        println!("\n=== {} ===", name(skill));
        println!(" n tier grille coul  P/F/B   gar  places pers dens  t    | hasard glouton anticip (cible)    pic min nœuds");
        let mut levels: Vec<LevelDef> = Vec::with_capacity(CAMPAIGN_LEN);
        let mut by_tier = [(0usize, 0f32, 0f32, 0f32, 0f32); 3];
        for n in 1..=CAMPAIGN_LEN as u32 {
            let (level, tightness) = if n <= 3 {
                (tutos[n as usize - 1].clone(), 0.0)
            } else {
                let p = campaign_params(n, skill);
                // Candidats mesurés en parallèle ; le choix reste déterministe (coût, puis rang).
                let total = candidates(skill);
                let mut scored: Vec<(f32, u64, LevelDef)> = std::thread::scope(|sc| {
                    let handles: Vec<_> = (0..threads as u64)
                        .map(|t| {
                            let p = &p;
                            sc.spawn(move || {
                                let mut out = Vec::new();
                                let mut i = t;
                                while i < total {
                                    let seed = (skill.index() as u64) << 40 | (n as u64) << 20 | i;
                                    let (l, _) = generate_info(p, seed);
                                    let d = difficulty(&l, PLAYOUTS, seed);
                                    out.push((cost(&d, p), i, l));
                                    i += threads as u64;
                                }
                                out
                            })
                        })
                        .collect();
                    handles.into_iter().flat_map(|h| h.join().expect("fil de calcul")).collect()
                });
                scored.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                (scored.swap_remove(0).2, p.tightness)
            };
            let mut level = level;
            level.par = compute_par(&level, PAR_BUDGET);
            assert!(matches!(solve(&level, 300_000), Solve::Solved(_)), "{} {n} : non prouvé", name(skill));
            let d = difficulty(&level, PLAYOUTS, n as u64);
            let look = if n > 3 { campaign_params(n, skill).look } else { (0.0, 1.0) };
            let (cars, vans, buses) = kinds(&level);
            let cells: usize = level.vehicles.iter().map(|v| v.kind as usize + 1).sum::<usize>() + 2 * level.garages.len();
            let gar = level.garages.iter().map(|g| g.cars.len().to_string()).collect::<Vec<_>>().join("+");
            println!(
                "{n:2}  {}   {}x{}    {}   {:2}/{}/{}  {:5}  {}+{}   {:3}  {:3.0}% {:.2} | {:.2}   {:.2}    {:.2} ({:.2}-{:.2})  {}   {}  {}",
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
                look.0,
                look.1,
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
        write(skill, &levels);
    }
}
