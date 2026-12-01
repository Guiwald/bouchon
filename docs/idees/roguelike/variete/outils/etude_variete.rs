//! Étude jetable (variété de la Tournée) : génère des runs de 8 niveaux dans chaque quartier, et
//! mesure, pour chaque niveau, ce que voit le joueur (véhicules, mécaniques) et ce que valent une
//! place de plus et la levée d'une mécanique (barrières, groupes), seules et ensemble.
//!
//! Même run, même graine de niveau dans tous les quartiers : les comparaisons sont appariées.
//! Une run à trois quartiers se recompose ensuite à partir des niveaux mesurés (scripts Python).
//!
//! cargo run --release --example _etude_variete -- <sortie.csv> <runs> [premier run] [parties] [plan|pur|gz] [tout|base]
//!
//! « pur » : chaque quartier garde sa seule mécanique (les garages ne restent qu'en Zone d'activités).
//! « gz » : les garages réservés à la Zone d'activités, qui garde les groupes et barrières de la rampe ;
//!          ailleurs, la rampe sans garages. Variantes : groupes de 3 coupés en 2 + 1, pas de levée des barrières.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use bouchon::gen::{endless_params, generate_info, grouped_mask, without_barriers, without_groups, GenParams};
use bouchon::logic::LevelDef;
use bouchon::skill::Skill;
use bouchon::solver::difficulty;

const LEVELS: usize = 8;
const CENTER: f32 = 0.75;

/// Les quartiers : le témoin (la rampe seule), puis les six du plan (§5.12).
const QUARTIERS: [&str; 7] = ["temoin", "ecoles", "vieille_ville", "zone", "gare", "marche", "stade"];

fn level_seed(run: u64, i: usize) -> u64 {
    0x7041_0000_0000_0000u64 ^ (run << 16) ^ i as u64
}

/// Recalcule le nombre de véhicules pour garder la densité de cases occupées.
fn keep_density(p: &mut GenParams, before: &GenParams) {
    let avg = |q: &GenParams| 1.0 + q.long_ratio * (1.0 + q.bus_share);
    let cells = before.vehicles as f32 * avg(before) + (2 * before.garages) as f32;
    let density = cells / (before.w * before.h) as f32;
    let cells2 = density * (p.w * p.h) as f32 - (2 * p.garages) as f32;
    p.vehicles = (cells2 / avg(p)).max(3.0) as usize;
}

/// Au plus deux mécaniques par niveau : garages, groupes, barrières, et le banc (v0.5).
fn two_mechanics(p: &mut GenParams, keep: &str) {
    let n = (p.garages > 0) as u8 + (p.grouped > 0) as u8 + (p.barriers > 0) as u8 + p.bench as u8;
    if n <= 2 {
        return;
    }
    match keep {
        "groups" => p.barriers = 0,
        "barriers" => p.grouped = 0,
        _ => p.barriers = 0,
    }
}

/// Quartier « pur » : sa mécanique seule. Les garages ne restent qu'en Zone d'activités.
fn purify(q: &str, p: &mut GenParams, before: &GenParams) {
    match q {
        "temoin" | "zone" => return,
        "gare" => p.barriers = 0,
        "stade" => p.grouped = 0,
        _ => {
            p.grouped = 0;
            p.barriers = 0;
        }
    }
    p.garages = 0;
    keep_density(p, before);
}

/// Garages réservés à la Zone d'activités : ailleurs, plus de garage ; la Zone garde la rampe.
fn garages_zone(q: &str, i: usize, p: &mut GenParams) {
    if q == "zone" {
        let mut z = endless_params(7 + 5 * i as u32, Skill::Hard);
        z.look = p.look;
        z.tier = 0;
        let before = z.clone();
        z.garages = 2;
        z.garage_cars = z.garage_cars.max(3);
        keep_density(&mut z, &before);
        if z.bench {
            // Le banc compte parmi les deux mécaniques : la Zone garde ses garages et le banc.
            z.grouped = 0;
            z.barriers = 0;
        }
        two_mechanics(&mut z, "groups");
        *p = z;
    } else if p.garages > 0 {
        let before = p.clone();
        p.garages = 0;
        keep_density(p, &before);
    }
}

fn params(q: &str, i: usize, mode: &str) -> GenParams {
    let mut p = params_plan(q, i);
    if mode == "pur" {
        let before = p.clone();
        purify(q, &mut p, &before);
    } else if mode == "gz" {
        garages_zone(q, i, &mut p);
    }
    p
}

/// Les groupes de 3 voyagent en 2 + 1 (même couleur, même ordre).
fn split3(l: &LevelDef) -> LevelDef {
    let mut g = Vec::new();
    for &x in &l.groups {
        if x == 3 {
            g.push(2);
            g.push(1);
        } else {
            g.push(x);
        }
    }
    LevelDef { groups: g, ..l.clone() }
}

fn params_plan(q: &str, i: usize) -> GenParams {
    let base = endless_params(7 + 5 * i as u32, Skill::Hard);
    let mut p = base.clone();
    p.look = ((CENTER - 0.05).max(0.0), (CENTER + 0.05).min(1.0));
    p.tier = 0;
    match q {
        "temoin" => {}
        // Beaucoup de bus : plus de véhicules longs, presque tous des bus.
        "ecoles" => {
            p.long_ratio = (p.long_ratio + 0.15).min(0.6);
            p.bus_share = 0.9;
            keep_density(&mut p, &base);
        }
        // Grilles étroites : une colonne et une rangée de moins.
        "vieille_ville" => {
            p.w = (p.w - 1).max(4);
            p.h = (p.h - 1).max(5);
            keep_density(&mut p, &base);
        }
        // Deux garages, d'au moins trois voitures, et rien d'autre : la rampe a déjà des garages
        // presque partout, c'est l'absence des autres mécaniques qui distingue ce quartier.
        "zone" => {
            p.garages = 2;
            p.garage_cars = p.garage_cars.max(3);
            p.grouped = 0;
            p.barriers = 0;
            keep_density(&mut p, &base);
        }
        // Une couleur en groupes partout, pas de barrière.
        "gare" => {
            p.grouped = p.grouped.max(1);
            p.barriers = 0;
            two_mechanics(&mut p, "groups");
        }
        // Sept couleurs, peu de véhicules longs.
        "marche" => {
            p.colors = 7;
            p.long_ratio *= 0.5;
            keep_density(&mut p, &base);
        }
        // Une barrière partout, pas de groupes.
        "stade" => {
            p.barriers = p.barriers.max(1);
            p.grouped = 0;
            two_mechanics(&mut p, "barriers");
        }
        _ => unreachable!(),
    }
    p
}

fn with_slot(l: &LevelDef) -> LevelDef {
    let mut l = l.clone();
    l.slots += 1;
    l.locked = l.locked.saturating_sub(1);
    l
}

#[allow(clippy::too_many_arguments)]
fn line(out: &mut Vec<String>, q: &str, run: u64, i: usize, variant: &str, l: &LevelDef, stage: i32, gen_ms: f64, n: usize, dseed: u64) {
    let d = difficulty(l, n, dseed);
    let cnt = |r: f32| (r * n as f32).round() as usize;
    let solv = match d.solvable {
        Some(true) => 1,
        Some(false) => 0,
        None => -1,
    };
    let ms = d.min_slots.map(|m| m as i32).unwrap_or(-1);
    let kind = |k: u8| l.vehicles.iter().filter(|v| v.kind == k).count();
    let gcars: usize = l.garages.iter().map(|g| g.cars.len()).sum();
    let groups = l.groups.iter().filter(|&&g| g >= 2).count();
    let gcolors = grouped_mask(l).count_ones();
    let bk = l.barriers.iter().map(|b| b.k).max().unwrap_or(0);
    out.push(format!(
        "{q},{run},{i},{variant},{},{},{},{},{},{},{},{gcars},{groups},{gcolors},{},{bk},{},{},{stage},{solv},{ms},{},{:.3},{n},{},{},{gen_ms:.2},{}",
        l.w,
        l.h,
        l.color_count(),
        kind(0),
        kind(1),
        kind(2),
        l.garages.len(),
        l.barriers.len(),
        l.slots,
        l.par,
        d.peak_slots,
        d.mean_slots,
        cnt(d.lookahead_win),
        cnt(d.greedy_win),
        l.bench as u8,
    ));
}

fn one_run(run: u64, n: usize, mode: &str, only_base: bool) -> Vec<String> {
    let mut out = Vec::new();
    for q in QUARTIERS {
        for i in 0..LEVELS {
            let seed = level_seed(run, i);
            let p = params(q, i, mode);
            let t = Instant::now();
            let (l, info) = generate_info(&p, seed);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            let st = info.stage as i32;
            line(&mut out, q, run, i, "base", &l, st, ms, n, seed ^ 0x1111);
            if only_base {
                continue;
            }
            line(&mut out, q, run, i, "slot", &with_slot(&l), st, ms, n, seed ^ 0x3333);
            if mode == "gz" {
                if l.groups.iter().any(|&g| g >= 2) {
                    let r = without_groups(&l);
                    line(&mut out, q, run, i, "nogrp", &r, st, ms, n, seed ^ 0xaaaa);
                    line(&mut out, q, run, i, "nogrp_slot", &with_slot(&r), st, ms, n, seed ^ 0xbbbb);
                }
                if l.groups.iter().any(|&g| g == 3) {
                    let r = split3(&l);
                    line(&mut out, q, run, i, "split3", &r, st, ms, n, seed ^ 0xcccc);
                    line(&mut out, q, run, i, "split3_slot", &with_slot(&r), st, ms, n, seed ^ 0xdddd);
                }
                continue;
            }
            if !l.barriers.is_empty() {
                let r = without_barriers(&l);
                line(&mut out, q, run, i, "nobar", &r, st, ms, n, seed ^ 0x8888);
                line(&mut out, q, run, i, "nobar_slot", &with_slot(&r), st, ms, n, seed ^ 0x9999);
            }
            if !l.groups.is_empty() && l.groups.iter().any(|&g| g >= 2) {
                let r = without_groups(&l);
                line(&mut out, q, run, i, "nogrp", &r, st, ms, n, seed ^ 0xaaaa);
                line(&mut out, q, run, i, "nogrp_slot", &with_slot(&r), st, ms, n, seed ^ 0xbbbb);
            }
        }
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let path = &a[1];
    let runs: u64 = a[2].parse().unwrap();
    let first: u64 = a.get(3).map(|s| s.parse().unwrap()).unwrap_or(0);
    let n: usize = a.get(4).map(|s| s.parse().unwrap()).unwrap_or(200);
    let mode: String = a.get(5).cloned().unwrap_or_else(|| "plan".into());
    let only_base = a.get(6).map(|s| s == "base").unwrap_or(false);
    if runs == 0 {
        for q in QUARTIERS {
            for i in 0..LEVELS {
                eprintln!("{q} {i} {:?}", params(q, i, &mode));
            }
        }
        return;
    }
    let items: Vec<u64> = (first..first + runs).collect();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let res: Mutex<Vec<(usize, Vec<String>)>> = Mutex::new(Vec::new());
    let t0 = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                if k >= items.len() {
                    break;
                }
                let lines = one_run(items[k], n, &mode, only_base);
                res.lock().unwrap().push((k, lines));
                let d = done.fetch_add(1, Ordering::Relaxed) + 1;
                if d % 20 == 0 || d == items.len() {
                    eprintln!("{d}/{} runs, {:.1} s", items.len(), t0.elapsed().as_secs_f64());
                }
            });
        }
    });
    let mut res = res.into_inner().unwrap();
    res.sort_by_key(|x| x.0);
    let mut s = String::from(
        "q,run,level,variant,w,h,colors,cars,vans,buses,garages,garage_cars,groups,grouped_colors,barriers,barrier_k,slots,par,stage,solvable,min_slots,peak,mean_slots,n,look,greedy,gen_ms,bench\n",
    );
    for (_, lines) in res {
        for l in lines {
            s.push_str(&l);
            s.push('\n');
        }
    }
    std::fs::write(path, s).unwrap();
    eprintln!("écrit {path} en {:.1} s ({threads} fils)", t0.elapsed().as_secs_f64());
}
