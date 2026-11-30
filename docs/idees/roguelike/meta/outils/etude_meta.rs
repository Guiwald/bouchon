//! Étude jetable (méta de la Tournée) : génère des runs de 8 niveaux et écrit, pour chaque niveau et
//! chaque variante, les victoires des joueurs simulés. Tout le reste (patience, jokers, places) se
//! calcule ensuite sur ces comptes.
//!
//! cargo run --release --example _etude_meta -- <sortie.csv> <runs> <décalage n> <centres de bande> <extra 0|1> [premier run]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use bouchon::gen::{endless_params, generate_info, GenParams};
use bouchon::logic::LevelDef;
use bouchon::skill::Skill;
use bouchon::solver::difficulty;

const LEVELS: usize = 8;
const N: usize = 200;
const N_SEL: usize = 40;

fn band(c: f32) -> (f32, f32) {
    ((c - 0.05).max(0.0), (c + 0.05).min(1.0))
}

fn level_seed(run: u64, i: usize) -> u64 {
    0x7041_0000_0000_0000u64 ^ (run << 16) ^ i as u64
}

fn params(off: u32, i: usize, center: f32, colors_minus: bool) -> GenParams {
    let mut p = endless_params(off + 5 * i as u32, Skill::Hard);
    p.look = band(center);
    p.tier = 0;
    if colors_minus {
        p.colors = (p.colors - 1).max(2);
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
fn line(
    out: &mut Vec<String>,
    c: f32,
    run: u64,
    i: usize,
    variant: &str,
    p: &GenParams,
    l: &LevelDef,
    stage: i32,
    penalty: f32,
    gen_ms: f64,
    n: usize,
    dseed: u64,
) {
    let t = Instant::now();
    let d = difficulty(l, n, dseed);
    let diff_ms = t.elapsed().as_secs_f64() * 1e3;
    let cnt = |r: f32| (r * n as f32).round() as usize;
    let solv = match d.solvable {
        Some(true) => 1,
        Some(false) => 0,
        None => -1,
    };
    let ms = d.min_slots.map(|m| m as i32).unwrap_or(-1);
    out.push(format!(
        "{c:.2},{run},{i},{variant},{},{},{},{},{},{},{},{stage},{penalty:.3},{solv},{ms},{n},{},{},{},{gen_ms:.2},{diff_ms:.2}",
        p.colors,
        l.color_count(),
        p.garages,
        l.garages.len(),
        l.slots,
        l.vehicle_count(),
        l.par,
        cnt(d.lookahead_win),
        cnt(d.greedy_win),
        cnt(d.random_win),
    ));
}

fn gen(p: &GenParams, seed: u64) -> (LevelDef, i32, f32, f64) {
    let t = Instant::now();
    let (l, info) = generate_info(p, seed);
    (l, info.stage as i32, info.penalty, t.elapsed().as_secs_f64() * 1e3)
}

fn one_run(c: f32, run: u64, off: u32, extra: bool) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..LEVELS {
        let seed = level_seed(run, i);
        let p = params(off, i, c, false);
        let (l, st, pen, ms) = gen(&p, seed);
        line(&mut out, c, run, i, "base", &p, &l, st, pen, ms, N, seed ^ 0x1111);
        line(&mut out, c, run, i, "sel", &p, &l, st, pen, ms, N_SEL, seed ^ 0x2222);
        line(&mut out, c, run, i, "slot", &p, &with_slot(&l), st, pen, ms, N, seed ^ 0x3333);
        let ca = (c + 0.1).min(0.95);
        let pa = params(off, i, ca, true);
        let (la, sta, pena, msa) = gen(&pa, seed);
        line(&mut out, c, run, i, "alt", &pa, &la, sta, pena, msa, N, seed ^ 0x4444);
        line(&mut out, c, run, i, "altslot", &pa, &with_slot(&la), sta, pena, msa, N, seed ^ 0x5555);
        if extra {
            let pc = params(off, i, c, true);
            let (lc, stc, penc, msc) = gen(&pc, seed);
            line(&mut out, c, run, i, "c1", &pc, &lc, stc, penc, msc, N, seed ^ 0x6666);
            let pb = params(off, i, ca, false);
            let (lb, stb, penb, msb) = gen(&pb, seed);
            line(&mut out, c, run, i, "b1", &pb, &lb, stb, penb, msb, N, seed ^ 0x7777);
        }
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let path = &a[1];
    let runs: u64 = a[2].parse().unwrap();
    let off: u32 = a[3].parse().unwrap();
    let centers: Vec<f32> = a[4].split(',').map(|s| s.parse().unwrap()).collect();
    let extra = a[5] == "1";
    let first: u64 = a.get(6).map(|s| s.parse().unwrap()).unwrap_or(0);
    let items: Vec<(f32, u64)> = centers.iter().flat_map(|&c| (first..first + runs).map(move |r| (c, r))).collect();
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
                let (c, r) = items[k];
                let lines = one_run(c, r, off, extra);
                res.lock().unwrap().push((k, lines));
                let d = done.fetch_add(1, Ordering::Relaxed) + 1;
                if d % 50 == 0 || d == items.len() {
                    eprintln!("{d}/{} runs, {:.1} s", items.len(), t0.elapsed().as_secs_f64());
                }
            });
        }
    });
    let mut res = res.into_inner().unwrap();
    res.sort_by_key(|x| x.0);
    let mut s = String::from(
        "center,run,level,variant,colors_req,colors_got,garages_req,garages_got,slots,vehicles,par,stage,penalty,solvable,min_slots,n,look,greedy,random,gen_ms,diff_ms\n",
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
