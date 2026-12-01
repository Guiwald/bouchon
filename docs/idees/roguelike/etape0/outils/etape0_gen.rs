//! Étape 0 de la Tournée : génération et preuve aux réglages de la run, puis la table des runs de
//! `faisabilite.md` (§3) et l'effet d'une place, refaits sur le code de la 1.0.
//!
//! Partie A, sur un seul fil (pour des temps comparables) : 3 000 niveaux de la Tournée (375 runs de
//! 8 niveaux, rampe 7 + 5i du mode infini Difficile, bande 0,70–0,80, `tier` 0). Pour chacun : le temps
//! de génération, l'étape du générateur (3 = niveau de secours), la preuve à 300 000 nœuds, le banc.
//!
//! Partie B : 40 runs de 10 niveaux de la rampe du mode infini (n = 6, 10, …, 42), en Difficile et en
//! Expert, avec leurs bandes du mode infini. Anticipateur sur 40 parties par niveau : le niveau, le même
//! avec une place ouverte de plus, et un niveau regénéré avec une place ouverte de moins.
//!
//! cargo run --release --example _etape0_gen -- [a|b|ab]

use std::time::Instant;

use bouchon::gen::{endless_params, generate_info, GenParams};
use bouchon::logic::LevelDef;
use bouchon::skill::Skill;
use bouchon::solver::{difficulty, solve, Solve};

fn level_seed(run: u64, i: usize) -> u64 {
    0x7041_0000_0000_0000u64 ^ (run << 16) ^ i as u64
}

fn pct(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() as f64 - 1.0) * q).round() as usize]
}

fn part_a() {
    let mut gen_ms = Vec::new();
    let mut solve_ms = Vec::new();
    let mut by_level: Vec<Vec<f64>> = vec![Vec::new(); 8];
    let (mut stages, mut solved, mut lost, mut unknown) = ([0usize; 4], 0, 0, 0);
    let mut bench = [0usize; 8];
    for run in 0..375u64 {
        for i in 0..8 {
            let mut p: GenParams = endless_params(7 + 5 * i as u32, Skill::Hard);
            p.look = (0.70, 0.80);
            p.tier = 0;
            let t = Instant::now();
            let (l, info) = generate_info(&p, level_seed(run, i));
            let ms = t.elapsed().as_secs_f64() * 1e3;
            gen_ms.push(ms);
            by_level[i].push(ms);
            stages[(info.stage as usize).min(3)] += 1;
            bench[i] += l.bench as usize;
            let t = Instant::now();
            match solve(&l, 300_000) {
                Solve::Solved(_) => solved += 1,
                Solve::Unsolvable => lost += 1,
                Solve::Unknown => unknown += 1,
            }
            solve_ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
    }
    let n = gen_ms.len();
    println!("A. {n} niveaux de la Tournée (rampe 7 + 5i, Difficile, bande 0,70–0,80), un seul fil.");
    println!(
        "   génération : p50 {:.1} ms, p95 {:.1} ms, max {:.1} ms",
        pct(&mut gen_ms.clone(), 0.5),
        pct(&mut gen_ms.clone(), 0.95),
        pct(&mut gen_ms.clone(), 1.0)
    );
    for (i, v) in by_level.iter_mut().enumerate() {
        println!(
            "   niveau {} (n = {}) : p50 {:.1} ms, p95 {:.1} ms, max {:.1} ms ; banc {} sur {}",
            i + 1,
            7 + 5 * i,
            pct(&mut v.clone(), 0.5),
            pct(&mut v.clone(), 0.95),
            pct(v, 1.0),
            bench[i],
            v.len()
        );
    }
    println!("   étapes du générateur : demandée {} ; assouplie {} + {} ; secours {}", stages[0], stages[1], stages[2], stages[3]);
    println!("   preuve (300 000 nœuds) : gagnables {solved}, perdus {lost}, inconnus {unknown}");
    println!(
        "   preuve, temps : p50 {:.1} ms, p95 {:.1} ms, max {:.1} ms",
        pct(&mut solve_ms.clone(), 0.5),
        pct(&mut solve_ms.clone(), 0.95),
        pct(&mut solve_ms.clone(), 1.0)
    );
}

fn with_slot(l: &LevelDef) -> LevelDef {
    let mut l = l.clone();
    l.slots += 1;
    l.locked = l.locked.saturating_sub(1);
    l
}

/// Réussite de run, essais indépendants, `fails` défaites permises.
fn run_success(ps: &[f64], fails: usize) -> f64 {
    let pts = fails + 1;
    let mut dist = vec![0.0; pts];
    dist[0] = 1.0;
    for &q in ps {
        let mut new = vec![0.0; pts];
        for f in 0..pts {
            let m = dist[f];
            if m == 0.0 {
                continue;
            }
            for j in 0..pts - f {
                new[f + j] += m * (1.0 - q).powi(j as i32) * q;
            }
        }
        dist = new;
    }
    dist.iter().sum()
}

fn part_b() {
    println!("B. 40 runs de 10 niveaux (n = 6, 10, …, 42), bandes du mode infini, anticipateur sur 40 parties.");
    for skill in [Skill::Hard, Skill::Expert] {
        let mut runs: Vec<[Vec<f64>; 3]> = Vec::new();
        for run in 0..40u64 {
            let mut v: [Vec<f64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
            for k in 0..10 {
                let n = 6 + 4 * k as u32;
                let seed = level_seed(1000 + run, k);
                let p = endless_params(n, skill);
                let (l, _) = generate_info(&p, seed);
                v[0].push(difficulty(&l, 40, seed ^ 0x1111).lookahead_win as f64);
                v[1].push(difficulty(&with_slot(&l), 40, seed ^ 0x3333).lookahead_win as f64);
                let mut q = p.clone();
                q.slots -= 1;
                q.locked += 1;
                let (lm, _) = generate_info(&q, seed);
                v[2].push(difficulty(&lm, 40, seed ^ 0x4444).lookahead_win as f64);
            }
            runs.push(v);
        }
        let mean = |j: usize| runs.iter().flat_map(|r| r[j].iter()).sum::<f64>() / (runs.len() * 10) as f64;
        println!(
            "   {skill:?} : anticipateur par niveau {:.2} ; +1 place {:.2} ; une place de moins, regénéré {:.2}",
            mean(0),
            mean(1),
            mean(2)
        );
        for fails in [0usize, 1, 2, 3, 5] {
            let b = runs.iter().map(|r| run_success(&r[0], fails)).sum::<f64>() / runs.len() as f64;
            let s = runs.iter().map(|r| run_success(&r[1], fails)).sum::<f64>() / runs.len() as f64;
            println!("     {fails} échec(s) permis : base {b:.3} ; +1 place partout {s:.3}");
        }
    }
}

fn main() {
    let what = std::env::args().nth(1).unwrap_or_else(|| "ab".into());
    if what.contains('a') {
        part_a();
    }
    if what.contains('b') {
        part_b();
    }
}
