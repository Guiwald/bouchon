//! Génère les campagnes : `cargo run --release --example genlevels [easy] [normal] [hard] [expert]
//! [--chapter2 | --chapter3] [--par]` (sans nom de difficulté : les quatre).
//!
//! Écrit `assets/levels_<difficulté>.json`, puis affiche, pour chaque niveau, ses paramètres et ses
//! mesures de difficulté. Les niveaux 41, 46 et 61 sont faits main ; pour chacun des autres, on
//! génère plusieurs candidats (graines fixes, donc fichier reproductible), mesurés en parallèle, et
//! on garde le plus proche des cibles.
//!
//! - `--chapter3` : garde tels quels les niveaux 1 à 60 du fichier existant (par compris) et ne
//!   génère que le chapitre 3 (61 à 80, le banc). C'est le mode à utiliser : la progression des joueurs
//!   reste valable et `campaign::CAMPAIGN_VERSION` ne bouge pas.
//! - `--chapter2` : garde les niveaux 1 à 40 et régénère les chapitres 2 et 3.
//! - sans `--chapter2` : régénère tout. Les niveaux 1 à 40 sortent identiques tant que le générateur
//!   n'a pas changé pour eux ; sinon, monter la version de la campagne dans `CAMPAIGN_VERSION`.
//! - `--par` : recalcule seulement le par des niveaux existants (avec `--chapter2` : des niveaux 41
//!   à 60 seulement).

use bouchon::campaign::{campaign, handmade_level, CAMPAIGN_LEN, CHAPTER1_LEN, CHAPTER2_END, OPENERS};
use bouchon::gen::{
    barred_decoys, bench_pars, campaign_params, chapter2_mechanics, chapter3_mechanics, compute_par, fill_traps, generate_info, grouped_mask, slot_band,
    target_band, without_barriers, without_groups, GenParams, Mechanics,
};
use bouchon::logic::LevelDef;
use bouchon::skill::Skill;
use bouchon::solver::{difficulty, solve, Difficulty, Solve};

/// Candidats générés par niveau : peu en Facile (une seule contrainte, l'ancienne), beaucoup quand
/// l'anticipateur doit tomber dans une bande étroite. Le chapitre 2 en demande plus en Facile, où les
/// pièges de remplissage sont rares.
fn candidates(skill: Skill, n: u32) -> u64 {
    match skill {
        Skill::Easy if n as usize > CHAPTER1_LEN => 64,
        Skill::Easy => 12,
        Skill::Expert => 240,
        _ => 160,
    }
}
/// Parties simulées par joueur pour mesurer un candidat.
const PLAYOUTS: usize = 120;
/// Budget du solveur pour le par d'un niveau de campagne.
const PAR_BUDGET: usize = 300_000;
/// Baisse de l'anticipateur qu'une mécanique doit produire, par rapport au même niveau sans elle.
const MECH_DROP: f32 = 0.05;

fn write(skill: Skill, levels: &[LevelDef]) {
    let json = format!("[\n{}\n]\n", levels.iter().map(|l| l.to_json()).collect::<Vec<_>>().join(",\n"));
    let path = format!("assets/levels_{}.json", name(skill));
    std::fs::write(&path, json).expect("écriture");
    println!("→ {path}");
}

/// `--par` : recalcule seulement le par des niveaux existants à partir de l'index `from` (les
/// niveaux ne changent pas, la progression des joueurs reste valable).
fn par_only(skill: Skill, from: usize) {
    let mut levels = campaign(skill);
    for l in levels.iter_mut().skip(from) {
        l.par = compute_par(l, PAR_BUDGET);
    }
    println!("{} : par {:?}", name(skill), levels.iter().map(|l| l.par).collect::<Vec<_>>());
    write(skill, &levels);
}

/// `--ouverture` : régénère seulement les niveaux 1 à 3 (v0.4.1, à la place des tutoriels) ; les niveaux
/// 4 à 60 restent tels quels.
fn regenerate_openers(skill: Skill, threads: usize) {
    let mut levels = campaign(skill);
    println!("\n=== {} : niveaux 1 à {OPENERS} ===", name(skill));
    for n in 1..=OPENERS as u32 {
        let mut level = pick(skill, n, threads);
        level.par = compute_par(&level, PAR_BUDGET);
        assert!(matches!(solve(&level, 300_000), Solve::Solved(_)), "{} {n} : non prouvé", name(skill));
        let d = difficulty(&level, PLAYOUTS, n as u64);
        let p = campaign_params(n, skill);
        println!(
            "{n}  {}x{} coul {} véhicules {} pers {} par {} | hasard {:.2} glouton {:.2} anticipateur {:.2} (cible {:.2}-{:.2}) min {}",
            level.w,
            level.h,
            level.color_count(),
            level.vehicles.len(),
            level.queue.len(),
            level.par,
            d.random_win,
            d.greedy_win,
            d.lookahead_win,
            p.look.0,
            p.look.1,
            d.min_slots.map_or("?".to_string(), |m| m.to_string()),
        );
        levels[n as usize - 1] = level;
    }
    let d4 = difficulty(&levels[OPENERS], PLAYOUTS, 4);
    println!("4  (inchangé) véhicules {} pers {} | hasard {:.2} glouton {:.2} anticipateur {:.2}", levels[OPENERS].vehicles.len(), levels[OPENERS].queue.len(), d4.random_win, d4.greedy_win, d4.lookahead_win);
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
    if (tightness >= 0.3 || llo > 0.0) && d.lookahead_win < 0.7 {
        c += 0.7 - d.lookahead_win;
    }
    c
}

/// Mesures d'un niveau des chapitres 2 et 3 : avec ses mécaniques, sans ses groupes, sans ses
/// barrières, sans son banc ; et ses pars avec et sans banc.
struct Mech {
    d: Difficulty,
    no_groups: Option<Difficulty>,
    no_barriers: Option<Difficulty>,
    no_bench: Option<Difficulty>,
    pars: Option<(u8, Option<u8>)>,
    traps: usize,
    decoys: usize,
}

fn measure(l: &LevelDef, seed: u64) -> Mech {
    let d = difficulty(l, PLAYOUTS, seed);
    let no_groups = (grouped_mask(l) != 0).then(|| difficulty(&without_groups(l), PLAYOUTS, seed));
    let no_barriers = (!l.barriers.is_empty()).then(|| difficulty(&without_barriers(l), PLAYOUTS, seed));
    let no_bench = l.bench.then(|| difficulty(&LevelDef { bench: false, ..l.clone() }, PLAYOUTS, seed));
    let pars = l.bench.then(|| bench_pars(l, PAR_BUDGET));
    Mech { d, no_groups, no_barriers, no_bench, pars, traps: fill_traps(l, PAR_BUDGET), decoys: barred_decoys(l) }
}

/// Mécaniques prévues du niveau `n` (chapitres 2 et 3).
fn wanted(n: u32, skill: Skill) -> Mechanics {
    if n as usize > CHAPTER2_END {
        chapter3_mechanics(n, skill)
    } else {
        chapter2_mechanics(n, skill)
    }
}

/// Places de par que le banc fait gagner (9 : sans banc, pas de solution même avec 8 places).
fn bench_gain(m: &Mech) -> i32 {
    m.pars.map_or(0, |(with, without)| without.map_or(9, |w| w as i32 - with as i32))
}

/// Écart d'un candidat des chapitres 2 et 3 aux exigences de ses mécaniques (0 = toutes tenues) : les
/// mécaniques prévues sont là ; les groupes font des pièges (1, 2 sur un pic) et font baisser
/// l'anticipateur d'au moins [`MECH_DROP`] ; les barrières le font baisser autant, ou font monter le
/// nombre minimal de places ; le banc fait gagner au moins une place sur le par (exigence ferme) ; un
/// niveau de pratique garde 2 places de marge.
fn mech_cost(n: u32, skill: Skill, l: &LevelDef, m: &Mech) -> f32 {
    let want = wanted(n, skill);
    let mut c = 0.0;
    if l.bench != want.bench {
        c += 5.0;
    }
    if l.bench && bench_gain(m) < 1 {
        c += 5.0;
    }
    if grouped_mask(l).count_ones() as u8 != want.grouped {
        c += 1.0;
    }
    if l.barriers.len() != want.barriers as usize || l.barriers.iter().any(|b| b.k != want.barrier_k) {
        c += 1.0;
    }
    if let Some(g) = &m.no_groups {
        let need = 1 + (l.tier > 0) as usize;
        if m.traps < need {
            c += 0.6 * (need - m.traps) as f32;
        }
        let drop = g.lookahead_win - m.d.lookahead_win;
        if drop < MECH_DROP {
            c += 0.4 + (MECH_DROP - drop).min(0.3);
        }
    }
    if let Some(b) = &m.no_barriers {
        let drop = b.lookahead_win - m.d.lookahead_win;
        let more_slots = matches!((m.d.min_slots, b.min_slots), (Some(x), Some(y)) if x > y);
        if drop < MECH_DROP && !more_slots {
            c += 0.8 + (MECH_DROP - drop).min(0.3);
        }
        if m.decoys == 0 {
            c += 1.0;
        }
    }
    if want.practice {
        let margin = l.slots as i32 - m.d.min_slots.map_or(l.slots as i32, |x| x as i32);
        if margin < 2 {
            c += 0.6 * (2 - margin) as f32;
        }
    }
    c
}

fn kinds(l: &LevelDef) -> (usize, usize, usize) {
    let count = |k| l.vehicles.iter().filter(|v| v.kind == k).count();
    (count(0), count(1), count(2))
}

/// Meilleur candidat généré pour le niveau `n`.
fn pick(skill: Skill, n: u32, threads: usize) -> LevelDef {
    let p = campaign_params(n, skill);
    let mechanics = n as usize > CHAPTER1_LEN;
    // Candidats mesurés en parallèle ; le choix reste déterministe (coût, puis rang).
    let total = candidates(skill, n);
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
                        let c = if mechanics {
                            let m = measure(&l, seed);
                            cost(&m.d, p) + mech_cost(n, skill, &l, &m)
                        } else {
                            cost(&difficulty(&l, PLAYOUTS, seed), p)
                        };
                        out.push((c, i, l));
                        i += threads as u64;
                    }
                    out
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().expect("fil de calcul")).collect()
    });
    scored.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    scored.swap_remove(0).2
}

/// Sommes par tier : (niveaux, hasard, glouton, anticipateur, places minimales).
type Tiers = [(usize, f32, f32, f32, f32); 3];

fn add_tier(t: &mut Tiers, l: &LevelDef, d: &Difficulty) {
    let t = &mut t[l.tier as usize];
    t.0 += 1;
    t.1 += d.random_win;
    t.2 += d.greedy_win;
    t.3 += d.lookahead_win;
    t.4 += d.min_slots.unwrap_or(l.slots) as f32;
}

fn print_tiers(title: &str, t: &Tiers) {
    for (tier, t) in t.iter().enumerate() {
        if t.0 > 0 {
            let k = t.0 as f32;
            println!(
                "  {title}, tier {tier} ({} niveaux) : hasard {:.2}, glouton {:.2}, anticipateur {:.2}, places minimales {:.1}",
                t.0,
                t.1 / k,
                t.2 / k,
                t.3 / k,
                t.4 / k
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let only_par = args.iter().any(|a| a == "--par");
    let openers = args.iter().any(|a| a == "--ouverture");
    let chapter2 = args.iter().any(|a| a == "--chapter2");
    let chapter3 = args.iter().any(|a| a == "--chapter3");
    let names: Vec<String> = args.into_iter().filter(|a| !a.starts_with("--")).collect();
    for skill in Skill::ALL {
        if !names.is_empty() && !names.iter().any(|a| a == name(skill)) {
            continue;
        }
        if only_par {
            par_only(skill, if chapter3 { CHAPTER2_END } else if chapter2 { CHAPTER1_LEN } else { 0 });
            continue;
        }
        if openers {
            regenerate_openers(skill, threads);
            continue;
        }
        println!("\n=== {} ===", name(skill));
        println!(
            " n tier grille coul  P/F/B   gar  places pers dens  t    | hasard glouton anticip (cible)    pic min nœuds | grp bar(k) pièges leurres | banc : par avec/sans | anticip. sans grp / sans bar / sans banc"
        );
        let mut levels: Vec<LevelDef> = Vec::with_capacity(CAMPAIGN_LEN);
        let keep = if chapter3 { CHAPTER2_END } else if chapter2 { CHAPTER1_LEN } else { 0 };
        let kept = if keep > 0 {
            let old = campaign(skill);
            assert!(old.len() >= keep, "{} : moins de {keep} niveaux", name(skill));
            old[..keep].to_vec()
        } else {
            Vec::new()
        };
        let mut tiers1: Tiers = Default::default();
        let mut tiers2: Tiers = Default::default();
        let mut tiers3: Tiers = Default::default();
        // Effet des mécaniques aux chapitres 2 et 3 : (niveaux, anticipateur avec, anticipateur sans).
        let mut fx_groups = (0usize, 0f32, 0f32);
        let mut fx_barriers = (0usize, 0f32, 0f32);
        let mut fx_bench = (0usize, 0f32, 0f32);
        let mut gains = Vec::new();
        for n in 1..=CAMPAIGN_LEN as u32 {
            let i = n as usize;
            let fixed = i <= kept.len();
            let handmade = handmade_level(i);
            let mut level = if fixed {
                kept[i - 1].clone()
            } else if let Some(l) = handmade.clone() {
                l
            } else {
                pick(skill, n, threads)
            };
            if !fixed {
                level.par = compute_par(&level, PAR_BUDGET);
            }
            assert!(matches!(solve(&level, 300_000), Solve::Solved(_)), "{} {n} : non prouvé", name(skill));
            let (tightness, look) = if handmade.is_some() {
                (0.0, (0.0, 1.0))
            } else {
                let p = campaign_params(n, skill);
                (p.tightness, p.look)
            };
            let m = if i > CHAPTER1_LEN {
                measure(&level, n as u64)
            } else {
                Mech { d: difficulty(&level, PLAYOUTS, n as u64), no_groups: None, no_barriers: None, no_bench: None, pars: None, traps: 0, decoys: 0 }
            };
            if level.bench {
                assert!(bench_gain(&m) >= 1, "{} {n} : le banc ne gagne aucune place", name(skill));
                gains.push(bench_gain(&m));
            }
            let d = &m.d;
            let (cars, vans, buses) = kinds(&level);
            let cells: usize = level.vehicles.iter().map(|v| v.kind as usize + 1).sum::<usize>() + 2 * level.garages.len();
            let gar = level.garages.iter().map(|g| g.cars.len().to_string()).collect::<Vec<_>>().join("+");
            let bars = level.barriers.iter().map(|b| b.k.to_string()).collect::<Vec<_>>().join("+");
            let fmt = |x: &Option<Difficulty>| x.as_ref().map_or("  - ".to_string(), |x| format!("{:.2}", x.lookahead_win));
            let pars = m.pars.map_or("  -  ".to_string(), |(w, wo)| format!("{w} / {}", wo.map_or("?".to_string(), |x| x.to_string())));
            println!(
                "{n:2}  {}   {}x{}    {}   {:2}/{}/{}  {:5}  {}+{}   {:3}  {:3.0}% {:.2} | {:.2}   {:.2}    {:.2} ({:.2}-{:.2})  {}   {}  {:6} |  {}   {:4}   {}      {}    | {:^19} | {} / {} / {}",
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
                grouped_mask(&level).count_ones(),
                if bars.is_empty() { "-".to_string() } else { bars },
                m.traps,
                m.decoys,
                pars,
                fmt(&m.no_groups),
                fmt(&m.no_barriers),
                fmt(&m.no_bench),
            );
            if n > 3 && i <= CHAPTER1_LEN {
                add_tier(&mut tiers1, &level, d);
            }
            if i > CHAPTER1_LEN && handmade.is_none() {
                add_tier(if i > CHAPTER2_END { &mut tiers3 } else { &mut tiers2 }, &level, d);
                if let Some(b) = &m.no_bench {
                    fx_bench = (fx_bench.0 + 1, fx_bench.1 + d.lookahead_win, fx_bench.2 + b.lookahead_win);
                }
                if let Some(g) = &m.no_groups {
                    fx_groups = (fx_groups.0 + 1, fx_groups.1 + d.lookahead_win, fx_groups.2 + g.lookahead_win);
                }
                if let Some(b) = &m.no_barriers {
                    fx_barriers = (fx_barriers.0 + 1, fx_barriers.1 + d.lookahead_win, fx_barriers.2 + b.lookahead_win);
                }
            }
            levels.push(level);
        }
        print_tiers("chapitre 1 (4-40)", &tiers1);
        print_tiers("chapitre 2 (générés)", &tiers2);
        print_tiers("chapitre 3 (générés)", &tiers3);
        for (label, fx) in [("groupes", fx_groups), ("barrières", fx_barriers), ("banc", fx_bench)] {
            if fx.0 > 0 {
                let k = fx.0 as f32;
                println!("  chapitres 2 et 3, niveaux à {label} ({}) : anticipateur {:.2} avec, {:.2} sans", fx.0, fx.1 / k, fx.2 / k);
            }
        }
        if !gains.is_empty() {
            println!("  banc : places de par gagnées {gains:?}");
        }
        write(skill, &levels);
    }
}
