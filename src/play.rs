//! Écran de jeu : disposition, animations, entrées, bonus, fin de partie.

use macroquad::prelude::*;

use bouchon::defi::{DEFI_BOOSTERS, DEFI_HINT};
use bouchon::logic::{Blocker, Cell, Defeat, Dir, GameState, Kind, LevelDef, SitRefusal, TapResult, VState};
use bouchon::music::{beat_secs, Scene};
use bouchon::skill::Skill;
use bouchon::solver::{shuffle_choice, solve_state, Move, Solve};

use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::defi_ui::SharePanel;
use crate::save::{SaveData, WinGift, AID_BOOSTER, AID_HINT, AID_UNDO, BOOSTERS, BOOSTER_UNLOCK};
use crate::sfx::Sfx;
use crate::Ctx;

// ---------------------------------------------------------------------------------------------------
// Chemins
// ---------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Path {
    pts: Vec<Vec2>,
    cum: Vec<f32>,
}

impl Path {
    pub fn new(pts: Vec<Vec2>) -> Path {
        let mut cum = Vec::with_capacity(pts.len());
        let mut acc = 0.0;
        for i in 0..pts.len() {
            if i > 0 {
                acc += pts[i].distance(pts[i - 1]);
            }
            cum.push(acc);
        }
        Path { pts, cum }
    }

    pub fn len(&self) -> f32 {
        *self.cum.last().unwrap_or(&0.0)
    }

    /// Position et tangente unitaire à l'abscisse `s`.
    pub fn at(&self, s: f32) -> (Vec2, Vec2) {
        if self.pts.len() < 2 {
            return (self.pts.first().copied().unwrap_or(Vec2::ZERO), vec2(0.0, -1.0));
        }
        let s = s.clamp(0.0, self.len());
        let i = match self.cum.binary_search_by(|c| c.partial_cmp(&s).unwrap()) {
            Ok(i) => i.min(self.pts.len() - 2),
            Err(i) => (i.max(1) - 1).min(self.pts.len() - 2),
        };
        let seg = self.cum[i + 1] - self.cum[i];
        let t = if seg > 1e-4 { (s - self.cum[i]) / seg } else { 0.0 };
        let d = self.pts[i + 1] - self.pts[i];
        let tan = if d.length() > 1e-4 { d.normalize() } else { vec2(0.0, -1.0) };
        (self.pts[i] + d * t, tan)
    }
}

/// Arrondit chaque angle d'une ligne brisée par un congé (courbe de Bézier quadratique) de rayon au plus
/// `r`, pour que les virages restent sur la route (contrairement à un lissage global qui coupe les coins).
fn fillet(pts: &[Vec2], r: f32, samples: usize) -> Vec<Vec2> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut out = vec![pts[0]];
    for i in 1..pts.len() - 1 {
        let (a, p, b) = (pts[i - 1], pts[i], pts[i + 1]);
        let (da, db) = (a.distance(p), b.distance(p));
        if da < 1e-3 || db < 1e-3 {
            continue;
        }
        let a2 = p + (a - p) / da * r.min(da * 0.5);
        let b2 = p + (b - p) / db * r.min(db * 0.5);
        for k in 0..=samples {
            let t = k as f32 / samples as f32;
            let q = a2 * (1.0 - t) * (1.0 - t) + p * 2.0 * t * (1.0 - t) + b2 * t * t;
            out.push(q);
        }
    }
    out.push(*pts.last().unwrap());
    out.dedup_by(|a, b| a.distance(*b) < 0.01);
    out
}

// ---------------------------------------------------------------------------------------------------
// Disposition
// ---------------------------------------------------------------------------------------------------

pub const CROWD_TOP: f32 = 92.0;
pub const CROWD_BOTTOM: f32 = 528.0;
pub const BAY_W: f32 = 90.0;
pub const BAY_H: f32 = 122.0;
const PERSON_STEP: f32 = 9.0;
/// Écart supplémentaire entre deux séries de couleurs dans la file.
const RUN_GAP: f32 = 5.0;
/// Écart supplémentaire entre deux groupes de même couleur.
const GROUP_GAP: f32 = 3.5;

/// Nombre de séries de couleurs (changements de couleur + 1) d'une file.
fn color_runs(queue: &[u8]) -> usize {
    if queue.is_empty() {
        0
    } else {
        1 + queue.windows(2).filter(|w| w[0] != w[1]).count()
    }
}
const ROAD: f32 = 26.0;

pub struct Layout {
    pub crowd_bottom: f32,
    pub bay_y: f32,
    pub lot: Rect,
    pub cell: f32,
    pub ring: Rect,
    pub bays: Vec<Rect>,
    pub crowd: Path,
}

impl Layout {
    pub fn new(level: &LevelDef) -> Layout {
        // La foule ne prend que les rangées dont elle a besoin ; le parking récupère le reste.
        let extra = ((color_runs(&level.queue) as f32 * RUN_GAP + level.groups.len() as f32 * GROUP_GAP) / PERSON_STEP).ceil() as usize;
        let rows = crowd_rows(level.queue.len() + extra);
        let crowd_bottom = crowd_bottom(rows);
        let bay_y = crowd_bottom + 24.0;
        let zone_top = bay_y + BAY_H + 58.0;
        let zone = Rect::new(44.0, zone_top, 632.0, LOT_BOTTOM - zone_top);
        let cell = (zone.w / level.w as f32).min(zone.h / level.h as f32).min(86.0);
        let (lw, lh) = (cell * level.w as f32, cell * level.h as f32);
        let lot = Rect::new(V_W * 0.5 - lw * 0.5, zone.y + (zone.h - lh) * 0.5, lw, lh);
        let ring = Rect::new(lot.x - ROAD, lot.y - ROAD, lot.w + 2.0 * ROAD, lot.h + 2.0 * ROAD);
        let n = (level.slots + level.locked) as usize;
        let gap = 8.0;
        let total = n as f32 * BAY_W + (n.max(1) - 1) as f32 * gap;
        let x0 = V_W * 0.5 - total * 0.5;
        let bays = (0..n).map(|i| Rect::new(x0 + i as f32 * (BAY_W + gap), bay_y, BAY_W, BAY_H)).collect();
        Layout { crowd_bottom, bay_y, lot, cell, ring, bays, crowd: crowd_path(rows) }
    }

    pub fn cell_center(&self, (x, y): (i32, i32)) -> Vec2 {
        vec2(self.lot.x + (x as f32 + 0.5) * self.cell, self.lot.y + (y as f32 + 0.5) * self.cell)
    }

    /// Centre d'un véhicule du parking (tête en `(x, y)`).
    pub fn vehicle_center(&self, x: i32, y: i32, dir: Dir, cells: i32) -> Vec2 {
        let (dx, dy) = dir.delta();
        self.cell_center((x, y)) - vec2(dx as f32, dy as f32) * self.cell * (cells - 1) as f32 * 0.5
    }

    pub fn lot_dims(&self, cells: i32) -> (f32, f32) {
        (self.cell * cells as f32 - self.cell * 0.16, self.cell * 0.7)
    }

    pub fn bay_center(&self, slot: usize) -> Vec2 {
        let b = self.bays[slot];
        vec2(b.x + b.w * 0.5, b.y + b.h * 0.5 - 6.0)
    }

    pub fn cell_at(&self, p: Vec2) -> Option<(i32, i32)> {
        if !self.lot.contains(p) {
            return None;
        }
        Some((((p.x - self.lot.x) / self.cell) as i32, ((p.y - self.lot.y) / self.cell) as i32))
    }

    /// Route d'un véhicule qui sort du parking : jusqu'au périphérique, autour, puis vers sa place.
    pub fn exit_route(&self, from: Vec2, dir: Dir, slot: usize) -> Path {
        let r = self.ring;
        let e = match dir {
            Dir::Up => vec2(from.x, r.y),
            Dir::Down => vec2(from.x, r.y + r.h),
            Dir::Left => vec2(r.x, from.y),
            Dir::Right => vec2(r.x + r.w, from.y),
        };
        let bay = self.bay_center(slot);
        let t = vec2(bay.x.clamp(r.x, r.x + r.w), r.y);
        let per = 2.0 * (r.w + r.h);
        let param = |p: Vec2| -> f32 {
            if (p.y - r.y).abs() < 0.5 {
                p.x - r.x
            } else if (p.x - (r.x + r.w)).abs() < 0.5 {
                r.w + (p.y - r.y)
            } else if (p.y - (r.y + r.h)).abs() < 0.5 {
                r.w + r.h + (r.x + r.w - p.x)
            } else {
                2.0 * r.w + r.h + (r.y + r.h - p.y)
            }
        };
        let corners = [(r.w, vec2(r.x + r.w, r.y)), (r.w + r.h, vec2(r.x + r.w, r.y + r.h)), (2.0 * r.w + r.h, vec2(r.x, r.y + r.h)), (per, vec2(r.x, r.y))];
        let se = param(e);
        let st = param(t);
        let cw = (st - se).rem_euclid(per);
        let mut pts = vec![from, e];
        if cw <= per - cw {
            // Sens horaire : coins rencontrés entre se et se+cw.
            let mut list: Vec<(f32, Vec2)> = Vec::new();
            for &(cp, c) in &corners {
                for k in [0.0, per] {
                    let d = cp + k - se;
                    if d > 0.5 && d < cw - 0.5 {
                        list.push((d, c));
                    }
                }
            }
            list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            pts.extend(list.into_iter().map(|x| x.1));
        } else {
            let ccw = per - cw;
            let mut list: Vec<(f32, Vec2)> = Vec::new();
            for &(cp, c) in &corners {
                for k in [0.0, per] {
                    let d = se - (cp - per + k);
                    let d = d.rem_euclid(per);
                    if d > 0.5 && d < ccw - 0.5 {
                        list.push((d, c));
                    }
                }
            }
            list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            list.dedup_by(|a, b| a.1.distance(b.1) < 1.0);
            pts.extend(list.into_iter().map(|x| x.1));
        }
        pts.push(t);
        pts.push(vec2(bay.x, (t.y + bay.y) * 0.5));
        pts.push(bay);
        pts.dedup_by(|a, b| a.distance(*b) < 1.0);
        Path::new(fillet(&pts, 24.0, 8))
    }
}

const CROWD_GAP: f32 = 46.0;
const CROWD_XL: f32 = 54.0;
const CROWD_XR: f32 = 666.0;
/// Bas de la zone du parking (au-dessus de la barre des bonus).
const LOT_BOTTOM: f32 = 1122.0;

/// Rangées de foule pour `people` passagers, avec une rangée de marge (entre 4 et 9).
fn crowd_rows(people: usize) -> i32 {
    let need = people as f32 * PERSON_STEP;
    let first = V_W * 0.5 - CROWD_XL;
    let per = (CROWD_XR - CROWD_XL) + std::f32::consts::PI * CROWD_GAP * 0.5;
    let rows = if need <= first { 1 } else { 1 + ((need - first) / per).ceil() as i32 };
    (rows + 1).clamp(4, 9)
}

fn crowd_front_y(rows: i32) -> f32 {
    CROWD_TOP + 42.0 + (rows - 1) as f32 * CROWD_GAP
}

/// Bas de la place piétonne pour `rows` rangées.
fn crowd_bottom(rows: i32) -> f32 {
    crowd_front_y(rows) + 26.0
}

/// Le chemin en serpentin de la foule ; l'abscisse 0 est la tête de file, juste au-dessus des places.
fn crowd_path(rows: i32) -> Path {
    let (xl, xr) = (CROWD_XL, CROWD_XR);
    let y0 = crowd_front_y(rows);
    let gap = CROWD_GAP;
    let mut pts = vec![vec2(V_W * 0.5, y0)];
    let mut going_left = true;
    for r in 0..rows {
        let y = y0 - r as f32 * gap;
        let end = if going_left { xl } else { xr };
        pts.push(vec2(end, y));
        if r + 1 < rows {
            // Demi-tour
            let c = vec2(end, y - gap * 0.5);
            for k in 1..8 {
                let a = std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / 8.0;
                let a = if going_left { a } else { std::f32::consts::PI - a };
                pts.push(c + vec2(a.cos(), a.sin()) * gap * 0.5);
            }
        }
        going_left = !going_left;
    }
    Path::new(pts)
}

// ---------------------------------------------------------------------------------------------------
// Visuels
// ---------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Mode {
    Hidden,
    Lot,
    Spawning { t: f32, from: Vec2 },
    Bump { t: f32, dist: f32 },
    Wiggle { t: f32 },
    Driving { path: Path, s: f32, v: f32, slot: usize, from_dims: (f32, f32) },
    /// Porté par la grue jusqu'à sa place.
    Lifted { t: f32, from: Vec2, from_angle: f32, slot: usize, from_dims: (f32, f32) },
    Parked { slot: usize },
    Leaving { t: f32, from: Vec2, slot: usize },
    Gone,
}

#[derive(Clone, Debug)]
struct VCar {
    pos: Vec2,
    angle: f32,
    dims: (f32, f32),
    scale: f32,
    alpha: f32,
    mode: Mode,
    shake: f32,
    shake_dir: Vec2,
    pulse: f32,
    landed: u32,
    leave_delay: f32,
}

struct Hop {
    from: Vec2,
    vehicle: usize,
    color: u8,
    t: f32,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max: f32,
    color: Color,
    size: f32,
    rot: f32,
    spin: f32,
    confetti: bool,
    /// Forme d'un confetti : 0 rectangle, 1 étoile, 2 cœur, 3 étincelle (feu d'artifice).
    shape: u8,
}

/// Entrées de l'écran de jeu : position, appui, relâchement, bouton tenu.
#[derive(Clone, Copy, Debug)]
pub struct PlayInput {
    pub pos: Vec2,
    pub pressed: bool,
    pub released: bool,
    pub down: bool,
}

/// Véhicule tenu sous le doigt (aperçu de son trajet, joué au relâchement).
#[derive(Clone, Copy, Debug)]
struct Hold {
    id: usize,
    t: f32,
}

/// Durée d'appui avant d'afficher l'aperçu.
const PREVIEW_DELAY: f32 = 0.15;
/// Un appui plus court sur la tête de file (ou le banc) l'assoit ; plus long, il repère sa couleur.
const SIT_TAP: f32 = 0.3;
/// Le banc, par rapport à la tête de file (à sa droite, après sa bulle).
const BENCH_OFFSET: Vec2 = vec2(132.0, 6.0);

/// Une personne qui va s'asseoir sur le banc.
struct SitHop {
    from: Vec2,
    color: u8,
    t: f32,
}

/// Plus aucun coup à jouer : une fois tous les voyageurs montés, la partie est gagnée.
fn victoire_acquise(st: &GameState) -> bool {
    let mut st = st.clone();
    st.board_all();
    st.is_won()
}

/// Compte dans la sauvegarde une victoire quittée avant son écran, comme la fin de partie de `Play::update`. Faux si ce
/// genre de partie ne se compte pas (tutoriel, démonstration).
fn compter_victoire(save: &mut SaveData, kind: PlayKind, stars: u8, aids: u8, code: &str) -> bool {
    match kind {
        PlayKind::Campaign(i) => {
            save.campaign_won(i, stars);
        }
        PlayKind::Endless(n) if n > 0 => {
            save.endless_won(n, stars);
        }
        PlayKind::Defi(day) => {
            save.defi_won(day, stars, aids, code);
        }
        _ => return false,
    }
    save.record_win();
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayKind {
    Campaign(usize),
    Endless(u32),
    /// Écran du tutoriel (`bouchon::campaign::tutorial_levels`), joué à part des campagnes.
    Tutorial(usize),
    /// Défi du jour n° `day` (v0.7).
    Defi(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayAction {
    None,
    Home,
    /// Niveau suivant (campagne) ou suivant (infini).
    Next,
    Retry,
    /// Passer le tutoriel.
    Skip,
}

/// Bonus, dans l'ordre de `SaveData::boosters` (et de leur déblocage).
const B_UNDO: usize = 0;
const B_SLOT: usize = 1;
const B_MAGNET: usize = 2;
const B_CRANE: usize = 3;
const B_SHUFFLE: usize = 4;

// Les réponses de Guillaume sur les aides de la v0.6 (`docs/idees/aides_v06.md`, §6) : chacune se règle ici.
/// Mélanger : la permutation choisie par le jeu et montrée avant de valider ; sinon, tirée au hasard et
/// appliquée tout de suite.
const SHUFFLE_CHOSEN: bool = true;
/// Étoiles au plus quand l'indice du siège perdu a été pris (2 : comme Annuler).
const HINT_MAX_STARS: u8 = 2;
/// L'indice du siège perdu est proposé en Expert.
const HINT_IN_EXPERT: bool = true;
/// Budget du solveur pour vérifier un mélange (`shuffle_choice`).
const SHUFFLE_BUDGET: usize = 100_000;
/// Durée de l'avertissement du siège perdu : un second toucher dans ce délai joue le coup.
const WARN_TIME: f32 = 6.0;
/// Durée du transport par la grue.
const LIFT_TIME: f32 = 0.85;

/// Un coup que l'indice peut retenir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pending {
    Tap(usize),
    Crane(usize),
    Sit,
}

/// L'indice retient un coup qui ferait perdre un siège : le coup, le véhicule qui ne partirait jamais,
/// le nombre de sièges perdus, et depuis quand.
#[derive(Clone, Copy, Debug)]
struct Warn {
    mv: Pending,
    victim: usize,
    seats: u32,
    t: f32,
}

pub struct Play {
    pub level: LevelDef,
    pub kind: PlayKind,
    st: GameState,
    lay: Layout,
    cars: Vec<VCar>,
    garage_shake: Vec<f32>,
    hops: Vec<Hop>,
    parts: Vec<Particle>,
    undo: Vec<GameState>,
    queue_shift: f32,
    board_timer: f32,
    time: f32,
    outcome: Option<Outcome>,
    settle: f32,
    outcome_t: f32,
    pub fails: u32,
    banner: Option<(String, f32)>,
    hint_seq: Vec<Move>,
    hint_i: usize,
    /// Premier temps du coup de pouce : le véhicule qu'il faudra atteindre.
    hint_goal: Option<usize>,
    /// Départs en cascade : nombre, temps depuis le dernier, et pastille « ×n » à afficher.
    combo: (u32, f32),
    combo_pop: Option<(u32, f32, Vec2)>,
    tutorial: bool,
    slot_flash: f32,
    unlock_flash: Vec<f32>,
    /// Ce que la victoire a rapporté (bonus débloqué ou gagné).
    gift: WinGift,
    /// Carte de présentation d'un bonus tout juste débloqué, et depuis quand elle est affichée.
    intro_card: Option<usize>,
    card_t: f32,
    /// Halo sur un bouton de bonus qu'on vient de présenter.
    booster_pulse: [f32; BOOSTERS],
    /// Plus grand nombre de places occupées en même temps, mesuré comme le solveur (embarquements
    /// en attente faits d'abord) : sert à la 3e étoile.
    peak: usize,
    /// + Place ou Aimant a servi : plus que 1 étoile possible.
    boosted: bool,
    /// Annuler (ou « Reprendre là ») a servi : plus que 2 étoiles possibles.
    undone: bool,
    /// Étoiles obtenues, et nouvelles étoiles gagnées (à la victoire).
    stars: u8,
    star_gain: u32,
    skill: Skill,
    /// Après une défaite : indice, dans l'historique d'Annuler, du dernier état encore gagnable.
    no_return: Option<usize>,
    hold: Option<Hold>,
    /// Barrières : secousse quand un véhicule la cogne, état ouvert au dernier coup d'œil, et temps
    /// depuis l'ouverture (animation de la barre qui se lève).
    barrier_shake: Vec<f32>,
    barrier_was_open: Vec<bool>,
    barrier_open_t: Vec<f32>,
    /// Appui long sur une personne ou un véhicule garé : sa couleur, et depuis quand.
    focus: Option<(u8, f32)>,
    /// Alerte de danger : au plus une place libre alors que des véhicules attendent encore (voir `danger_now`).
    danger: bool,
    /// Depuis quand l'alerte est allumée (le panneau apparaît en douceur).
    danger_t: f32,
    /// Banc : la personne qui s'y assoit, secousse quand on ne peut pas s'asseoir, et appui en cours
    /// sur la tête de file (depuis quand).
    sit_hop: Option<SitHop>,
    bench_shake: f32,
    head_press: Option<f32>,
    /// Grue : on attend le véhicule à soulever (le bouton a été touché, rien n'est encore pris).
    crane_mode: bool,
    /// Mélanger : le mélange montré, en attente de validation (nouvelles couleurs).
    shuffle_preview: Option<Vec<(usize, u8)>>,
    /// Indice du siège perdu : pris pour cette partie, carte de présentation ouverte (depuis quand),
    /// halo sur l'ampoule, et le coup retenu.
    hint_taken: bool,
    hint_card: Option<f32>,
    hint_pulse: f32,
    warn: Option<Warn>,
    /// Bonus qui sauvent la partie perdue, calculés une fois au moment de la défaite.
    rescue_ok: [bool; BOOSTERS],
    /// Défi du jour : un essai est en cours (il a compté à son premier coup ; une défaite le termine).
    attempt_open: bool,
    /// Défi du jour : cette victoire est la première du jour, au premier essai.
    defi_first: bool,
    /// Défi du jour : le texte de partage montré (et copié).
    share: Option<SharePanel>,
}

impl Play {
    pub fn new(level: LevelDef, kind: PlayKind, skill: Skill, fails: u32, ctx: &mut Ctx) -> Play {
        let st = GameState::new(&level);
        let lay = Layout::new(&level);
        let n_slots = st.slots.len();
        let mut p = Play {
            garage_shake: vec![0.0; st.garages.len()],
            cars: Vec::new(),
            level,
            kind,
            st,
            lay,
            hops: Vec::new(),
            parts: Vec::new(),
            undo: Vec::new(),
            queue_shift: 0.0,
            board_timer: 0.0,
            time: 0.0,
            outcome: None,
            settle: 0.0,
            outcome_t: 0.0,
            fails,
            banner: None,
            hint_seq: Vec::new(),
            hint_i: 0,
            hint_goal: None,
            combo: (0, 99.0),
            combo_pop: None,
            tutorial: false,
            slot_flash: 0.0,
            unlock_flash: vec![0.0; n_slots],
            gift: WinGift::None,
            intro_card: None,
            card_t: 0.0,
            booster_pulse: [0.0; BOOSTERS],
            peak: 0,
            boosted: false,
            undone: false,
            stars: 0,
            star_gain: 0,
            skill,
            no_return: None,
            hold: None,
            barrier_shake: Vec::new(),
            barrier_was_open: Vec::new(),
            barrier_open_t: Vec::new(),
            focus: None,
            danger: false,
            danger_t: 0.0,
            sit_hop: None,
            bench_shake: 0.0,
            head_press: None,
            crane_mode: false,
            shuffle_preview: None,
            hint_taken: false,
            hint_card: None,
            hint_pulse: 0.0,
            warn: None,
            rescue_ok: [false; BOOSTERS],
            attempt_open: false,
            defi_first: false,
            share: None,
        };
        let bs = p.st.barrier_states();
        p.barrier_shake = vec![0.0; bs.len()];
        p.barrier_was_open = bs.iter().map(|b| b.open).collect();
        p.barrier_open_t = bs.iter().map(|b| if b.open { 9.0 } else { 0.0 }).collect();
        p.sync_visuals();
        ctx.music.level_start();
        p.intro_hints(ctx);
        p.mechanic_hints(ctx);
        p.booster_intro(ctx);
        // L'ampoule de l'indice (v0.6) brille la première fois qu'elle apparaît.
        if p.hint_offered() && !ctx.save.seen("hint") {
            ctx.save.mark_seen("hint");
            ctx.save.store();
            p.hint_pulse = 4.0;
        }
        // Coup de pouce gradué : d'abord le véhicule à atteindre, puis le premier coup, puis trois
        // coups (Expert : les deux premiers temps seulement).
        let threshold = [2, 3, 4, 5][skill.index()];
        if fails >= threshold {
            let max_stage = if skill == Skill::Expert { 1 } else { 2 };
            let stage = (fails - threshold).min(max_stage);
            p.compute_hint(stage);
            let text = match stage {
                0 if p.hint_goal.is_some() => Some(T::HintGoal),
                1 if p.hint_seq.first() == Some(&Move::Sit) => Some(T::HintSit),
                1 if !p.hint_seq.is_empty() => Some(T::HintFirst),
                _ if !p.hint_seq.is_empty() => Some(T::HintHelp),
                _ => None,
            };
            if let Some(t) = text {
                p.banner = Some((tr(ctx.lang, t).into(), 6.0));
            }
        }
        p
    }

    fn intro_hints(&mut self, ctx: &mut Ctx) {
        if let PlayKind::Tutorial(k) = self.kind {
            let (text, life) = match k {
                0 => (T::Tuto1, 1e9),
                1 => (T::Tuto2, 12.0),
                _ => (T::Tuto3, 14.0),
            };
            self.tutorial = k == 0;
            self.banner = Some((tr(ctx.lang, text).into(), life));
            return;
        }
        if let PlayKind::Defi(day) = self.kind {
            if ctx.save.defi_day(day).is_some_and(|d| d.won()) {
                self.banner = Some((tr(ctx.lang, T::DefiPractice).into(), 5.0));
            }
            return;
        }
        let PlayKind::Campaign(_) = self.kind else { return };
        if !ctx.save.seen("stars") {
            ctx.save.mark_seen("stars");
            ctx.save.store();
            self.banner = Some((tr(ctx.lang, T::StarsHint).into(), 9.0));
            return;
        }
        let has_long = self.level.vehicles.iter().any(|v| v.kind > 0);
        let checks: [(&str, bool, &str); 3] = [
            ("garage", !self.level.garages.is_empty(), tr(ctx.lang, T::HintGarage)),
            ("locked", self.level.locked > 0, tr(ctx.lang, T::HintLocked)),
            ("long", has_long, tr(ctx.lang, T::HintLong)),
        ];
        for (key, present, text) in checks {
            if present && !ctx.save.seen(key) {
                ctx.save.mark_seen(key);
                ctx.save.store();
                self.banner = Some((text.into(), 8.0));
                return;
            }
        }
    }

    /// Présente les groupes, les barrières et le banc : toujours aux niveaux 41, 46 et 61 de la
    /// campagne, sinon au premier niveau qui les montre (mode infini). Au niveau 41, le véhicule à
    /// prendre en premier brille.
    fn mechanic_hints(&mut self, ctx: &mut Ctx) {
        let intro = match self.kind {
            PlayKind::Campaign(i) if i + 1 == bouchon::campaign::GROUPS_INTRO => Some("groups"),
            PlayKind::Campaign(i) if i + 1 == bouchon::campaign::BARRIERS_INTRO => Some("barriers"),
            PlayKind::Campaign(i) if i + 1 == bouchon::campaign::BENCH_INTRO => Some("bench"),
            _ => None,
        };
        let checks = [
            ("bench", self.st.has_bench, T::BenchIntro),
            ("groups", self.st.is_grouped(), T::GroupsIntro),
            ("barriers", !self.level.barriers.is_empty(), T::BarriersIntro),
        ];
        for (key, present, text) in checks {
            if present && (intro == Some(key) || !ctx.save.seen(key)) {
                ctx.save.mark_seen(key);
                ctx.save.store();
                self.banner = Some((tr(ctx.lang, text).into(), if key == "bench" { 14.0 } else { 10.0 }));
                if key == "groups" && intro == Some(key) {
                    // Le plus grand véhicule libre de la couleur de tête.
                    let head = self.st.head_color();
                    let pick = self.st.exitable().into_iter().filter(|&v| Some(self.st.vehicles[v].color) == head).max_by_key(|&v| self.st.vehicles[v].kind.capacity());
                    if let Some(v) = pick {
                        self.hint_seq = vec![Move::Tap(v)];
                        self.hint_i = 0;
                    }
                }
                return;
            }
        }
    }

    /// Présente, une seule fois, chaque bonus débloqué (pas pendant le tutoriel), au début du niveau qui
    /// suit son déblocage.
    fn booster_intro(&mut self, ctx: &mut Ctx) {
        // Pas dans le défi, où la plupart des bonus ne servent pas : la carte viendra au niveau suivant.
        if self.in_tutorial() || self.is_defi() {
            return;
        }
        for b in 0..BOOSTERS {
            let key = BOOSTER_KEYS[b];
            if ctx.save.booster_unlocked(b) && !ctx.save.seen(key) {
                ctx.save.mark_seen(key);
                ctx.save.store();
                self.intro_card = Some(b);
                self.card_t = 0.0;
                return;
            }
        }
    }

    fn compute_hint(&mut self, stage: u32) {
        if let Solve::Solved(mut seq) = solve_state(&self.st, 300_000) {
            if stage == 0 {
                // Le premier véhicule de la couleur de tête que la solution fait sortir.
                let head = self.st.head_color();
                let taps: Vec<usize> = seq.iter().filter_map(|m| m.vehicle()).collect();
                self.hint_goal = taps.iter().copied().find(|&v| Some(self.st.vehicles[v].color) == head).or(taps.first().copied());
                return;
            }
            seq.truncate(if stage == 1 { 1 } else { 3 });
            self.hint_seq = seq;
            self.hint_i = 0;
        }
    }

    /// Recrée les visuels à partir de l'état logique (début de partie, annulation).
    fn sync_visuals(&mut self) {
        self.cars = self
            .st
            .vehicles
            .iter()
            .map(|v| {
                let cells = v.kind.len();
                let (pos, dims, mode) = match v.state {
                    VState::InGarage => (self.lay.vehicle_center(v.x, v.y, v.dir, cells), self.lay.lot_dims(cells), Mode::Hidden),
                    VState::Lot => (self.lay.vehicle_center(v.x, v.y, v.dir, cells), self.lay.lot_dims(cells), Mode::Lot),
                    VState::Slot(s) => (self.lay.bay_center(s), slot_dims(cells), Mode::Parked { slot: s }),
                    VState::Gone => (Vec2::ZERO, (0.0, 0.0), Mode::Gone),
                };
                let angle = if matches!(v.state, VState::Slot(_)) { 0.0 } else { v.dir.angle() };
                VCar { pos, angle, dims, scale: 1.0, alpha: 1.0, mode, shake: 0.0, shake_dir: Vec2::ZERO, pulse: 0.0, landed: v.filled, leave_delay: 0.0 }
            })
            .collect();
        self.hops.clear();
        self.queue_shift = 0.0;
        self.sit_hop = None;
    }

    fn settled(&self) -> bool {
        self.hops.is_empty()
            && self.sit_hop.is_none()
            && self.cars.iter().all(|c| matches!(c.mode, Mode::Hidden | Mode::Lot | Mode::Parked { .. } | Mode::Gone | Mode::Bump { .. } | Mode::Wiggle { .. }))
    }

    // -----------------------------------------------------------------------------------------------
    // Mise à jour
    // -----------------------------------------------------------------------------------------------

    pub fn update(&mut self, ctx: &mut Ctx, input: PlayInput) -> PlayAction {
        let dt = get_frame_time().min(1.0 / 20.0);
        self.time += dt;
        let mouse = if input.pressed { Some(input.pos) } else { None };
        // Le conseil du niveau attend que la carte d'un nouveau bonus soit fermée.
        if self.intro_card.is_some() {
            self.card_t += dt;
        } else if let Some((_, t)) = &mut self.banner {
            *t -= dt;
            if *t <= 0.0 {
                self.banner = None;
            }
        }
        for p in &mut self.booster_pulse {
            *p = (*p - dt).max(0.0);
        }
        self.hint_pulse = (self.hint_pulse - dt).max(0.0);
        if let Some(p) = &mut self.share {
            p.update(dt);
        }
        if let Some(t) = &mut self.hint_card {
            *t += dt;
        }
        if let Some(w) = &mut self.warn {
            w.t += dt;
            if w.t > WARN_TIME {
                self.warn = None;
            }
        }
        for s in &mut self.barrier_shake {
            *s = (*s - dt).max(0.0);
        }
        self.bench_shake = (self.bench_shake - dt).max(0.0);
        for (i, b) in self.st.barrier_states().iter().enumerate() {
            if b.open && !self.barrier_was_open[i] {
                // La barrière se lève : « clac » et petit nuage.
                self.barrier_open_t[i] = 0.0;
                ctx.audio.play(Sfx::Unlock);
                let c = self.lay.cell_center((b.x, b.y));
                for _ in 0..14 {
                    self.puff(c, rgb(255, 255, 255));
                }
            } else if !b.open {
                self.barrier_open_t[i] = 0.0;
            }
            self.barrier_was_open[i] = b.open;
            if b.open {
                self.barrier_open_t[i] += dt;
            }
        }
        self.slot_flash = (self.slot_flash - dt).max(0.0);
        for f in &mut self.unlock_flash {
            *f = (*f - dt).max(0.0);
        }
        for g in &mut self.garage_shake {
            *g = (*g - dt).max(0.0);
        }

        // Entrées
        if let Some(m) = mouse {
            if let Some(a) = self.click(ctx, m) {
                return a;
            }
        }
        // Tête de file tenue : un appui court l'assoit sur le banc (un appui long repère sa couleur).
        if let Some(t) = &mut self.head_press {
            if !input.pressed {
                *t += dt;
            }
            let t = *t;
            if input.released || !input.down {
                self.head_press = None;
                if input.released && t < SIT_TAP && self.head_hit(input.pos) {
                    self.focus = None;
                    self.sit(ctx);
                }
            }
        }
        // Couleur tenue (appui long sur la file ou sur une place)
        if let Some((_, t)) = &mut self.focus {
            if input.down {
                *t += dt;
            } else {
                self.focus = None;
            }
        }
        // Véhicule tenu : aperçu, puis coup au relâchement s'il est relâché sur lui.
        if let Some(h) = &mut self.hold {
            if !input.pressed {
                h.t += dt;
            }
            let id = h.id;
            if input.released || !input.down {
                self.hold = None;
                if input.released && self.vehicle_at(input.pos) == Some(id) && self.outcome.is_none() && self.intro_card.is_none() {
                    self.tap(ctx, id);
                }
            }
        }

        // Réglage « Rapide » : les animations vont presque deux fois plus vite.
        let adt = if ctx.save.fast { dt * 1.8 } else { dt };
        self.update_cars(ctx, adt);
        self.update_boarding(ctx, adt);
        self.update_particles(adt);
        self.danger = self.danger_now();
        self.danger_t = if self.danger { self.danger_t + dt } else { 0.0 };
        self.combo.1 += dt;
        if let Some(c) = &mut self.combo_pop {
            c.1 += dt;
            if c.1 > 1.1 {
                self.combo_pop = None;
            }
        }

        // Fin de partie
        if self.outcome.is_none() {
            // Pas de défaite pendant que la Grue attend son véhicule ou qu'un mélange attend d'être validé.
            let waiting = self.crane_mode || self.shuffle_preview.is_some();
            let done = self.st.is_won() || (self.st.is_stuck() && !waiting);
            if done && self.settled() && self.cars.iter().all(|c| !matches!(c.mode, Mode::Leaving { .. })) {
                self.settle += dt;
                if self.settle > 0.35 {
                    if self.st.is_won() {
                        self.outcome = Some(Outcome::Won);
                        ctx.audio.play(Sfx::Win);
                        // La victoire est enregistrée tout de suite, quel que soit le bouton touché ensuite.
                        // Le tutoriel ne compte pas : ni étoiles, ni victoire.
                        self.stars = self.potential_stars();
                        self.star_gain = match self.kind {
                            PlayKind::Campaign(i) => ctx.save.campaign_won(i, self.stars),
                            PlayKind::Endless(n) if n > 0 => ctx.save.endless_won(n, self.stars),
                            PlayKind::Endless(_) | PlayKind::Tutorial(_) => 0,
                            PlayKind::Defi(day) => {
                                let (gain, first) = ctx.save.defi_won(day, self.stars, self.aids(), &bouchon::defi::code(&self.level));
                                self.defi_first = first && ctx.save.defi_day(day).is_some_and(|d| d.first_try());
                                gain
                            }
                        };
                        if !matches!(self.kind, PlayKind::Endless(0) | PlayKind::Tutorial(_)) {
                            self.gift = ctx.save.record_win();
                        }
                        ctx.save.store();
                        self.win_effect();
                        ctx.save.buzz(90);
                    } else {
                        self.outcome = Some(Outcome::Lost);
                        // Défi : la défaite termine l'essai ; « Reprendre là » ou un bonus en commencent un autre.
                        self.attempt_open = false;
                        self.no_return = self.find_no_return();
                        self.rescue_ok = self.compute_rescue();
                        self.warn = None;
                        ctx.audio.play(Sfx::Lose);
                        ctx.save.buzz(60);
                    }
                    self.outcome_t = 0.0;
                }
            } else {
                self.settle = 0.0;
            }
        } else {
            self.outcome_t += dt;
            // Tutoriel gagné : l'écran suivant vient seul.
            if self.in_tutorial() && self.outcome == Some(Outcome::Won) && self.outcome_t > 1.6 {
                return PlayAction::Next;
            }
        }
        PlayAction::None
    }

    /// À appeler quand le joueur quitte la partie ou la recommence. Entre le dernier coup et l'écran « Bravo », les
    /// derniers voyageurs montent encore : la victoire est acquise, mais `update` ne l'a pas enregistrée. On le fait ici.
    /// Une fois l'écran affiché, c'est déjà fait. Une défaite n'enregistre rien : rien à rattraper.
    pub fn sauver_victoire(&self, ctx: &mut Ctx) {
        if self.outcome.is_none()
            && victoire_acquise(&self.st)
            && compter_victoire(&mut ctx.save, self.kind, self.potential_stars(), self.aids(), &bouchon::defi::code(&self.level))
        {
            ctx.save.store();
        }
    }

    /// Un écran du tutoriel.
    pub fn in_tutorial(&self) -> bool {
        matches!(self.kind, PlayKind::Tutorial(_))
    }

    /// Un défi du jour.
    pub fn is_defi(&self) -> bool {
        matches!(self.kind, PlayKind::Defi(_))
    }
    /// module-retours : comment la partie a fini, pour le contexte de « Donner mon avis » (`src/avis.rs`).
    pub fn fini_avis(&self) -> Option<bool> { self.outcome.map(|o| o == Outcome::Won) } // module-retours : gagnée, perdue, ou pas finie
    pub fn indice_avis(&self) -> bool { self.hint_offered() } // module-retours : l'ampoule occupe déjà la place à gauche de Recommencer
    pub fn grille_avis(&self) -> String { format!("{} coup(s) joué(s) · grille {}", self.undo.len(), bouchon::defi::code(&self.level)) } // module-retours : le code dit si on a retrouvé la même grille
    pub fn issue_avis(&self) -> String { match self.outcome { Some(Outcome::Won) => format!("gagnée, {} étoile(s)", self.stars), Some(Outcome::Lost) => "perdue".to_string(), None => "en cours".to_string() } } // module-retours

    /// Le bonus `b` est-il permis ici ? Dans le défi, seulement ceux de `DEFI_BOOSTERS` (Annuler).
    fn allowed(&self, b: usize) -> bool {
        !self.is_defi() || DEFI_BOOSTERS[b]
    }

    /// Défi du jour : un coup est joué. Au premier coup d'un essai, l'essai compte, et s'écrit tout de suite :
    /// fermer l'appli avant de perdre ne rend pas un essai gratuit.
    fn began(&mut self, ctx: &mut Ctx) {
        if let PlayKind::Defi(day) = self.kind {
            if !self.attempt_open {
                self.attempt_open = true;
                ctx.save.defi_attempt(day);
                ctx.save.store();
            }
        }
    }

    /// Aides de la partie, notées avec le résultat du défi.
    fn aids(&self) -> u8 {
        (self.undone as u8 * AID_UNDO) | (self.hint_taken as u8 * AID_HINT) | (self.boosted as u8 * AID_BOOSTER)
    }

    /// Étoiles encore possibles : 1 après + Place, l'Aimant, la Grue ou Mélanger ; 2 après une annulation
    /// ou si le par a été dépassé ; `HINT_MAX_STARS` au plus après l'indice ; sinon 3.
    fn potential_stars(&self) -> u8 {
        let mut n = if self.boosted {
            1
        } else if self.undone || self.peak > self.level.par_or_open() as usize {
            2
        } else {
            3
        };
        if self.hint_taken {
            n = n.min(HINT_MAX_STARS);
        }
        n
    }

    /// L'indice du siège perdu est proposé : dans les niveaux à groupes (sans groupes, aucun siège ne se
    /// perd), hors du tutoriel, et en Expert si `HINT_IN_EXPERT`.
    fn hint_offered(&self) -> bool {
        !self.in_tutorial() && self.st.is_grouped() && (HINT_IN_EXPERT || self.skill != Skill::Expert) && (DEFI_HINT || !self.is_defi())
    }

    fn click(&mut self, ctx: &mut Ctx, m: Vec2) -> Option<PlayAction> {
        // Le texte de partage du défi : un toucher le ferme.
        if let Some(p) = &self.share {
            if p.t > 0.3 {
                ctx.audio.play(Sfx::Click);
                self.share = None;
            }
            return None;
        }
        // Carte d'un nouveau bonus : seul son bouton répond.
        if let Some(b) = self.intro_card {
            if self.card_t > 0.4 && card_button_rect().contains(m) {
                ctx.audio.play(Sfx::Click);
                self.intro_card = None;
                self.booster_pulse[b] = 3.0;
            }
            return None;
        }
        // Carte de l'indice : « Prendre l'indice » ou « Pas maintenant ».
        if let Some(t) = self.hint_card {
            let (take, later) = hint_buttons();
            if t > 0.4 && take.contains(m) {
                ctx.audio.play(Sfx::Unlock);
                self.hint_card = None;
                self.hint_taken = true;
                self.hint_pulse = 0.0;
                self.banner = Some((tr(ctx.lang, T::HintOn).into(), 4.0));
            } else if t > 0.4 && later.contains(m) {
                ctx.audio.play(Sfx::Click);
                self.hint_card = None;
            }
            return None;
        }
        if crate::avis::bulle_touchee(ctx, self, m) { return None; } // module-retours : la bulle « Donner mon avis » ; la partie ne bouge pas
        // Un avertissement du siège perdu tombe dès qu'on touche autre chose que son coup.
        if let Some(w) = self.warn {
            let same = match w.mv {
                Pending::Tap(id) | Pending::Crane(id) => self.vehicle_at(m) == Some(id),
                Pending::Sit => self.st.has_bench && self.head_hit(m),
            };
            if !same {
                self.warn = None;
            }
        }
        // Boutons du haut
        if home_rect().contains(m) {
            ctx.audio.play(Sfx::Click);
            return Some(PlayAction::Home);
        }
        if self.in_tutorial() && restart_rect().contains(m) {
            ctx.audio.play(Sfx::Click);
            return Some(PlayAction::Skip);
        }
        if restart_rect().contains(m) && self.outcome != Some(Outcome::Won) && !self.st.is_won() {
            ctx.audio.play(Sfx::Click);
            return Some(PlayAction::Retry);
        }
        if self.in_tutorial() && self.outcome == Some(Outcome::Won) {
            return None;
        }
        // Écrans de fin
        if let Some(o) = self.outcome {
            if self.outcome_t < 0.4 {
                return None;
            }
            let (r1, r2, r3) = end_buttons();
            match o {
                Outcome::Won => {
                    if r1.contains(m) {
                        ctx.audio.play(Sfx::Click);
                        // Défi : « Partager » copie le texte et le montre.
                        if let PlayKind::Defi(day) = self.kind {
                            self.share = crate::defi_ui::share_panel(ctx, day, &self.level);
                            return None;
                        }
                        return Some(PlayAction::Next);
                    }
                    if r2.contains(m) {
                        ctx.audio.play(Sfx::Click);
                        return Some(PlayAction::Home);
                    }
                    // Rejouer le niveau (pour une meilleure note), sans coup de pouce.
                    if r3.contains(m) {
                        ctx.audio.play(Sfx::Click);
                        self.fails = 0;
                        return Some(PlayAction::Retry);
                    }
                }
                Outcome::Lost => {
                    let _ = (r1, r2, r3);
                    let (resume, retry, rescue) = lose_buttons();
                    if retry.contains(m) {
                        ctx.audio.play(Sfx::Click);
                        self.fails += 1;
                        return Some(PlayAction::Retry);
                    }
                    if resume.contains(m) && self.no_return.is_some() {
                        self.resume(ctx);
                    }
                    // Continuer avec un bonus. La Grue attend ensuite le véhicule à soulever.
                    if rescue.contains(m) {
                        if let Some(b) = self.rescue_booster(ctx) {
                            if b == B_CRANE {
                                ctx.audio.play(Sfx::Click);
                                self.outcome = None;
                                self.settle = 0.0;
                                self.crane_mode = true;
                                self.banner = Some((tr(ctx.lang, T::CranePick).into(), 1e9));
                            } else if self.use_booster(ctx, b) {
                                self.outcome = None;
                                self.settle = 0.0;
                            }
                        }
                    }
                }
            }
            return None;
        }
        // L'ampoule de l'indice
        if self.hint_offered() && hint_rect().contains(m) {
            self.cancel_modes();
            if self.hint_taken {
                ctx.audio.play(Sfx::Click);
                self.banner = Some((tr(ctx.lang, T::HintOn).into(), 3.0));
            } else {
                ctx.audio.play(Sfx::Click);
                self.hint_card = Some(0.0);
                self.warn = None;
            }
            return None;
        }
        // Bonus (absents du tutoriel)
        for b in 0..BOOSTERS {
            if !self.in_tutorial() && booster_rect(b).contains(m) {
                self.press_booster(ctx, b);
                return None;
            }
        }
        // Grue : on touche le véhicule à soulever ; ailleurs, on renonce.
        if self.crane_mode {
            match self.vehicle_at(m) {
                Some(id) => self.crane_lift(ctx, id),
                None => {
                    ctx.audio.play(Sfx::Click);
                    self.cancel_modes();
                }
            }
            return None;
        }
        // Mélanger : toucher ailleurs que sur le bouton renonce au mélange montré.
        if self.shuffle_preview.is_some() {
            ctx.audio.play(Sfx::Click);
            self.cancel_modes();
            return None;
        }
        // Tête de file ou banc : on tient ; un appui court assoit la tête (voir `update`).
        if self.st.has_bench && self.head_hit(m) {
            self.head_press = Some(0.0);
            if let Some(c) = self.st.head_color() {
                self.focus = Some((c, 0.0));
            }
            return None;
        }
        // File ou places : appui long pour repérer une couleur.
        if let Some(c) = self.color_at(m) {
            self.focus = Some((c, 0.0));
            return None;
        }
        // Parking : on tient le véhicule ; il part au relâchement (voir `update`).
        if let Some(id) = self.vehicle_at(m) {
            self.hold = Some(Hold { id, t: 0.0 });
        }
        None
    }

    /// Décalage le long de l'allée de chaque personne restante : un écart entre deux séries de
    /// couleurs, et un plus petit entre deux groupes.
    fn queue_offsets(&self) -> Vec<f32> {
        let rest = &self.st.queue_order[self.st.head..];
        let mut out = Vec::with_capacity(rest.len());
        let mut g = 0.0;
        for k in 0..rest.len() {
            if k > 0 {
                let (a, b) = (rest[k - 1], rest[k]);
                if self.st.queue[a] != self.st.queue[b] {
                    g += RUN_GAP;
                } else if self.st.group_id[a] != self.st.group_id[b] && self.st.is_grouped() {
                    g += GROUP_GAP;
                }
            }
            out.push(g);
        }
        out
    }

    /// Couleur d'une personne de la file ou d'un véhicule garé sous le doigt.
    fn color_at(&self, m: Vec2) -> Option<u8> {
        for (i, b) in self.lay.bays.iter().enumerate() {
            if b.contains(m) {
                return self.st.slots.get(i).copied().flatten().map(|id| self.st.vehicles[id].color);
            }
        }
        if m.y > self.lay.crowd_bottom || m.y < CROWD_TOP {
            return None;
        }
        let order = &self.st.queue_order[self.st.head..];
        let gaps = self.queue_offsets();
        let mut best = None;
        let mut bd = 20.0f32;
        for k in 0..order.len() {
            let c = self.st.queue[order[k]];
            let s = (k as f32 + self.queue_shift) * PERSON_STEP + gaps[k];
            if s > self.lay.crowd.len() {
                break;
            }
            let d = self.lay.crowd.at(s).0.distance(m);
            if d < bd {
                bd = d;
                best = Some(c);
            }
        }
        best
    }

    /// Position de la tête de file à l'écran.
    fn head_pos(&self) -> Vec2 {
        self.lay.crowd.at(self.queue_shift * PERSON_STEP).0
    }

    /// Centre du banc (à droite de la tête de file, après sa bulle).
    fn bench_pos(&self) -> Vec2 {
        self.lay.crowd.at(0.0).0 + BENCH_OFFSET
    }

    /// Où s'assoit la personne du banc.
    fn bench_seat(&self) -> Vec2 {
        self.bench_pos() + vec2(-14.0, -7.0)
    }

    /// Le doigt est-il sur la tête de file, sa bulle ou le banc ?
    fn head_hit(&self, m: Vec2) -> bool {
        let h = self.head_pos();
        let bubble = Rect::new(h.x + 20.0, h.y - 50.0, 56.0, 48.0);
        let b = self.bench_pos();
        let bench = Rect::new(b.x - 56.0, b.y - 34.0, 112.0, 58.0);
        m.distance(h) < 26.0 || bubble.contains(m) || bench.contains(m)
    }

    /// Assoit la personne de tête sur le banc, ou dit pourquoi ce n'est pas possible.
    fn sit(&mut self, ctx: &mut Ctx) {
        if self.outcome.is_some() || self.intro_card.is_some() {
            return;
        }
        if self.st.can_sit() && self.hold_for_warning(ctx, Pending::Sit) {
            return;
        }
        let before = self.st.clone();
        let from = self.head_pos();
        match self.st.sit() {
            Ok(person) => {
                self.warn = None;
                self.began(ctx);
                self.undo.push(before);
                if self.undo.len() > 60 {
                    self.undo.remove(0);
                }
                self.sit_hop = Some(SitHop { from, color: self.st.queue[person], t: 0.0 });
                self.queue_shift += 1.0;
                ctx.audio.play_vol(Sfx::Spawn, 0.8);
                ctx.save.buzz(15);
                if self.hint_i < self.hint_seq.len() {
                    if self.hint_seq[self.hint_i] == Move::Sit {
                        self.hint_i += 1;
                    } else {
                        self.hint_seq.clear();
                        self.hint_goal = None;
                    }
                }
            }
            Err(why) => {
                self.bench_shake = 0.4;
                ctx.audio.play(Sfx::NoSlot);
                let text = match why {
                    SitRefusal::Taken => Some(T::BenchTaken),
                    SitRefusal::Group => Some(T::BenchGroup),
                    _ => None,
                };
                if let Some(t) = text {
                    self.banner = Some((tr(ctx.lang, t).into(), 2.5));
                }
            }
        }
    }

    /// Véhicule du parking sous le doigt (avec la tolérance de `nearest_vehicle`).
    fn vehicle_at(&self, m: Vec2) -> Option<usize> {
        let c = self.lay.cell_at(m)?;
        if let Cell::Vehicle(id) = self.st.cell(c) {
            Some(id)
        } else {
            self.nearest_vehicle(m)
        }
    }

    /// Aperçu du coup : trajet jusqu'au bord ou jusqu'à l'obstacle, place visée et passagers qui
    /// monteraient tout de suite.
    fn draw_preview(&self, ctx: &Ctx, id: usize) {
        let font = &ctx.fonts.main;
        let v = &self.st.vehicles[id];
        if v.state != VState::Lot {
            return;
        }
        let k = ((self.hold.map_or(0.0, |h| h.t) - PREVIEW_DELAY) / 0.12).clamp(0.0, 1.0);
        let (dx, dy) = v.dir.delta();
        let blocked = self.st.obstacle(id);
        let free = blocked.as_ref().map_or(i32::MAX, |(_, f)| *f);
        let col = if blocked.is_some() { Color::new(0.95, 0.3, 0.25, 0.9 * k) } else { Color::new(0.3, 0.85, 0.4, 0.9 * k) };
        let (mut x, mut y, mut n) = (v.x + dx, v.y + dy, 0);
        while x >= 0 && y >= 0 && x < self.level.w && y < self.level.h && n < free {
            let c = self.lay.cell_center((x, y));
            draw_circle(c.x, c.y, self.lay.cell * 0.1, col);
            x += dx;
            y += dy;
            n += 1;
        }
        let cell = self.lay.cell;
        match blocked {
            Some((Blocker::Vehicle(j), _)) => {
                for c in self.st.vehicles[j].cells() {
                    let p = self.lay.cell_center(c);
                    rrect(p.x - cell * 0.47, p.y - cell * 0.47, cell * 0.94, cell * 0.94, cell * 0.2, Color::new(1.0, 0.3, 0.25, 0.35 * k));
                }
            }
            Some((Blocker::Garage(g), _)) => {
                let p = self.lay.cell_center((self.st.garages[g].x, self.st.garages[g].y));
                draw_circle_lines(p.x, p.y, cell * 0.5, 4.0, Color::new(1.0, 0.3, 0.25, 0.9 * k));
            }
            Some((Blocker::Barrier(b), _)) => {
                if let Some(bs) = self.st.barrier_states().get(b) {
                    let p = self.lay.cell_center((bs.x, bs.y));
                    draw_circle_lines(p.x, p.y, cell * 0.5, 4.0, Color::new(1.0, 0.3, 0.25, 0.9 * k));
                }
            }
            None => {
                // Place visée et passagers qui monteraient tout de suite.
                let mut sim = self.st.clone();
                sim.board_all();
                if let TapResult::Exit { slot, .. } = sim.tap(id) {
                    sim.board_all();
                    let b = self.lay.bays[slot];
                    rrect(b.x + 4.0, b.y + 4.0, b.w - 8.0, b.h - 8.0, 16.0, Color::new(0.3, 0.85, 0.4, 0.3 * k));
                    let n = sim.vehicles[id].filled;
                    if n > 0 {
                        let c = vec2(b.x + b.w * 0.5, b.y - 22.0);
                        rrect(c.x - 30.0, c.y - 17.0, 60.0, 34.0, 17.0, Color::new(0.2, 0.6, 0.3, 0.95 * k));
                        text_c(font, &format!("+{n}"), c.x, c.y, 24.0, Color::new(1.0, 1.0, 1.0, k));
                    }
                } else {
                    // Aucune place libre.
                    for b in self.lay.bays.iter().take(self.st.unlocked) {
                        rrect(b.x + 4.0, b.y + 4.0, b.w - 8.0, b.h - 8.0, 16.0, Color::new(1.0, 0.3, 0.25, 0.25 * k));
                    }
                }
            }
        }
    }

    /// Tolérance : un tap dans une case vide tout près d'un véhicule le sélectionne.
    fn nearest_vehicle(&self, m: Vec2) -> Option<usize> {
        let mut best = None;
        let mut bd = self.lay.cell * 0.55;
        for v in &self.st.vehicles {
            if v.state != VState::Lot {
                continue;
            }
            for c in v.cells() {
                let d = self.lay.cell_center(c).distance(m);
                if d < bd {
                    bd = d;
                    best = Some(v.id);
                }
            }
        }
        best
    }

    fn tap(&mut self, ctx: &mut Ctx, id: usize) {
        // L'indice : un coup qui ferait perdre un siège attend un second toucher.
        if self.hold_for_warning(ctx, Pending::Tap(id)) {
            return;
        }
        let before = self.st.clone();
        match self.st.tap(id) {
            TapResult::Exit { id, slot, spawned } => {
                self.warn = None;
                if self.hint_goal == Some(id) {
                    self.hint_goal = None;
                }
                self.measure_peak(&before, Pending::Tap(id));
                let slot = self.slot_on_screen(id, slot);
                ctx.save.buzz(15);
                self.began(ctx);
                self.undo.push(before);
                if self.undo.len() > 60 {
                    self.undo.remove(0);
                }
                ctx.audio.play(Sfx::Go);
                let v = &self.st.vehicles[id];
                let cells = v.kind.len();
                let car = &mut self.cars[id];
                let path = self.lay.exit_route(car.pos, v.dir, slot);
                car.mode = Mode::Driving { path, s: 0.0, v: 420.0, slot, from_dims: car.dims };
                car.scale = 1.0;
                self.spawn_visuals(ctx, spawned);
                let _ = cells;
                if self.tutorial {
                    self.tutorial = false;
                    self.banner = Some((tr(ctx.lang, T::Tuto1b).into(), 6.0));
                }
                if self.hint_i < self.hint_seq.len() {
                    if self.hint_seq[self.hint_i] == Move::Tap(id) {
                        self.hint_i += 1;
                    } else {
                        self.hint_seq.clear();
                        self.hint_goal = None;
                    }
                }
            }
            TapResult::Blocked { id, blocker, free } => {
                ctx.audio.play(Sfx::Bump);
                let dist = free as f32 * self.lay.cell + self.lay.cell * 0.12;
                let dir = self.st.vehicles[id].dir;
                let (dx, dy) = dir.delta();
                self.cars[id].mode = Mode::Bump { t: 0.0, dist };
                self.cars[id].scale = 1.0;
                match blocker {
                    Blocker::Vehicle(o) => {
                        self.cars[o].shake = 0.3;
                        self.cars[o].shake_dir = vec2(dx as f32, dy as f32);
                    }
                    Blocker::Garage(g) => self.garage_shake[g] = 0.3,
                    Blocker::Barrier(b) => {
                        if let Some(s) = self.barrier_shake.get_mut(b) {
                            *s = 0.45;
                        }
                    }
                }
            }
            TapResult::NoFreeSlot { id } => {
                ctx.audio.play(Sfx::NoSlot);
                self.cars[id].mode = Mode::Wiggle { t: 0.0 };
                self.cars[id].scale = 1.0;
                self.slot_flash = 0.6;
            }
            TapResult::NotInLot => {}
        }
    }

    /// Occupation des places comme la mesure le solveur, pour la 3e étoile : les embarquements possibles
    /// sont faits avant le coup (un joueur rapide n'est pas pénalisé par les animations).
    fn measure_peak(&mut self, before: &GameState, mv: Pending) {
        let mut sim = before.clone();
        sim.board_all();
        let r = match mv {
            Pending::Tap(id) => sim.tap(id),
            Pending::Crane(id) => sim.crane(id),
            Pending::Sit => return,
        };
        if let TapResult::Exit { .. } = r {
            self.peak = self.peak.max(sim.slots.iter().filter(|s| s.is_some()).count());
        }
    }

    /// La logique libère une place dès le dernier passager monté, alors que la voiture pleine est encore là
    /// quelques instants : on choisit si possible une place libre à l'écran pour le véhicule `id`, garé
    /// sur `slot`. Renvoie la place retenue.
    fn slot_on_screen(&mut self, id: usize, slot: usize) -> usize {
        if self.slot_busy_on_screen(slot, id) {
            let alt = (0..self.st.unlocked).find(|&s| s != slot && self.st.slots[s].is_none() && !self.slot_busy_on_screen(s, id));
            if let Some(alt) = alt {
                self.st.slots[slot] = None;
                self.st.slots[alt] = Some(id);
                self.st.vehicles[id].state = VState::Slot(alt);
                return alt;
            }
        }
        slot
    }

    /// Les voitures qui sortent de leur garage après un départ du parking.
    fn spawn_visuals(&mut self, ctx: &mut Ctx, spawned: Vec<usize>) {
        for sid in spawned {
            let g = self.st.vehicles[sid].garage.unwrap_or(0);
            let gpos = self.lay.cell_center((self.st.garages[g].x, self.st.garages[g].y));
            let c = &mut self.cars[sid];
            c.mode = Mode::Spawning { t: 0.0, from: gpos };
            c.pos = gpos;
            ctx.audio.play_vol(Sfx::Spawn, 0.7);
            self.garage_shake[g] = 0.2;
        }
    }

    /// L'indice du siège perdu (v0.6) : si l'indice est pris et que le coup `mv` ferait perdre un siège, le
    /// coup attend. Le véhicule tremble, une bulle dit combien de sièges se perdraient, et le même coup
    /// joué une seconde fois passe. Renvoie vrai si le coup est retenu.
    fn hold_for_warning(&mut self, ctx: &mut Ctx, mv: Pending) -> bool {
        if !self.hint_taken {
            return false;
        }
        if self.warn.is_some_and(|w| w.mv == mv) {
            self.warn = None;
            return false;
        }
        let lost = self.st.lost_after(|s| match mv {
            Pending::Tap(id) => matches!(s.tap(id), TapResult::Exit { .. }),
            Pending::Crane(id) => matches!(s.crane(id), TapResult::Exit { .. }),
            Pending::Sit => s.sit().is_ok(),
        });
        let Some((victim, seats)) = lost else {
            self.warn = None;
            return false;
        };
        self.warn = Some(Warn { mv, victim, seats, t: 0.0 });
        ctx.audio.play(Sfx::NoSlot);
        ctx.save.buzz(40);
        match mv {
            Pending::Tap(id) | Pending::Crane(id) => {
                self.cars[id].mode = Mode::Wiggle { t: 0.0 };
                self.cars[id].scale = 1.0;
            }
            Pending::Sit => self.bench_shake = 0.4,
        }
        self.banner = Some((tr(ctx.lang, T::HintAgain).into(), WARN_TIME));
        true
    }

    /// Places ouvertes libres à l'écran (un véhicule qui s'y rend ou en part la prend encore).
    fn free_bays(&self) -> Vec<usize> {
        (0..self.st.unlocked).filter(|&i| self.st.slots[i].is_none() && !self.slot_busy_on_screen(i, usize::MAX)).collect()
    }

    /// Alerte de danger : il reste au plus une place libre (zéro compris, tant que la partie n'est pas jouée)
    /// et des véhicules attendent encore d'être garés. Elle retombe dès qu'une place se libère.
    fn danger_now(&self) -> bool {
        self.outcome.is_none() && self.st.vehicles_left() > 0 && self.free_bays().len() <= 1
    }

    /// Ce que l'écran demande à la musique.
    pub fn music_scene(&self) -> Scene {
        Scene { danger: self.danger, duck: self.outcome.is_some(), ..Default::default() }
    }

    fn slot_busy_on_screen(&self, slot: usize, except: usize) -> bool {
        self.cars.iter().enumerate().any(|(i, c)| {
            i != except
                && match c.mode {
                    Mode::Parked { slot: s } | Mode::Leaving { slot: s, .. } => s == slot,
                    Mode::Driving { slot: s, .. } | Mode::Lifted { slot: s, .. } => s == slot,
                    _ => false,
                }
        })
    }

    /// Bonus à proposer quand on est coincé : le premier, dans l'ordre + Place, Aimant, Grue, Annuler, qui
    /// sauve la partie (voir `compute_rescue`) et qu'on a en réserve.
    fn rescue_booster(&self, ctx: &Ctx) -> Option<usize> {
        // Le tutoriel ne consomme pas de bonus.
        if self.in_tutorial() {
            return None;
        }
        let has = |b: usize| self.allowed(b) && ctx.save.booster_unlocked(b) && ctx.save.boosters[b] > 0;
        [B_SLOT, B_MAGNET, B_CRANE, B_UNDO].into_iter().find(|&b| self.rescue_ok[b] && has(b))
    }

    /// Bonus qui sauvent la partie perdue : chacun est joué sur une copie, et gardé si la partie n'est plus
    /// perdue juste après. + Place ne répare ni un siège perdu ni une voie barrée ; la Grue sauve surtout
    /// « aucun coup possible » (une barrière coupe les voies, des places sont libres). Mélanger ne touche
    /// que le parking : il ne lève jamais une défaite (`docs/idees/aides_v06.md`, §3).
    fn compute_rescue(&self) -> [bool; BOOSTERS] {
        let saves = |mut s: GameState| {
            s.board_all();
            s.defeat().is_none()
        };
        let mut ok = [false; BOOSTERS];
        ok[B_UNDO] = !self.undo.is_empty();
        let mut s = self.st.clone();
        ok[B_SLOT] = s.unlock_slot().is_some() && saves(s);
        let mut s = self.st.clone();
        ok[B_MAGNET] = s.magnet() > 0 && s.queue_order != self.st.queue_order && saves(s);
        ok[B_CRANE] = self.st.crane_targets().into_iter().any(|id| {
            let mut s = self.st.clone();
            matches!(s.crane(id), TapResult::Exit { .. }) && saves(s)
        });
        ok
    }

    /// Dernier état gagnable de l'historique d'Annuler, par dichotomie : une partie perdue le reste,
    /// les états gagnables forment donc un début d'historique. `None` : aucun.
    fn find_no_return(&self) -> Option<usize> {
        let ok = |s: &GameState| matches!(solve_state(s, 50_000), Solve::Solved(_));
        let n = self.undo.len();
        if n == 0 || !ok(&self.undo[0]) {
            return None;
        }
        let (mut lo, mut hi) = (0usize, n);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if ok(&self.undo[mid]) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(lo)
    }

    /// « Reprendre là » coûte une charge d'Annuler en Difficile et en Expert.
    fn resume_paid(&self) -> bool {
        self.skill.index() >= Skill::Hard.index()
    }

    fn can_resume(&self, ctx: &Ctx) -> bool {
        let can_pay = !self.in_tutorial() && ctx.save.booster_unlocked(B_UNDO) && ctx.save.boosters[B_UNDO] > 0;
        self.no_return.is_some() && (!self.resume_paid() || can_pay)
    }

    /// Revient au dernier état gagnable (compte comme une annulation pour les étoiles).
    fn resume(&mut self, ctx: &mut Ctx) {
        let Some(k) = self.no_return else { return };
        if !self.can_resume(ctx) {
            ctx.audio.play(Sfx::NoSlot);
            return;
        }
        // Défi : la défaite a terminé l'essai ; on en commence un nouveau.
        self.began(ctx);
        if self.resume_paid() {
            ctx.save.boosters[B_UNDO] -= 1;
            ctx.save.store();
        }
        self.st = self.undo[k].clone();
        self.undo.truncate(k);
        self.sync_visuals();
        self.hint_seq.clear();
        self.hint_goal = None;
        self.outcome = None;
        self.settle = 0.0;
        self.undone = true;
        self.no_return = None;
        ctx.audio.play(Sfx::Unlock);
    }

    fn magnet_useful(&self) -> bool {
        let mut s = self.st.clone();
        s.magnet() > 0 && s.queue_order != self.st.queue_order
    }

    fn booster_available(&self, ctx: &Ctx, b: usize) -> bool {
        !self.st.is_won()
            && self.allowed(b)
            && ctx.save.booster_unlocked(b)
            && ctx.save.boosters[b] > 0
            && match b {
                B_UNDO => !self.undo.is_empty(),
                B_SLOT => self.st.locked_slots() > 0,
                B_MAGNET => self.magnet_useful(),
                B_CRANE => self.st.free_slot().is_some() && !self.st.crane_targets().is_empty(),
                _ => self.shuffle_preview.is_some() || if SHUFFLE_CHOSEN { !self.st.shuffle_plan(usize::MAX).is_empty() } else { can_shuffle(&self.st) },
            }
    }

    /// Le bonus `b` peut-il servir ? Sinon, un son et un mot qui dit pourquoi.
    fn booster_ready(&mut self, ctx: &mut Ctx, b: usize) -> bool {
        if self.booster_available(ctx, b) {
            return true;
        }
        ctx.audio.play(Sfx::NoSlot);
        if !self.allowed(b) {
            self.banner = Some((tr(ctx.lang, T::DefiNotAllowed).into(), 3.0));
        } else if !ctx.save.booster_unlocked(b) {
            self.banner = Some((fill(tr(ctx.lang, T::BoosterLocked), &[&BOOSTER_UNLOCK[b].to_string()]), 3.0));
        } else if ctx.save.boosters[b] == 0 {
            self.banner = Some((tr(ctx.lang, T::NoBooster).into(), 3.0));
        } else if b == B_CRANE && !self.st.is_won() {
            self.banner = Some((tr(ctx.lang, T::CraneNeeds).into(), 3.0));
        } else if b == B_SHUFFLE && !self.st.is_won() {
            self.banner = Some((tr(ctx.lang, T::ShuffleNothing).into(), 3.0));
        }
        false
    }

    /// Un bouton de bonus touché. Annuler, + Place et l'Aimant agissent tout de suite. La Grue attend le
    /// véhicule à soulever (un second toucher du bouton y renonce). Mélanger montre son mélange, qu'un second
    /// toucher valide. La charge n'est prise qu'au moment où le bonus agit.
    fn press_booster(&mut self, ctx: &mut Ctx, b: usize) {
        self.warn = None;
        match b {
            B_CRANE => {
                let was = self.crane_mode;
                self.cancel_modes();
                if was {
                    ctx.audio.play(Sfx::Click);
                } else if self.booster_ready(ctx, b) {
                    ctx.audio.play(Sfx::Click);
                    self.crane_mode = true;
                    self.banner = Some((tr(ctx.lang, T::CranePick).into(), 1e9));
                }
            }
            B_SHUFFLE => {
                if let Some(plan) = self.shuffle_preview.take() {
                    self.apply_shuffle(ctx, plan);
                    return;
                }
                self.cancel_modes();
                if self.booster_ready(ctx, b) {
                    if SHUFFLE_CHOSEN {
                        match shuffle_choice(&self.st, SHUFFLE_BUDGET) {
                            Some(plan) => {
                                ctx.audio.play(Sfx::Click);
                                self.shuffle_preview = Some(plan);
                                self.banner = Some((tr(ctx.lang, T::ShuffleConfirm).into(), 1e9));
                            }
                            None => {
                                ctx.audio.play(Sfx::NoSlot);
                                self.banner = Some((tr(ctx.lang, T::ShuffleNothing).into(), 3.0));
                            }
                        }
                    } else {
                        let plan = (0..20).map(|_| random_shuffle(&self.st)).find(|p| !p.is_empty()).unwrap_or_default();
                        self.apply_shuffle(ctx, plan);
                    }
                }
            }
            _ => {
                self.cancel_modes();
                self.use_booster(ctx, b);
            }
        }
    }

    /// Renonce à la Grue qui attend son véhicule et au mélange montré (et à leur conseil).
    fn cancel_modes(&mut self) {
        if self.crane_mode || self.shuffle_preview.is_some() {
            self.banner = None;
        }
        self.crane_mode = false;
        self.shuffle_preview = None;
    }

    /// Le bouton Retour d'Android, ou Échap (v0.9) : il ferme d'abord ce qui est ouvert par-dessus, comme un
    /// toucher le ferait (le texte de partage, la carte d'un bonus, la carte de l'indice laissée pour plus tard,
    /// l'avertissement du siège perdu, la Grue ou le mélange en attente) ; sinon, il fait comme le bouton Maison.
    pub fn back(&mut self, ctx: &mut Ctx) -> PlayAction {
        if self.share.is_some() {
            self.share = None;
        } else if let Some(b) = self.intro_card {
            if self.card_t <= 0.4 {
                return PlayAction::None;
            }
            self.intro_card = None;
            self.booster_pulse[b] = 3.0;
        } else if self.hint_card.is_some() {
            self.hint_card = None;
        } else if self.warn.is_some() {
            self.warn = None;
        } else if self.crane_mode || self.shuffle_preview.is_some() {
            self.cancel_modes();
        } else {
            ctx.audio.play(Sfx::Click);
            return PlayAction::Home;
        }
        ctx.audio.play(Sfx::Click);
        PlayAction::None
    }

    /// Prend une charge du bonus `b`, et la note pour les étoiles.
    fn spend(&mut self, ctx: &mut Ctx, b: usize) {
        self.began(ctx);
        ctx.save.boosters[b] = ctx.save.boosters[b].saturating_sub(1);
        ctx.save.store();
        if b == B_UNDO {
            self.undone = true;
        } else {
            self.boosted = true;
        }
    }

    /// La Grue soulève le véhicule `id` (bloqué) et le pose sur une place libre.
    fn crane_lift(&mut self, ctx: &mut Ctx, id: usize) {
        if !self.st.crane_targets().contains(&id) {
            // Libre de sortir : la grue n'apporterait rien.
            ctx.audio.play(Sfx::NoSlot);
            if self.st.vehicles[id].state == VState::Lot {
                self.cars[id].mode = Mode::Wiggle { t: 0.0 };
                self.cars[id].scale = 1.0;
            }
            self.banner = Some((tr(ctx.lang, T::CraneFree).into(), 1e9));
            return;
        }
        if self.hold_for_warning(ctx, Pending::Crane(id)) {
            return;
        }
        let before = self.st.clone();
        let TapResult::Exit { id, slot, spawned } = self.st.crane(id) else {
            ctx.audio.play(Sfx::NoSlot);
            return;
        };
        self.crane_mode = false;
        self.banner = None;
        self.warn = None;
        self.measure_peak(&before, Pending::Crane(id));
        let slot = self.slot_on_screen(id, slot);
        self.spend(ctx, B_CRANE);
        // Le coup de grue n'est pas un coup ordinaire : « Reprendre là » cherche par dichotomie dans un
        // historique de coups ordinaires. On le vide, comme après l'Aimant.
        self.undo.clear();
        self.hint_seq.clear();
        self.hint_goal = None;
        ctx.audio.play(Sfx::Unlock);
        ctx.save.buzz(25);
        let car = &mut self.cars[id];
        car.mode = Mode::Lifted { t: 0.0, from: car.pos, from_angle: car.angle, slot, from_dims: car.dims };
        car.scale = 1.0;
        self.spawn_visuals(ctx, spawned);
    }

    /// Mélanger agit : les véhicules du parking prennent leurs nouvelles couleurs. L'historique d'Annuler les
    /// prend aussi : ces véhicules n'ont jamais été garés, il reste une suite de coups ordinaires.
    fn apply_shuffle(&mut self, ctx: &mut Ctx, plan: Vec<(usize, u8)>) {
        self.shuffle_preview = None;
        self.banner = None;
        if plan.is_empty() || !ctx.save.booster_unlocked(B_SHUFFLE) || ctx.save.boosters[B_SHUFFLE] == 0 || self.outcome.is_some() {
            return;
        }
        self.st.set_colors(&plan);
        for u in &mut self.undo {
            u.set_colors(&plan);
        }
        self.spend(ctx, B_SHUFFLE);
        self.hint_seq.clear();
        self.hint_goal = None;
        ctx.audio.play(Sfx::Magnet);
        ctx.save.buzz(25);
        for &(id, c) in &plan {
            self.cars[id].pulse = 1.0;
            let p = self.cars[id].pos;
            for _ in 0..10 {
                self.puff(p + vec2(rand::gen_range(-20.0, 20.0), rand::gen_range(-20.0, 20.0)), palette(c));
            }
        }
    }

    /// Annuler, + Place et l'Aimant. Renvoie vrai si le bonus a servi.
    fn use_booster(&mut self, ctx: &mut Ctx, b: usize) -> bool {
        if !self.booster_ready(ctx, b) {
            return false;
        }
        self.warn = None;
        match b {
            B_UNDO => {
                if let Some(prev) = self.undo.pop() {
                    self.st = prev;
                    self.sync_visuals();
                    self.hint_seq.clear();
                    self.hint_goal = None;
                    ctx.audio.play(Sfx::Click);
                }
            }
            B_SLOT => {
                if let Some(s) = self.st.unlock_slot() {
                    let unlocked = self.st.unlocked;
                    for u in &mut self.undo {
                        u.unlocked = u.unlocked.max(unlocked);
                    }
                    self.unlock_flash[s] = 1.0;
                    ctx.audio.play(Sfx::Unlock);
                    let c = self.lay.bay_center(s);
                    for _ in 0..30 {
                        self.confetti(c, rgb(255, 220, 90), vec2(rand::gen_range(-200.0, 200.0), rand::gen_range(-320.0, -80.0)));
                    }
                }
            }
            B_MAGNET => {
                let moved = self.st.magnet();
                if moved > 0 {
                    // L'ordre de la file a changé : les états antérieurs ne sont plus cohérents.
                    self.undo.clear();
                    ctx.audio.play(Sfx::Magnet);
                    self.queue_shift = 0.0;
                    let front = self.lay.crowd.at(0.0).0;
                    for _ in 0..24 {
                        self.puff(front + vec2(rand::gen_range(-40.0, 40.0), rand::gen_range(-30.0, 10.0)), rgb(255, 255, 255));
                    }
                }
            }
            _ => return false,
        }
        self.spend(ctx, b);
        true
    }

    fn update_cars(&mut self, ctx: &mut Ctx, dt: f32) {
        let cell = self.lay.cell;
        for id in 0..self.cars.len() {
            let v = &self.st.vehicles[id];
            let cells = v.kind.len();
            let dir = v.dir;
            let base = self.lay.vehicle_center(v.x, v.y, v.dir, cells);
            let car = &mut self.cars[id];
            car.shake = (car.shake - dt).max(0.0);
            car.pulse = (car.pulse - dt * 4.0).max(0.0);
            let (dx, dy) = dir.delta();
            let fwd = vec2(dx as f32, dy as f32);
            match &mut car.mode {
                Mode::Hidden | Mode::Gone => {}
                Mode::Lot => {
                    car.pos = base;
                    car.angle = dir.angle();
                }
                Mode::Spawning { t, from } => {
                    *t += dt;
                    let k = ease_out_back(*t / 0.3);
                    car.pos = *from + (base - *from) * k;
                    car.scale = 0.5 + 0.5 * k.min(1.0);
                    car.angle = dir.angle();
                    if *t >= 0.3 {
                        car.scale = 1.0;
                        car.mode = Mode::Lot;
                    }
                }
                Mode::Bump { t, dist } => {
                    *t += dt;
                    let off = if *t < 0.09 {
                        *dist * ease_in_out(*t / 0.09)
                    } else {
                        *dist * (1.0 - ease_out_back((*t - 0.09) / 0.26))
                    };
                    car.pos = base + fwd * off;
                    if *t >= 0.35 {
                        car.mode = Mode::Lot;
                        car.pos = base;
                    }
                }
                Mode::Wiggle { t } => {
                    *t += dt;
                    let side = vec2(-fwd.y, fwd.x);
                    car.pos = base + side * (*t * 50.0).sin() * 4.0 * (1.0 - *t / 0.35).max(0.0);
                    if *t >= 0.35 {
                        car.mode = Mode::Lot;
                        car.pos = base;
                    }
                }
                Mode::Driving { path, s, v, slot, from_dims } => {
                    let total = path.len();
                    let vmax = (total / 0.5).max(1500.0);
                    *v = (*v + 9000.0 * dt).min(vmax);
                    *s += *v * dt;
                    let (p, tan) = path.at(*s);
                    car.pos = p;
                    let target = tan.x.atan2(-tan.y);
                    car.angle = lerp_angle(car.angle, target, 1.0 - (-dt * 22.0).exp());
                    let k = (*s / total).clamp(0.0, 1.0);
                    let sd = slot_dims(cells);
                    car.dims = (from_dims.0 + (sd.0 - from_dims.0) * k, from_dims.1 + (sd.1 - from_dims.1) * k);
                    if *s >= total {
                        let sl = *slot;
                        car.pos = path.at(total).0;
                        car.angle = 0.0;
                        car.dims = sd;
                        car.pulse = 1.0;
                        car.mode = Mode::Parked { slot: sl };
                    }
                }
                Mode::Lifted { t, from, from_angle, slot, from_dims } => {
                    // Soulevé (0 à 20 %), porté (20 à 80 %), puis posé sur sa place.
                    *t += dt;
                    let k = (*t / LIFT_TIME).min(1.0);
                    let rise = (k / 0.2).min(1.0);
                    let go = ease_in_out(((k - 0.2) / 0.6).clamp(0.0, 1.0));
                    let lower = ((k - 0.8) / 0.2).clamp(0.0, 1.0);
                    let to = self.lay.bay_center(*slot);
                    let up = rise * (1.0 - lower);
                    car.pos = *from + (to - *from) * go - vec2(0.0, 34.0 * up);
                    car.scale = 1.0 + 0.22 * up;
                    car.angle = lerp_angle(*from_angle, 0.0, go);
                    let sd = slot_dims(cells);
                    car.dims = (from_dims.0 + (sd.0 - from_dims.0) * go, from_dims.1 + (sd.1 - from_dims.1) * go);
                    if k >= 1.0 {
                        let sl = *slot;
                        car.pos = to;
                        car.angle = 0.0;
                        car.dims = sd;
                        car.scale = 1.0;
                        car.pulse = 1.0;
                        car.mode = Mode::Parked { slot: sl };
                    }
                }
                Mode::Parked { slot } => {
                    let sl = *slot;
                    car.angle = 0.0;
                    let cap = v.kind.capacity();
                    if car.landed >= cap && v.state == VState::Gone {
                        car.leave_delay += dt;
                        if car.leave_delay > 0.12 {
                            let from = car.pos;
                            car.mode = Mode::Leaving { t: 0.0, from, slot: sl };
                            // Départs en cascade : klaxon qui monte et pastille « ×n ».
                            self.combo = if self.combo.1 < 1.0 { (self.combo.0 + 1, 0.0) } else { (1, 0.0) };
                            let honk = match self.combo.0 {
                                0 | 1 => Sfx::Honk,
                                2 => Sfx::Honk2,
                                _ => Sfx::Honk3,
                            };
                            ctx.audio.play_vol(honk, 0.8);
                            ctx.music.depart();
                            ctx.save.buzz(30);
                            if self.combo.0 >= 2 {
                                self.combo_pop = Some((self.combo.0, 0.0, from + vec2(0.0, -70.0)));
                            }
                            let col = palette(v.color);
                            for _ in 0..22 {
                                self.parts.push(confetti_part(from, col, vec2(rand::gen_range(-220.0, 220.0), rand::gen_range(-380.0, -120.0))));
                            }
                        }
                    }
                }
                Mode::Leaving { t, from, .. } => {
                    *t += dt;
                    let k = (*t / 0.45).min(1.0);
                    car.pos = *from - vec2(0.0, 70.0 * k * k);
                    car.alpha = 1.0 - k;
                    car.scale = 1.0 + 0.3 * k;
                    if k >= 1.0 {
                        car.mode = Mode::Gone;
                    }
                }
            }
            let _ = cell;
        }
    }

    fn update_boarding(&mut self, ctx: &mut Ctx, dt: f32) {
        // La file avance en douceur.
        self.queue_shift = (self.queue_shift - dt * (16.0 + self.queue_shift * 5.0)).max(0.0);
        self.board_timer -= dt;
        let rate = 0.055;
        while self.board_timer <= 0.0 {
            let cars = &self.cars;
            let ready = |id: usize| matches!(cars[id].mode, Mode::Parked { .. });
            let Some(b) = self.st.board_one(ready) else {
                self.board_timer = 0.0;
                break;
            };
            self.board_timer += rate;
            if b.from_bench {
                // La personne du banc monte la première.
                let from = self.sit_hop.take().map_or(self.bench_seat(), |h| h.from);
                self.hops.push(Hop { from, vehicle: b.vehicle, color: b.color, t: 0.0 });
                continue;
            }
            let lateral = lateral_of(b.person);
            let (p, tan) = self.lay.crowd.at(self.queue_shift * PERSON_STEP);
            let from = p + vec2(-tan.y, tan.x) * lateral;
            self.hops.push(Hop { from, vehicle: b.vehicle, color: b.color, t: 0.0 });
            self.queue_shift += 1.0;
        }
        if let Some(h) = &mut self.sit_hop {
            h.t += dt;
            if h.t >= HOP_TIME {
                self.sit_hop = None;
            }
        }
        let mut landed = Vec::new();
        self.hops.retain_mut(|h| {
            h.t += dt;
            if h.t >= HOP_TIME {
                landed.push(h.vehicle);
                false
            } else {
                true
            }
        });
        for id in landed {
            self.cars[id].landed += 1;
            self.cars[id].pulse = 1.0;
            ctx.audio.pop();
            if self.cars[id].landed == self.st.vehicles[id].kind.capacity() {
                ctx.audio.reset_pop();
            }
        }
    }

    fn confetti(&mut self, p: Vec2, c: Color, v: Vec2) {
        self.parts.push(confetti_part(p, c, v));
    }

    /// Effet de victoire choisi dans la boutique : confettis, étoiles, cœurs ou feu d'artifice.
    fn win_effect(&mut self) {
        let style = look().win;
        if style == 3 {
            for _ in 0..5 {
                let c0 = vec2(rand::gen_range(110.0, 610.0), rand::gen_range(160.0, 560.0));
                let col = palette(rand::gen_range(0, 8) as u8);
                for k in 0..30 {
                    let a = k as f32 / 30.0 * std::f32::consts::TAU + rand::gen_range(-0.1, 0.1);
                    let mut p = confetti_part(c0, col, vec2(a.cos(), a.sin()) * rand::gen_range(180.0, 320.0));
                    p.shape = 3;
                    p.size = rand::gen_range(5.0, 8.0);
                    p.max = rand::gen_range(0.9, 1.4);
                    self.parts.push(p);
                }
            }
            return;
        }
        for _ in 0..120 {
            let c = match style {
                1 => mix(palette(rand::gen_range(0, 8) as u8), rgb(255, 214, 64), 0.5),
                2 => [rgb(240, 80, 110), rgb(255, 130, 170), rgb(255, 200, 220), rgb(220, 60, 90)][rand::gen_range(0, 4)],
                _ => palette(rand::gen_range(0, 8) as u8),
            };
            let mut p = confetti_part(vec2(rand::gen_range(60.0, 660.0), -20.0), c, vec2(rand::gen_range(-60.0, 60.0), rand::gen_range(100.0, 380.0)));
            p.shape = style.min(2);
            self.parts.push(p);
        }
    }

    fn puff(&mut self, p: Vec2, c: Color) {
        let a = rand::gen_range(0.0, std::f32::consts::TAU);
        let sp = rand::gen_range(30.0, 120.0);
        self.parts.push(Particle { pos: p, vel: vec2(a.cos(), a.sin()) * sp, life: 0.0, max: rand::gen_range(0.3, 0.6), color: c, size: rand::gen_range(5.0, 11.0), rot: 0.0, spin: 0.0, confetti: false, shape: 0 });
    }

    fn update_particles(&mut self, dt: f32) {
        for p in &mut self.parts {
            p.life += dt;
            p.pos += p.vel * dt;
            if p.confetti && p.shape == 3 {
                p.vel.y += 140.0 * dt;
                p.vel *= 1.0 - 2.2 * dt;
            } else if p.confetti {
                p.vel.y += 700.0 * dt;
                p.vel *= 1.0 - 1.2 * dt;
                p.rot += p.spin * dt;
            } else {
                p.vel *= 1.0 - 4.0 * dt;
            }
        }
        self.parts.retain(|p| p.life < p.max);
    }

    // -----------------------------------------------------------------------------------------------
    // Dessin
    // -----------------------------------------------------------------------------------------------

    pub fn draw(&self, ctx: &Ctx, view: Rect, mouse_pos: Vec2) {
        let font = &ctx.fonts.main;
        draw_backdrop_to(view, self.lay.crowd_bottom);
        self.draw_crowd(ctx);
        self.draw_bays(ctx);
        self.draw_lot(ctx);
        // Voitures : parking, puis garées, puis en mouvement par-dessus.
        let hint_move = self.hint_seq.get(self.hint_i).copied();
        let hint_target = hint_move.and_then(|m| m.vehicle());
        let tut_target = if self.tutorial { self.st.exitable().first().copied() } else { None };
        for pass in 0..3 {
            for (id, car) in self.cars.iter().enumerate() {
                let p = match car.mode {
                    Mode::Hidden | Mode::Gone => continue,
                    Mode::Lot | Mode::Spawning { .. } | Mode::Bump { .. } | Mode::Wiggle { .. } => 0,
                    Mode::Parked { .. } => 1,
                    Mode::Driving { .. } | Mode::Leaving { .. } | Mode::Lifted { .. } => 2,
                };
                if p != pass {
                    continue;
                }
                if pass == 0 && Some(id) == self.hint_goal {
                    let pulse = 0.5 + 0.5 * (self.time * 4.0).sin();
                    let (l, w) = car.dims;
                    let r = (l.max(w) * 0.5 + 12.0 + pulse * 5.0).min(self.lay.cell * 1.8);
                    draw_circle_lines(car.pos.x, car.pos.y, r, 4.0, Color::new(0.35, 0.75, 1.0, 0.9));
                }
                if pass == 0 && (Some(id) == hint_target || Some(id) == tut_target) {
                    let pulse = 0.5 + 0.5 * (self.time * 6.0).sin();
                    let (l, w) = car.dims;
                    let xf = Xf::new(car.pos, car.angle, 1.0);
                    rrect_xf(&xf, 0.0, 0.0, w + 14.0 + pulse * 6.0, l + 14.0 + pulse * 6.0, w * 0.5, Color::new(1.0, 0.95, 0.4, 0.55 + 0.3 * pulse));
                }
                self.draw_car(ctx, id, car);
            }
        }
        // Couleur repérée : les autres véhicules du parking s'estompent.
        if let Some((fc, t)) = self.focus {
            if t > 0.25 {
                for (id, car) in self.cars.iter().enumerate() {
                    if !matches!(car.mode, Mode::Lot) {
                        continue;
                    }
                    let (l, w) = car.dims;
                    let xf = Xf::new(car.pos, car.angle, 1.0);
                    if self.st.vehicles[id].color == fc {
                        let pulse = 0.5 + 0.5 * (self.time * 6.0).sin();
                        rrect_xf(&xf, 0.0, 0.0, w + 10.0 + 4.0 * pulse, l + 10.0 + 4.0 * pulse, w * 0.5, Color::new(1.0, 0.95, 0.4, 0.35));
                        self.draw_car(ctx, id, car);
                    } else {
                        rrect_xf(&xf, 0.0, 0.0, w + 2.0, l + 2.0, w * 0.34, Color::new(0.08, 0.09, 0.16, 0.55));
                    }
                }
                for g in &self.st.garages {
                    if g.cars.get(g.next).map(|&id| self.st.vehicles[id].color) == Some(fc) {
                        let p = self.lay.cell_center((g.x, g.y));
                        draw_circle_lines(p.x, p.y, self.lay.cell * 0.52, 4.0, Color::new(1.0, 0.95, 0.4, 0.9));
                    }
                }
            }
        }
        for h in &self.hops {
            let k = (h.t / HOP_TIME).clamp(0.0, 1.0);
            let to = self.cars[h.vehicle].pos + vec2(0.0, -8.0);
            let p = h.from + (to - h.from) * k + vec2(0.0, -70.0 * 4.0 * k * (1.0 - k));
            draw_person(p, palette(h.color), 1.0 - 0.35 * k);
        }
        for p in &self.parts {
            let a = 1.0 - (p.life / p.max).powi(2);
            if p.confetti {
                let xf = Xf::new(p.pos, p.rot, 1.0);
                match p.shape {
                    1 => star_xf(&xf, 0.0, 0.0, p.size * 0.75, alpha(p.color, a)),
                    2 => heart(p.pos, p.size * 0.6, alpha(p.color, a)),
                    3 => {
                        draw_circle(p.pos.x, p.pos.y, p.size * 1.6, alpha(p.color, a * 0.25));
                        draw_circle(p.pos.x, p.pos.y, p.size * 0.6, alpha(mix(p.color, WHITE, 0.5), a));
                    }
                    _ => rrect_xf(&xf, 0.0, 0.0, p.size, p.size * 0.55, 1.0, alpha(p.color, a)),
                }
            } else {
                draw_circle(p.pos.x, p.pos.y, p.size * (0.6 + p.life / p.max), alpha(p.color, a * 0.7));
            }
        }
        if let Some((n, t, p)) = self.combo_pop {
            let a = 1.0 - (t / 1.1).powi(2);
            let s = 1.0 + 0.3 * ease_out_back((t / 0.3).min(1.0));
            text_c_outline(font, &format!("×{n}"), p.x, p.y - 40.0 * t, 34.0 * s, alpha(rgb(255, 214, 64), a), alpha(rgb(160, 80, 20), a));
        }
        if let Some(h) = self.hold {
            if h.t >= PREVIEW_DELAY && self.outcome.is_none() {
                self.draw_preview(ctx, h.id);
            }
        }
        // Indice « asseoir » : la tête et le banc brillent.
        if hint_move == Some(Move::Sit) && self.outcome.is_none() {
            let pulse = 0.5 + 0.5 * (self.time * 6.0).sin();
            let glow = Color::new(1.0, 0.95, 0.4, 0.55 + 0.3 * pulse);
            let h = self.head_pos();
            draw_circle_lines(h.x, h.y, 17.0 + 4.0 * pulse, 5.0, glow);
            let b = self.bench_pos();
            rrect_ring(b.x - 50.0 - 3.0 * pulse, b.y - 30.0 - 3.0 * pulse, 100.0 + 6.0 * pulse, 54.0 + 6.0 * pulse, 16.0, 5.0, glow);
        }
        self.draw_aids(ctx);
        self.draw_hud(ctx, mouse_pos);
        crate::avis::bulle(self, mouse_pos, false); // module-retours
        if let Some((text, t)) = &self.banner {
            let a = (t * 3.0).min(1.0);
            // Au-dessus de la tête de file et du banc, qu'on doit pouvoir voir (et toucher) pendant le conseil.
            let head_top = self.lay.crowd.at(0.0).0.y - 38.0;
            draw_banner(font, text, CROWD_TOP + 48.0, head_top, a);
        }
        if let Some(b) = self.intro_card {
            self.draw_booster_card(ctx, b);
        }
        if let Some(t) = self.hint_card {
            self.draw_hint_card(ctx, t);
        }
        if let Some(o) = self.outcome {
            self.draw_outcome(ctx, o);
            crate::avis::bulle(self, mouse_pos, true); // module-retours : par-dessus le voile de la victoire
        }
        if let Some(p) = &self.share {
            p.draw(ctx);
        }
        if self.time < 0.3 {
            let a = 1.0 - ease_in_out(self.time / 0.3);
            draw_rectangle(view.x, view.y, view.w, view.h, alpha(grass(), a));
        }
    }

    /// Ce que montrent la Grue, Mélanger et l'indice sur le plateau : les crochets au-dessus des véhicules
    /// que la grue peut prendre, son câble pendant le transport, les tourbillons d'un mélange montré, et la
    /// bulle d'un siège perdu.
    fn draw_aids(&self, ctx: &Ctx) {
        let font = &ctx.fonts.main;
        let pulse = 0.5 + 0.5 * (self.time * 6.0).sin();
        if self.crane_mode && self.outcome.is_none() {
            for id in self.st.crane_targets() {
                let car = &self.cars[id];
                if !matches!(car.mode, Mode::Lot) {
                    continue;
                }
                let (l, w) = car.dims;
                let xf = Xf::new(car.pos, car.angle, 1.0);
                rrect_xf(&xf, 0.0, 0.0, w + 12.0 + 5.0 * pulse, l + 12.0 + 5.0 * pulse, w * 0.5, Color::new(1.0, 0.85, 0.3, 0.45 + 0.3 * pulse));
                self.draw_car(ctx, id, car);
                let c = car.pos + vec2(0.0, -self.lay.cell * 0.34 - 4.0 * pulse);
                draw_circle(c.x, c.y + self.lay.cell * 0.12, self.lay.cell * 0.22, Color::new(0.1, 0.12, 0.2, 0.7));
                icon_hook(c - vec2(0.0, self.lay.cell * 0.08), self.lay.cell * 0.4, WHITE, 3.5);
            }
        }
        // Le câble de la grue, jusqu'au véhicule porté.
        for car in &self.cars {
            if let Mode::Lifted { .. } = car.mode {
                let top = car.pos.y - car.dims.0 * 0.5 * car.scale - 6.0;
                draw_line(car.pos.x, -60.0, car.pos.x, top - 16.0, 4.0, rgb(60, 64, 80));
                icon_hook(vec2(car.pos.x, top - 22.0), 34.0, rgb(60, 64, 80), 4.0);
            }
        }
        if let Some(plan) = &self.shuffle_preview {
            for &(id, _) in plan {
                let car = &self.cars[id];
                let c = car.pos + vec2(0.0, -2.0);
                let r = 15.0 + 2.0 * pulse;
                draw_circle(c.x, c.y, r + 3.0, Color::new(0.1, 0.12, 0.2, 0.55));
                draw_circle(c.x, c.y, r, BOOSTER_COLORS[B_SHUFFLE]);
                icon_shuffle(c, r * 1.3, WHITE, 2.6);
            }
        }
        // L'indice : la bulle du siège perdu, sur le véhicule qui ne partirait jamais.
        if let Some(w) = self.warn {
            let victim = &self.cars[w.victim];
            let tapped = match w.mv {
                Pending::Tap(id) | Pending::Crane(id) => Some(id),
                Pending::Sit => None,
            };
            let red = Color::new(0.92, 0.25, 0.2, 0.75 + 0.25 * pulse);
            if tapped != Some(w.victim) {
                draw_circle_lines(victim.pos.x, victim.pos.y, 50.0 + 5.0 * pulse, 5.0, red);
            }
            let txt = fill(tr(ctx.lang, if w.seats == 1 { T::SeatLost } else { T::SeatsLost }), &[&w.seats.to_string()]);
            let size = 24.0;
            let tw = text_size(font, &txt, size).x;
            let bw = tw + 76.0;
            // (min et max plutôt que clamp : les bornes peuvent se croiser, et clamp paniquerait)
            let bx = (victim.pos.x - bw * 0.5).min(V_W - 16.0 - bw).max(16.0);
            let by = victim.pos.y - 112.0 + (self.time * 3.0).sin() * 3.0;
            let k = ease_out_back((w.t / 0.25).min(1.0));
            let (bx, bw2) = (bx + bw * 0.5 * (1.0 - k), bw * k);
            rrect(bx + 2.0, by + 5.0, bw2, 54.0, 20.0, Color::new(0.0, 0.0, 0.1, 0.25));
            rrect(bx, by, bw2, 54.0, 20.0, rgb(232, 76, 61));
            rrect(bx + 3.0, by + 3.0, bw2 - 6.0, 48.0, 17.0, rgb(255, 250, 240));
            if k > 0.9 {
                let tip = vec2(victim.pos.x.min(bx + bw2 - 24.0).max(bx + 24.0), by + 54.0);
                draw_triangle(tip + vec2(-11.0, -2.0), tip + vec2(11.0, -2.0), tip + vec2(0.0, 14.0), rgb(232, 76, 61));
                icon_seat_lost(vec2(bx + 32.0, by + 27.0), 30.0, INK, rgb(232, 76, 61));
                text_c(font, &txt, bx + 58.0 + tw * 0.5, by + 27.0, size, INK);
            }
        }
    }

    /// Carte de l'indice du siège perdu : elle le présente, dit ce qu'il coûte, et le fait prendre.
    fn draw_hint_card(&self, ctx: &Ctx, t: f32) {
        let font = &ctx.fonts.main;
        let k = ease_out_back((t / 0.35).min(1.0));
        draw_rectangle(-1000.0, -1000.0, 3000.0, 4000.0, Color::new(0.06, 0.07, 0.15, 0.5 * (t / 0.25).min(1.0)));
        let card = hint_card_rect();
        let off = (1.0 - k) * 320.0;
        let cy = card.y + off;
        rrect(card.x + 4.0, cy + 10.0, card.w, card.h, 34.0, Color::new(0.0, 0.0, 0.1, 0.25));
        rrect(card.x, cy, card.w, card.h, 34.0, rgb(255, 250, 240));
        let title = tr(ctx.lang, T::HintTitle);
        text_c_outline(font, title, V_W * 0.5, cy + 62.0, fit_size(font, title, 52.0, card.w - 60.0), rgb(255, 210, 60), rgb(200, 90, 20));
        let wob = (t * 3.0).sin() * 3.0;
        draw_circle(V_W * 0.5, cy + 158.0 + wob, 58.0, rgb(255, 214, 64));
        icon_bulb(vec2(V_W * 0.5, cy + 162.0 + wob), 84.0, WHITE, rgb(255, 236, 150), true);
        let h = text_wrap_c(font, tr(ctx.lang, T::HintDesc), V_W * 0.5, cy + 240.0, 27.0, card.w - 70.0, INK);
        let cost = if HINT_MAX_STARS == 1 { tr(ctx.lang, T::HintCostOne).to_string() } else { fill(tr(ctx.lang, T::HintCost), &[&HINT_MAX_STARS.to_string()]) };
        let y = cy + 240.0 + h + 26.0;
        for i in 0..3u8 {
            let c = vec2(V_W * 0.5 + (i as f32 - 1.0) * 46.0, y);
            icon_star(c, 19.0, if i < HINT_MAX_STARS { rgb(255, 200, 40) } else { rgb(222, 218, 208) });
        }
        // Une seule ligne, quitte à la réduire : sur deux, elle touchait le bouton (irlandais).
        text_c(font, &cost, V_W * 0.5, y + 46.0, fit_size(font, &cost, 25.0, card.w - 80.0), rgb(200, 100, 20));
        let (take, later) = hint_buttons();
        let shift = |r: Rect| Rect::new(r.x, r.y + off, r.w, r.h);
        let (take, later) = (shift(take), shift(later));
        button_face(take, rgb(76, 190, 100), false, 26.0);
        let tt = tr(ctx.lang, T::HintTake);
        text_c_outline(font, tt, take.x + take.w * 0.5, take.y + take.h * 0.5 - 7.0, fit_size(font, tt, 34.0, take.w - 30.0), WHITE, rgb(40, 120, 60));
        button_face(later, rgb(150, 160, 190), false, 24.0);
        let tl = tr(ctx.lang, T::HintLater);
        text_c_outline(font, tl, later.x + later.w * 0.5, later.y + later.h * 0.5 - 6.0, fit_size(font, tl, 30.0, later.w - 30.0), WHITE, rgb(80, 90, 120));
    }

    /// Couleur montrée par un mélange en attente de validation.
    fn preview_color(&self, id: usize) -> Option<u8> {
        self.shuffle_preview.as_ref()?.iter().find(|&&(v, _)| v == id).map(|&(_, c)| c)
    }

    fn draw_car(&self, ctx: &Ctx, id: usize, car: &VCar) {
        let v = &self.st.vehicles[id];
        let shake = if car.shake > 0.0 { car.shake_dir * (car.shake * 60.0).sin() * 5.0 * (car.shake / 0.3) } else { Vec2::ZERO };
        let s = car.scale * (1.0 + 0.08 * car.pulse);
        let xf = Xf::new(car.pos + shake, car.angle, s);
        // Mélanger, montré avant d'être validé : la nouvelle couleur.
        let color = self.preview_color(id).unwrap_or(v.color);
        let col = palette(color);
        let in_lot = matches!(car.mode, Mode::Lot | Mode::Bump { .. } | Mode::Wiggle { .. } | Mode::Spawning { .. });
        let arrow = if in_lot || matches!(car.mode, Mode::Driving { .. } | Mode::Lifted { .. }) { Some(WHITE) } else { None };
        if in_lot {
            // Phares : allumés si la voie est libre.
            let lit = self.st.can_exit(id);
            let (l, w) = car.dims;
            if lit {
                // Faisceaux des phares, en éventail devant la voiture.
                let reach = self.lay.cell * 0.42;
                for sx in [-1.0f32, 1.0] {
                    let a = xf.p(sx * w * 0.28, -l * 0.5 + 2.0);
                    let b = xf.p(sx * w * 0.28 - w * 0.22, -l * 0.5 - reach);
                    let c = xf.p(sx * w * 0.28 + w * 0.22, -l * 0.5 - reach);
                    draw_triangle(a, b, c, Color::new(1.0, 0.88, 0.32, 0.3));
                }
            }
        }
        draw_vehicle(&xf, v.kind.len(), car.dims.0, car.dims.1, col, arrow, car.alpha);
        if in_lot {
            let lit = self.st.can_exit(id);
            let (l, w) = car.dims;
            for sx in [-1.0f32, 1.0] {
                let p = xf.p(sx * w * 0.28, -l * 0.5 + 4.0);
                let c = if lit { rgb(255, 246, 170) } else { Color::new(0.85, 0.85, 0.85, 0.6) };
                draw_circle(p.x, p.y, (w * 0.075).max(2.5) * s, c);
            }
        }
        if matches!(car.mode, Mode::Parked { .. } | Mode::Leaving { .. }) {
            // Sièges sur le toit : ils se remplissent à chaque passager.
            let cap = v.kind.capacity() as usize;
            let rows = cap / 2;
            let (l, _) = car.dims;
            let pitch = 13.0;
            let span = pitch * rows as f32;
            let cy = l * 0.05;
            rrect_xf(&xf, 0.0, cy, 34.0, span + 8.0, 9.0, Color::new(1.0, 1.0, 1.0, 0.88 * car.alpha));
            for k in 0..cap {
                let (cx, ry) = (if k % 2 == 0 { -8.0 } else { 8.0 }, k / 2);
                let y = cy - span * 0.5 + pitch * (ry as f32 + 0.5);
                let p = xf.p(cx, y);
                if (k as u32) < car.landed {
                    draw_circle(p.x, p.y, 5.6 * s, alpha(shade(col, 0.55), car.alpha));
                    draw_circle(p.x, p.y - 0.5, 4.6 * s, alpha(col, car.alpha));
                    draw_circle(p.x - 1.5, p.y - 2.0, 1.6 * s, Color::new(1.0, 1.0, 1.0, 0.6 * car.alpha));
                } else {
                    draw_circle(p.x, p.y, 4.6 * s, Color::new(0.75, 0.77, 0.82, car.alpha));
                }
            }
        }
        if ctx.save.symbols && car.alpha > 0.5 && !matches!(car.mode, Mode::Parked { .. } | Mode::Leaving { .. }) {
            let cells = v.kind.len();
            let y = if cells == 1 { -car.dims.0 * 0.5 + car.dims.0 * 0.11 } else { car.dims.0 * 0.5 - car.dims.0 * 0.12 / cells as f32 };
            let r = (car.dims.1 * 0.13).max(3.5);
            symbol(xf.p(0.0, y), r * s, color, Color::new(1.0, 1.0, 1.0, 0.85 * car.alpha), car.angle);
        }
    }

    fn draw_crowd(&self, ctx: &Ctx) {
        let font = &ctx.fonts.main;
        // Allée
        let path = &self.lay.crowd;
        let total = path.len();
        let mut s = 0.0;
        while s < total {
            let (p, _) = path.at(s);
            draw_circle(p.x, p.y, 21.0, plaza_dark());
            s += 10.0;
        }
        // Passagers, de l'arrière vers l'avant (l'avant est dessiné par-dessus).
        let walking = self.queue_shift > 0.02;
        let rest = &self.st.queue_order[self.st.head..];
        let colors: Vec<(usize, u8)> = rest.iter().map(|&p| (p, self.st.queue[p])).collect();
        let gaps = self.queue_offsets();
        let grouped = self.st.is_grouped();
        let group_of = |k: usize| self.st.group_id[colors[k].0];
        let waiting = self.st.boarding_target().is_none() && self.outcome.is_none();
        let head_block = if waiting && !colors.is_empty() { colors.iter().take_while(|(_, c)| *c == colors[0].1).count().min(24) } else { 0 };
        // Positions d'abord : les membres d'un groupe se tiennent la main.
        let mut pos: Vec<Option<Vec2>> = vec![None; colors.len()];
        for k in 0..colors.len() {
            let (person, _) = colors[k];
            let s = (k as f32 + self.queue_shift) * PERSON_STEP + gaps[k];
            if s > total {
                break;
            }
            let (p, tan) = path.at(s);
            let nrm = vec2(-tan.y, tan.x);
            let bob = if walking {
                ((self.time * 16.0) + person as f32 * 1.7).sin() * 1.6
            } else if k < head_block {
                -((self.time * 9.0) - k as f32 * 0.35).sin().abs() * 3.5
            } else {
                0.0
            };
            pos[k] = Some(p + nrm * lateral_of(person) + vec2(0.0, bob));
        }
        if grouped {
            for k in 1..colors.len() {
                if let (Some(a), Some(b)) = (pos[k - 1], pos[k]) {
                    if group_of(k) == group_of(k - 1) {
                        draw_line(a.x, a.y, b.x, b.y, 5.0, shade(palette(colors[k].1), 0.55));
                    }
                }
            }
        }
        for k in (0..colors.len()).rev() {
            if let Some(p) = pos[k] {
                draw_person(p, palette(colors[k].1), 1.0);
            }
        }
        // Bulles « ×n » : la taille des groupes (niveau à groupes), sinon les séries de 3 et plus.
        let mut k0 = 0;
        let mut shown = 0;
        while k0 < colors.len() && shown < 10 {
            let c = colors[k0].1;
            let len = if grouped {
                let g = group_of(k0);
                colors[k0..].iter().take_while(|(p, _)| self.st.group_id[*p] == g).count()
            } else {
                colors[k0..].iter().take_while(|(_, d)| *d == c).count()
            };
            let show = if grouped { len >= 2 } else { len >= 3 && k0 > 0 };
            if show {
                let mid = k0 + (len - 1) / 2;
                if let Some(p) = pos[mid] {
                    let t = format!("×{len}");
                    let w = text_size(font, &t, 17.0).x + 14.0;
                    // En quinconce quand les groupes se touchent.
                    let y = if grouped { p.y - 26.0 - (shown % 2) as f32 * 19.0 } else { p.y - 30.0 };
                    rrect(p.x - w * 0.5, y, w, 20.0, 10.0, alpha(shade(palette(c), 0.55), 0.92));
                    text_c(font, &t, p.x, y + 10.0, 17.0, WHITE);
                    shown += 1;
                }
            }
            k0 += len.max(1);
        }
        // Groupes : un trait relie la tête au véhicule qu'elle vise ; « ? » quand elle attend.
        if grouped && self.outcome.is_none() {
            if let Some(Some(h)) = pos.first() {
                match self.st.boarding_target() {
                    Some(v) if matches!(self.cars[v].mode, Mode::Parked { .. }) => {
                        let to = self.cars[v].pos;
                        let n = ((to - *h).length() / 14.0) as i32;
                        for i in 1..n {
                            let q = *h + (to - *h) * (i as f32 / n as f32);
                            draw_circle(q.x, q.y, 2.5, Color::new(1.0, 1.0, 1.0, 0.75));
                        }
                    }
                    _ => {}
                }
            }
        }
        // Tête de file : bulle avec sa couleur
        if let Some(c) = self.st.head_color() {
            let (p, _) = path.at(self.queue_shift * PERSON_STEP);
            let pulse = 0.5 + 0.5 * (self.time * 5.0).sin();
            draw_circle_lines(p.x, p.y, 15.0 + pulse * 3.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.8));
            let b = vec2(p.x + 48.0, p.y - 26.0);
            rrect(b.x - 22.0, b.y - 18.0, 44.0, 36.0, 12.0, WHITE);
            draw_triangle(vec2(b.x - 14.0, b.y + 12.0), vec2(b.x - 2.0, b.y + 16.0), vec2(b.x - 22.0, b.y + 26.0), WHITE);
            draw_circle(b.x, b.y, 12.0, palette(c));
            if ctx.save.symbols {
                symbol(b, 6.0, c, WHITE, 0.0);
            }
            // Groupes : la tête attend un véhicule qui ait assez de places pour tout le groupe.
            if self.st.is_grouped() && self.st.boarding_target().is_none() && self.outcome.is_none() {
                let q = b + vec2(24.0, -18.0);
                draw_circle(q.x, q.y + 1.5, 11.0, Color::new(0.0, 0.0, 0.1, 0.2));
                draw_circle(q.x, q.y, 11.0, rgb(255, 214, 64));
                text_c(font, "?", q.x, q.y, 19.0, INK);
            }
        }
        if self.st.has_bench {
            self.draw_bench(ctx);
        }
        // Compteur
        let left = self.st.people_left();
        if left > 0 {
            let txt = format!("{left}");
            rrect(V_W - 104.0, CROWD_TOP - 4.0, 92.0, 40.0, 20.0, Color::new(1.0, 1.0, 1.0, 0.85));
            draw_person(vec2(V_W - 82.0, CROWD_TOP + 16.0), INK, 0.8);
            text_c(font, &txt, V_W - 46.0, CROWD_TOP + 16.0, 24.0, INK);
        }
    }

    /// Le banc, à droite de la tête de file : un banc de jardin (il se lit sans la couleur), la personne
    /// assise et sa bulle (couleur et, avec le réglage Formes, sa forme). Un trait relie la personne au
    /// véhicule qu'elle vise pendant qu'il se gare.
    fn draw_bench(&self, ctx: &Ctx) {
        let sh = self.bench_shake;
        let b = self.bench_pos() + vec2((sh * 60.0).sin() * 5.0 * (sh / 0.4), 0.0);
        let wood = rgb(176, 112, 64);
        let dark = shade(wood, 0.62);
        // Ombre, pieds, dossier, assise.
        rrect(b.x - 44.0, b.y + 8.0, 88.0, 10.0, 5.0, Color::new(0.0, 0.0, 0.1, 0.15));
        for dx in [-34.0f32, 30.0] {
            rrect(b.x + dx, b.y - 2.0, 5.0, 16.0, 2.0, Color::new(0.2, 0.22, 0.3, 1.0));
        }
        rrect(b.x - 42.0, b.y - 26.0, 84.0, 9.0, 4.0, dark);
        rrect(b.x - 42.0, b.y - 27.0, 84.0, 6.0, 3.0, wood);
        rrect(b.x - 44.0, b.y - 9.0, 88.0, 12.0, 4.0, dark);
        rrect(b.x - 44.0, b.y - 10.0, 88.0, 8.0, 4.0, shade(wood, 1.12));
        let seat = self.bench_seat() + (b - self.bench_pos());
        if let Some(h) = &self.sit_hop {
            // En chemin vers le banc.
            let k = (h.t / HOP_TIME).clamp(0.0, 1.0);
            let p = h.from + (seat - h.from) * k + vec2(0.0, -40.0 * 4.0 * k * (1.0 - k));
            draw_person(p, palette(h.color), 1.0);
            return;
        }
        let Some(c) = self.st.bench_color() else { return };
        draw_person(seat, palette(c), 1.0);
        // Bulle de couleur, à droite du banc.
        let q = b + vec2(62.0, -12.0);
        draw_circle(q.x, q.y + 2.0, 17.0, Color::new(0.0, 0.0, 0.1, 0.2));
        draw_circle(q.x, q.y, 17.0, WHITE);
        draw_circle(q.x, q.y, 12.0, palette(c));
        if ctx.save.symbols {
            symbol(q, 6.0, c, WHITE, 0.0);
        }
        // Le véhicule qu'elle vise (il roule encore vers sa place) : pointillés.
        if let Some(v) = self.st.bench_target() {
            let to = self.cars[v].pos;
            let n = ((to - seat).length() / 14.0) as i32;
            for i in 1..n {
                let p = seat + (to - seat) * (i as f32 / n as f32);
                draw_circle(p.x, p.y, 2.5, Color::new(1.0, 1.0, 1.0, 0.75));
            }
        }
    }

    fn draw_bays(&self, ctx: &Ctx) {
        let font = &ctx.fonts.main;
        // Bande d'asphalte
        let by = self.lay.bay_y;
        draw_rectangle(-400.0, by - 18.0, V_W + 800.0, BAY_H + 36.0, asphalt_dark());
        draw_rectangle(-400.0, by - 18.0, V_W + 800.0, 4.0, shade(asphalt_dark(), 1.2));
        // Alerte : le cadre des places pulse en orange au rythme de la musique (sous la barre du par).
        let pulse = 0.5 - 0.5 * (self.time * std::f32::consts::TAU / beat_secs()).cos();
        if self.danger {
            let (b0, b1) = (self.lay.bays[0], self.lay.bays[self.lay.bays.len() - 1]);
            let fr = Rect::new(b0.x - 9.0, by - 9.0, b1.x + b1.w - b0.x + 18.0, BAY_H + 18.0);
            let grow = 2.0 * pulse;
            rrect_ring(fr.x - grow, fr.y - grow, fr.w + 2.0 * grow, fr.h + 2.0 * grow, 24.0, 5.0 + 3.0 * pulse, Color::new(1.0, 0.55, 0.1, 0.6 + 0.4 * pulse));
        }
        // Le par : une barre dorée au-dessus des places qu'on peut occuper sans perdre la 3e étoile.
        let par = (self.level.par_or_open() as usize).clamp(1, self.lay.bays.len());
        if self.outcome.is_none() && !self.in_tutorial() {
            let (b0, b1) = (self.lay.bays[0], self.lay.bays[par - 1]);
            let gold = self.potential_stars() == 3;
            let col = if gold { rgb(255, 205, 50) } else { Color::new(1.0, 1.0, 1.0, 0.25) };
            rrect(b0.x + 6.0, by - 13.0, b1.x + b1.w - b0.x - 12.0, 6.0, 3.0, col);
            icon_star(vec2(b1.x + b1.w - 4.0, by - 10.0), 11.0, col);
        }
        let flash = self.slot_flash > 0.0 && ((self.slot_flash * 14.0) as i32) % 2 == 0;
        let free = self.free_bays();
        let last_one = free.len() == 1 && self.danger;
        for (i, b) in self.lay.bays.iter().enumerate() {
            if last_one && free[0] == i {
                rrect(b.x + 2.0, b.y + 2.0, b.w - 4.0, b.h - 4.0, 18.0, Color::new(1.0, 0.6, 0.15, 0.25 + 0.25 * pulse));
                // Sur une ou deux lignes, à la taille du mot le plus long.
                let t = tr(ctx.lang, T::Last);
                let longest = t.split(' ').max_by_key(|w| w.chars().count()).unwrap_or(t);
                let size = fit_size(font, longest, 20.0, b.w - 12.0);
                let lines = if text_size(font, t, size).x > b.w - 12.0 { 2.0 } else { 1.0 };
                text_wrap_c(font, t, b.x + b.w * 0.5, b.y + b.h * 0.5 - lines * size * 0.65, size, b.w - 12.0, Color::new(1.0, 0.85, 0.6, 0.9));
            }
            let locked = i >= self.st.unlocked;
            let col = if flash && !locked { rgb(255, 110, 100) } else { Color::new(1.0, 1.0, 1.0, 0.75) };
            if locked {
                rrect(b.x + 4.0, b.y + 4.0, b.w - 8.0, b.h - 8.0, 16.0, Color::new(0.0, 0.0, 0.0, 0.18));
                icon_lock(vec2(b.x + b.w * 0.5, b.y + b.h * 0.5), 46.0, Color::new(1.0, 1.0, 1.0, 0.55), 5.0);
            } else {
                dashed_rrect(b.x + 4.0, b.y + 4.0, b.w - 8.0, b.h - 8.0, 16.0, 3.0, 10.0, col);
            }
            if self.unlock_flash[i] > 0.0 {
                let a = self.unlock_flash[i];
                rrect(b.x, b.y, b.w, b.h, 18.0, Color::new(1.0, 0.95, 0.5, 0.6 * a));
            }
            // Places restantes du véhicule garé
            if let Some(id) = self.cars.iter().position(|c| matches!(c.mode, Mode::Parked { slot } if slot == i)) {
                let car = &self.cars[id];
                {
                    let v = &self.st.vehicles[id];
                    let left = v.kind.capacity().saturating_sub(car.landed);
                    let c = palette(v.color);
                    let bx = b.x + b.w * 0.5;
                    let by = b.y + b.h + 2.0;
                    rrect(bx - 26.0, by - 15.0, 52.0, 30.0, 10.0, shade(c, 0.6));
                    rrect(bx - 24.0, by - 17.0, 48.0, 28.0, 9.0, c);
                    text_c_outline(font, &format!("{left}"), bx, by - 3.0, 22.0, WHITE, shade(c, 0.45));
                }
            }
        }
        // Le panneau « ! » de l'alerte, sur le coin droit du cadre (au-dessus des places cadenassées, loin de la
        // tête de file et du bord de l'écran) : l'alerte se lit sans la couleur.
        if self.danger {
            let b1 = self.lay.bays[self.lay.bays.len() - 1];
            let k = ease_out_back((self.danger_t / 0.25).min(1.0));
            let s = (40.0 + 4.0 * pulse) * k;
            icon_warning(vec2(b1.x + b1.w - 18.0, by - 10.0), s, rgb(255, 196, 60), INK);
        }
    }

    fn draw_lot(&self, ctx: &Ctx) {
        let font = &ctx.fonts.main;
        let r = self.lay.ring;
        let lot = self.lay.lot;
        // Périphérique
        rrect(r.x - ROAD, r.y - ROAD, r.w + 2.0 * ROAD, r.h + 2.0 * ROAD, ROAD * 1.6, shade(asphalt(), 0.85));
        rrect(r.x - ROAD + 3.0, r.y - ROAD + 3.0, r.w + 2.0 * ROAD - 6.0, r.h + 2.0 * ROAD - 6.0, ROAD * 1.5, asphalt());
        // Pointillés du périphérique
        let dash = Color::new(1.0, 1.0, 1.0, 0.35);
        let mut x = r.x + 10.0;
        while x < r.x + r.w - 10.0 {
            draw_rectangle(x, r.y - 1.5, 14.0, 3.0, dash);
            draw_rectangle(x, r.y + r.h - 1.5, 14.0, 3.0, dash);
            x += 28.0;
        }
        let mut y = r.y + 10.0;
        while y < r.y + r.h - 10.0 {
            draw_rectangle(r.x - 1.5, y, 3.0, 14.0, dash);
            draw_rectangle(r.x + r.w - 1.5, y, 3.0, 14.0, dash);
            y += 28.0;
        }
        // Parking
        rrect(lot.x - 6.0, lot.y - 6.0, lot.w + 12.0, lot.h + 12.0, 14.0, shade(asphalt_dark(), 0.9));
        rrect(lot.x - 3.0, lot.y - 3.0, lot.w + 6.0, lot.h + 6.0, 12.0, asphalt_dark());
        let c = self.lay.cell;
        for gx in 0..self.st.w {
            for gy in 0..self.st.h {
                let x = lot.x + gx as f32 * c;
                let y = lot.y + gy as f32 * c;
                rrect(x + 2.0, y + 2.0, c - 4.0, c - 4.0, c * 0.14, Color::new(1.0, 1.0, 1.0, 0.045));
            }
        }
        // Garages
        for (gi, g) in self.st.garages.iter().enumerate() {
            let center = self.lay.cell_center((g.x, g.y));
            let sh = self.garage_shake[gi];
            let off = if sh > 0.0 { vec2((sh * 70.0).sin() * 4.0, 0.0) } else { Vec2::ZERO };
            let next = g.cars.get(g.next).map(|&id| self.st.vehicles[id].color);
            draw_garage(font, center + off, c, g.dir, g.remaining(), next);
        }
        // Barrières
        for (i, b) in self.st.barrier_states().iter().enumerate() {
            let t_open = self.barrier_open_t.get(i).copied().unwrap_or(9.0);
            if b.open && t_open > 0.6 {
                continue;
            }
            let sh = self.barrier_shake.get(i).copied().unwrap_or(0.0);
            let center = self.lay.cell_center((b.x, b.y)) + vec2((sh * 60.0).sin() * 5.0 * (sh / 0.45), 0.0);
            draw_barrier(font, center, c, b.color, b.left, if b.open { (t_open / 0.6).min(1.0) } else { 0.0 }, ctx.save.symbols);
        }
    }

    fn draw_hud(&self, ctx: &Ctx, mouse: Vec2) {
        let font = &ctx.fonts.main;
        // Barre du haut
        let title = match self.kind {
            PlayKind::Campaign(i) => fill(tr(ctx.lang, T::LevelN), &[&(i + 1).to_string()]),
            PlayKind::Endless(n) => fill(tr(ctx.lang, T::EndlessN), &[&n.to_string()]),
            PlayKind::Tutorial(k) => format!("{} {}/{}", tr(ctx.lang, T::Tutorial), k + 1, bouchon::campaign::tutorial_levels().len()),
            PlayKind::Defi(day) => fill(tr(ctx.lang, T::DefiN), &[&day.to_string()]),
        };
        // Le titre laisse la place à l'ampoule de l'indice.
        let title_w = if self.hint_offered() { 340.0 } else { 440.0 };
        let title_x = V_W * 0.5;
        let (title_x, title_w) = crate::avis::titre(self, title_x, title_w); // module-retours : le titre laisse aussi la place à la bulle
        text_c_outline(font, &title, title_x, 40.0, fit_size(font, &title, 40.0, title_w), WHITE, INK);
        if self.level.tier > 0 {
            let (txt, col) = if self.level.tier == 1 { (tr(ctx.lang, T::TierHard), rgb(232, 76, 61)) } else { (tr(ctx.lang, T::TierVeryHard), rgb(142, 68, 173)) };
            let w = text_size(font, txt, 20.0).x + 28.0;
            rrect(title_x - w * 0.5, 66.0, w, 28.0, 14.0, col);
            text_c(font, txt, title_x, 80.0, 20.0, WHITE);
        }
        // Étoiles encore possibles
        if self.outcome.is_none() && !self.in_tutorial() {
            let n = self.potential_stars();
            for i in 0..3u8 {
                let c = vec2(home_rect().x + home_rect().w + 26.0 + i as f32 * 27.0, 44.0);
                icon_star(c + vec2(1.0, 2.0), 13.0, Color::new(0.0, 0.0, 0.1, 0.2));
                icon_star(c, 13.0, if i < n { rgb(255, 205, 50) } else { Color::new(1.0, 1.0, 1.0, 0.45) });
            }
        }
        round_button(home_rect(), rgb(255, 255, 255), home_rect().contains(mouse) && is_mouse_button_down(MouseButton::Left));
        let hr = home_rect();
        icon_home(vec2(hr.x + hr.w * 0.5, hr.y + hr.h * 0.5 - 4.0), 34.0, INK);
        if self.in_tutorial() {
            // Passer le tutoriel.
            let rr = restart_rect();
            round_button(rr, rgb(255, 255, 255), rr.contains(mouse) && is_mouse_button_down(MouseButton::Left));
            icon_skip(vec2(rr.x + rr.w * 0.5, rr.y + rr.h * 0.5 - 4.0), 34.0, INK);
            return;
        }
        if self.outcome != Some(Outcome::Won) {
            let rr = restart_rect();
            round_button(rr, rgb(255, 255, 255), rr.contains(mouse) && is_mouse_button_down(MouseButton::Left));
            icon_restart(vec2(rr.x + rr.w * 0.5, rr.y + rr.h * 0.5 - 4.0), 36.0, INK, 5.0);
        }
        // L'ampoule de l'indice (niveaux à groupes)
        if self.hint_offered() {
            let r = hint_rect();
            if self.hint_pulse > 0.0 {
                let k = self.hint_pulse.min(1.0) * (0.6 + 0.4 * (self.time * 7.0).sin());
                rrect(r.x - 8.0, r.y - 8.0, r.w + 16.0, r.h + 16.0, 26.0, Color::new(1.0, 0.92, 0.35, 0.75 * k));
            }
            let col = if self.hint_taken { rgb(255, 214, 64) } else { rgb(255, 255, 255) };
            let open = self.outcome.is_none() && self.hint_card.is_none() && self.intro_card.is_none();
            round_button(r, col, open && r.contains(mouse) && is_mouse_button_down(MouseButton::Left));
            let ink = if self.hint_taken { rgb(140, 80, 10) } else { INK };
            icon_bulb(vec2(r.x + r.w * 0.5, r.y + r.h * 0.5 - 2.0), 40.0, ink, if self.hint_taken { rgb(255, 250, 200) } else { WHITE }, self.hint_taken);
        }
        // Bonus : cinq boutons, l'icône en haut et le nom dessous.
        for b in 0..BOOSTERS {
            let r = booster_rect(b);
            if self.booster_pulse[b] > 0.0 {
                let k = self.booster_pulse[b].min(1.0) * (0.6 + 0.4 * (self.time * 7.0).sin());
                rrect(r.x - 8.0, r.y - 8.0, r.w + 16.0, r.h + 16.0, 28.0, Color::new(1.0, 0.92, 0.35, 0.75 * k));
            }
            if !self.allowed(b) {
                // Défi : un bonus qui n'y est pas permis, grisé et barré, sans sa réserve.
                draw_booster_face(ctx, r, b, rgb(188, 190, 200), false);
                draw_line(r.x + 16.0, r.y + r.h - 12.0, r.x + r.w - 16.0, r.y + 12.0, 6.0, Color::new(0.22, 0.24, 0.32, 0.75));
                continue;
            }
            if !ctx.save.booster_unlocked(b) {
                // Pas encore débloqué : cadenas et progression (victoires / seuil).
                let col = rgb(176, 180, 192);
                button_face(r, col, false, 22.0);
                icon_lock(vec2(r.x + r.w * 0.5, r.y + r.h * 0.36), 36.0, WHITE, 5.0);
                let t = format!("{}/{}", ctx.save.wins.min(BOOSTER_UNLOCK[b]), BOOSTER_UNLOCK[b]);
                text_c_outline(font, &t, r.x + r.w * 0.5, r.y + r.h * 0.76, 22.0, WHITE, shade(col, 0.55));
                continue;
            }
            // La Grue qui attend son véhicule, ou un mélange montré : le bouton brille.
            let active = (b == B_CRANE && self.crane_mode) || (b == B_SHUFFLE && self.shuffle_preview.is_some());
            if active {
                let k = 0.6 + 0.4 * (self.time * 6.0).sin();
                rrect(r.x - 7.0, r.y - 7.0, r.w + 14.0, r.h + 14.0, 28.0, Color::new(1.0, 0.92, 0.35, 0.85 * k));
            }
            let avail = self.booster_available(ctx, b) && self.outcome.is_none() && self.intro_card.is_none() && self.hint_card.is_none();
            let col = if avail { BOOSTER_COLORS[b] } else { mix(BOOSTER_COLORS[b], rgb(150, 150, 160), 0.7) };
            let pressed = active || (avail && r.contains(mouse) && is_mouse_button_down(MouseButton::Left));
            draw_booster_face(ctx, r, b, col, pressed);
            let dy = button_content_dy(pressed);
            let n = ctx.save.boosters[b];
            let bc = vec2(r.x + r.w - 8.0, r.y - 2.0 + dy);
            draw_circle(bc.x, bc.y, 15.0, if n > 0 { rgb(255, 255, 255) } else { rgb(220, 220, 225) });
            text_c(font, &format!("{n}"), bc.x, bc.y, 19.0, INK);
        }
    }

    /// Carte de présentation d'un bonus tout juste débloqué.
    fn draw_booster_card(&self, ctx: &Ctx, b: usize) {
        let font = &ctx.fonts.main;
        let k = ease_out_back((self.card_t / 0.35).min(1.0));
        draw_rectangle(-1000.0, -1000.0, 3000.0, 4000.0, Color::new(0.06, 0.07, 0.15, 0.5 * (self.card_t / 0.25).min(1.0)));
        let card = card_rect();
        let off = (1.0 - k) * 320.0;
        let cy = card.y + off;
        rrect(card.x + 4.0, cy + 10.0, card.w, card.h, 34.0, Color::new(0.0, 0.0, 0.1, 0.25));
        rrect(card.x, cy, card.w, card.h, 34.0, rgb(255, 250, 240));
        let t = tr(ctx.lang, T::BonusNew);
        text_c_outline(font, t, V_W * 0.5, cy + 66.0, fit_size(font, t, 60.0, card.w - 60.0), rgb(255, 210, 60), rgb(200, 90, 20));
        // Le bouton du bonus, tel qu'il apparaît en jeu, un peu plus grand.
        let face = Rect::new(V_W * 0.5 - 150.0, cy + 120.0, 300.0, 92.0);
        let wob = (self.card_t * 3.0).sin() * 3.0;
        draw_booster_face(ctx, Rect::new(face.x, face.y + wob, face.w, face.h), b, BOOSTER_COLORS[b], false);
        let desc = tr(ctx.lang, [T::BonusUndoDesc, T::BonusSlotDesc, T::BonusMagnetDesc, T::BonusCraneDesc, T::BonusShuffleDesc][b]);
        let h = text_wrap_c(font, desc, V_W * 0.5, cy + 245.0, 27.0, card.w - 70.0, INK);
        text_wrap_c(font, tr(ctx.lang, T::BonusGift), V_W * 0.5, cy + 245.0 + h + 22.0, 23.0, card.w - 100.0, shade(INK, 1.6));
        let r = card_button_rect();
        let r = Rect::new(r.x, r.y + off, r.w, r.h);
        button_face(r, rgb(76, 190, 100), false, 26.0);
        let t = tr(ctx.lang, T::GotIt);
        text_c_outline(font, t, r.x + r.w * 0.5, r.y + r.h * 0.5 - 7.0, fit_size(font, t, 34.0, r.w - 30.0), WHITE, rgb(40, 120, 60));
    }

    /// Défaite : le plateau reste visible, la cause s'éclaire, un panneau en bas propose de reprendre
    /// au dernier moment gagnable, de recommencer ou d'utiliser un bonus.
    fn draw_lose(&self, ctx: &Ctx) {
        let font = &ctx.fonts.main;
        let lang = ctx.lang;
        let k = ease_out_back((self.outcome_t / 0.35).min(1.0));
        let pulse = 0.5 + 0.5 * (self.time * 6.0).sin();
        // La cause, en place.
        let red = Color::new(1.0, 0.3, 0.25, 0.6 + 0.4 * pulse);
        let reason = match self.st.defeat() {
            Some(Defeat::LostSeat(id)) => {
                let p = self.cars[id].pos;
                draw_circle_lines(p.x, p.y, 54.0 + 6.0 * pulse, 5.0, red);
                T::LoseLostSeat
            }
            Some(Defeat::NoMove) => {
                for b in self.st.barrier_states().iter().filter(|b| !b.open) {
                    let p = self.lay.cell_center((b.x, b.y));
                    draw_circle_lines(p.x, p.y, self.lay.cell * 0.55 + 4.0 * pulse, 5.0, red);
                }
                T::LoseNoMove
            }
            _ => {
                for b in self.lay.bays.iter().take(self.st.unlocked) {
                    dashed_rrect(b.x + 2.0, b.y + 2.0, b.w - 4.0, b.h - 4.0, 18.0, 4.0, 10.0, red);
                }
                let (hp, _) = self.lay.crowd.at(self.queue_shift * PERSON_STEP);
                draw_circle_lines(hp.x, hp.y, 18.0 + 4.0 * pulse, 4.0, Color::new(1.0, 0.3, 0.25, 0.9));
                // Le banc, pris : on ne pouvait plus asseoir personne.
                if self.st.bench.is_some() {
                    let b = self.bench_pos();
                    rrect_ring(b.x - 50.0, b.y - 32.0, 100.0, 56.0, 16.0, 4.0, red);
                }
                T::LoseReason
            }
        };
        // Panneau
        let s = lose_sheet();
        let off = (1.0 - k) * 420.0;
        let sy = s.y + off;
        rrect(s.x + 4.0, sy + 8.0, s.w, s.h, 34.0, Color::new(0.0, 0.0, 0.1, 0.3));
        rrect(s.x, sy, s.w, s.h, 34.0, rgb(255, 250, 240));
        let t = tr(lang, T::Jam);
        text_c_outline(font, t, V_W * 0.5, sy + 46.0, fit_size(font, t, 54.0, s.w - 60.0), rgb(255, 120, 100), rgb(140, 30, 30));
        text_wrap_c(font, tr(lang, reason), V_W * 0.5, sy + 82.0, 23.0, s.w - 70.0, INK);
        // Frise des coups : verts tant que la partie restait gagnable, puis le coup fatal.
        let n = self.undo.len();
        if let Some(nr) = self.no_return {
            let shown = n.min(26);
            let first = n - shown;
            let step = ((s.w - 80.0) / shown.max(1) as f32).min(24.0);
            let x0 = V_W * 0.5 - step * (shown as f32 - 1.0) * 0.5;
            for j in first..n {
                let c = vec2(x0 + (j - first) as f32 * step, sy + 164.0);
                let col = if j < nr {
                    rgb(76, 190, 100)
                } else if j == nr {
                    rgb(232, 76, 61)
                } else {
                    rgb(220, 190, 186)
                };
                draw_circle(c.x, c.y, if j == nr { 8.0 } else { 6.0 }, col);
            }
        }
        let (resume, retry, rescue) = lose_buttons();
        let shift = |r: Rect| Rect::new(r.x, r.y + off, r.w, r.h);
        let (resume, retry, rescue) = (shift(resume), shift(retry), shift(rescue));
        let can = self.can_resume(ctx);
        let col = if can { rgb(76, 190, 100) } else { rgb(190, 192, 200) };
        button_face(resume, col, false, 26.0);
        let t = tr(lang, T::ResumeThere);
        let tx = if self.resume_paid() && self.no_return.is_some() { resume.x + resume.w * 0.5 - 22.0 } else { resume.x + resume.w * 0.5 };
        text_c_outline(font, t, tx, resume.y + resume.h * 0.5 - 6.0, fit_size(font, t, 30.0, resume.w - 70.0), WHITE, shade(col, 0.5));
        if self.resume_paid() && self.no_return.is_some() {
            icon_undo(vec2(resume.x + resume.w - 40.0, resume.y + resume.h * 0.5 - 6.0), 30.0, WHITE, 4.0);
        }
        button_face(retry, rgb(90, 150, 240), false, 26.0);
        let t = tr(lang, T::Retry);
        text_c_outline(font, t, retry.x + retry.w * 0.5, retry.y + retry.h * 0.5 - 6.0, fit_size(font, t, 30.0, retry.w - 30.0), WHITE, rgb(40, 80, 150));
        if let Some(b) = self.rescue_booster(ctx) {
            let labels = [tr(lang, T::RescueUndo), tr(lang, T::RescueSlot), tr(lang, T::RescueMagnet), tr(lang, T::RescueCrane), tr(lang, T::Shuffle)];
            button_face(rescue, rgb(250, 180, 50), false, 24.0);
            let t = format!("{} ({})", labels[b], ctx.save.boosters[b]);
            text_c_outline(font, &t, rescue.x + rescue.w * 0.5, rescue.y + rescue.h * 0.5 - 6.0, fit_size(font, &t, 26.0, rescue.w - 30.0), WHITE, rgb(160, 90, 10));
        } else {
            text_c(font, tr(lang, T::NoRescue), V_W * 0.5, rescue.y + rescue.h * 0.5 - 4.0, 22.0, shade(INK, 1.5));
        }
    }

    fn draw_outcome(&self, ctx: &Ctx, o: Outcome) {
        if o == Outcome::Lost {
            self.draw_lose(ctx);
            return;
        }
        let font = &ctx.fonts.main;
        if self.in_tutorial() {
            // Tutoriel : un « Bravo ! », puis l'écran suivant vient seul.
            let k = ease_out_back((self.outcome_t / 0.35).min(1.0));
            let t = tr(ctx.lang, T::Bravo);
            text_c_outline(font, t, V_W * 0.5, 560.0, fit_size(font, t, 96.0, 560.0) * k.max(0.01), rgb(255, 210, 60), rgb(200, 90, 20));
            return;
        }
        let k = ease_out_back((self.outcome_t / 0.35).min(1.0));
        draw_rectangle(-1000.0, -1000.0, 3000.0, 4000.0, Color::new(0.06, 0.07, 0.15, 0.45 * (self.outcome_t / 0.25).min(1.0)));
        let card = Rect::new(80.0, 380.0, 560.0, 590.0);
        let cy = card.y + (1.0 - k) * 300.0;
        rrect(card.x + 4.0, cy + 10.0, card.w, card.h, 34.0, Color::new(0.0, 0.0, 0.1, 0.25));
        rrect(card.x, cy, card.w, card.h, 34.0, rgb(255, 250, 240));
        let (r1, r2, r3) = end_buttons();
        let off = cy - card.y;
        let r1 = Rect::new(r1.x, r1.y + off, r1.w, r1.h);
        let r2 = Rect::new(r2.x, r2.y + off, r2.w, r2.h);
        let r3 = Rect::new(r3.x, r3.y + off, r3.w, r3.h);
        match o {
            Outcome::Won => {
                let t = tr(ctx.lang, T::Bravo);
                text_c_outline(font, t, V_W * 0.5, cy + 80.0, fit_size(font, t, 76.0, 480.0), rgb(255, 210, 60), rgb(200, 90, 20));
                for i in 0..3u8 {
                    let t = ((self.outcome_t - 0.25 - i as f32 * 0.15) / 0.3).clamp(0.0, 1.0);
                    let s = ease_out_back(t);
                    let c = vec2(V_W * 0.5 + (i as f32 - 1.0) * 90.0, cy + 165.0 - if i == 1 { 14.0 } else { 0.0 });
                    icon_star(c + vec2(2.0, 4.0), 40.0 * s, Color::new(0.0, 0.0, 0.0, 0.15));
                    let got = i < self.stars;
                    icon_star(c, 40.0 * s, if got { rgb(255, 200, 40) } else { rgb(222, 218, 208) });
                }
                if self.star_gain > 0 {
                    let a = ((self.outcome_t - 0.8) / 0.3).clamp(0.0, 1.0);
                    let c = vec2(V_W * 0.5 + 168.0, cy + 150.0);
                    icon_star(c, 16.0, alpha(rgb(255, 200, 40), a));
                    text_c(font, &format!("+{}", self.star_gain), c.x + 32.0, c.y, 30.0, alpha(rgb(214, 128, 20), a));
                }
                // Règles des 2e et 3e étoiles, cochées ou non.
                let rules = [
                    (tr(ctx.lang, T::Star2Rule).to_string(), !self.boosted),
                    (
                        match self.level.par_or_open() {
                            1 => tr(ctx.lang, T::Star3RuleOne).to_string(),
                            par => fill(tr(ctx.lang, T::Star3Rule), &[&par.to_string()]),
                        },
                        self.stars >= 3,
                    ),
                ];
                for (k, (txt, ok)) in rules.iter().enumerate() {
                    let y = cy + 228.0 + k as f32 * 34.0;
                    let size = fit_size(font, txt, 24.0, 400.0);
                    let w = text_size(font, txt, size).x;
                    let x = V_W * 0.5 - (w + 40.0) * 0.5;
                    icon_star(vec2(x + 12.0, y), 12.0, if *ok { rgb(255, 200, 40) } else { rgb(205, 200, 190) });
                    text_c(font, txt, x + 40.0 + w * 0.5, y, size, if *ok { INK } else { shade(INK, 1.8) });
                }
                let gift = match self.gift {
                    WinGift::Unlocked(b) => Some((fill(tr(ctx.lang, T::BonusUnlocked), &[booster_name(ctx.lang, b)]), BOOSTER_COLORS[b])),
                    WinGift::Reward(b) => Some((fill(tr(ctx.lang, T::BonusWon), &[booster_name(ctx.lang, b)]), INK)),
                    WinGift::Star => Some((tr(ctx.lang, T::ReserveStar).to_string(), rgb(214, 128, 20))),
                    WinGift::None => None,
                };
                // Défi : le premier essai (et son étoile), ou l'essai de la première victoire ; le code du niveau.
                let defi = match self.kind {
                    PlayKind::Defi(day) => ctx.save.defi_day(day).map(|d| {
                        if self.defi_first {
                            fill(tr(ctx.lang, T::DefiFirstTryBonus), &[&bouchon::defi::DEFI_FIRST_TRY_STARS.to_string()])
                        } else if d.first_try() {
                            tr(ctx.lang, T::DefiFirstTry).to_string()
                        } else {
                            fill(tr(ctx.lang, T::DefiWonIn), &[&d.won_at.to_string()])
                        }
                    }),
                    _ => None,
                };
                let gift_y = if defi.is_some() { cy + 330.0 } else { cy + 316.0 };
                if let Some(t) = &defi {
                    text_c(font, t, V_W * 0.5, cy + 296.0, fit_size(font, t, 26.0, 480.0), rgb(40, 120, 60));
                    let code = fill(tr(ctx.lang, T::DefiCode), &[&bouchon::defi::code(&self.level)]);
                    text_c(font, &code, V_W * 0.5, cy + 556.0, 20.0, shade(INK, 1.8));
                }
                if let Some((t, col)) = gift {
                    text_c(font, &t, V_W * 0.5, gift_y, fit_size(font, &t, 26.0, 480.0), col);
                }
                button_face(r1, rgb(76, 190, 100), false, 26.0);
                let t = tr(ctx.lang, if self.is_defi() { T::DefiShare } else { T::Next });
                text_c_outline(font, t, r1.x + r1.w * 0.5, r1.y + r1.h * 0.5 - 7.0, fit_size(font, t, 36.0, r1.w - 30.0), WHITE, rgb(40, 120, 60));
                button_face(r2, rgb(150, 160, 190), false, 26.0);
                let t = tr(ctx.lang, if self.is_defi() { T::DefiCalendar } else { T::Menu });
                text_c_outline(font, t, r2.x + r2.w * 0.5, r2.y + r2.h * 0.5 - 7.0, fit_size(font, t, 30.0, r2.w - 30.0), WHITE, rgb(80, 90, 120));
                button_face(r3, rgb(90, 150, 240), false, 26.0);
                let t = tr(ctx.lang, T::Replay);
                icon_restart(vec2(r3.x + 34.0, r3.y + r3.h * 0.5 - 6.0), 30.0, WHITE, 4.5);
                text_c_outline(font, t, r3.x + r3.w * 0.5 + 16.0, r3.y + r3.h * 0.5 - 7.0, fit_size(font, t, 30.0, r3.w - 76.0), WHITE, rgb(40, 80, 150));
            }
            Outcome::Lost => {}
        }
    }
}

const HOP_TIME: f32 = 0.24;
/// Couleurs des boutons de bonus.
pub const BOOSTER_COLORS: [Color; BOOSTERS] = [
    Color::new(90.0 / 255.0, 160.0 / 255.0, 240.0 / 255.0, 1.0),
    Color::new(250.0 / 255.0, 180.0 / 255.0, 50.0 / 255.0, 1.0),
    Color::new(236.0 / 255.0, 90.0 / 255.0, 120.0 / 255.0, 1.0),
    Color::new(38.0 / 255.0, 166.0 / 255.0, 146.0 / 255.0, 1.0),
    Color::new(150.0 / 255.0, 104.0 / 255.0, 220.0 / 255.0, 1.0),
];
/// Clés des conseils « bonus déjà présenté ».
const BOOSTER_KEYS: [&str; BOOSTERS] = ["bonus_undo", "bonus_slot", "bonus_magnet", "bonus_crane", "bonus_shuffle"];

/// Nom d'un bonus.
pub fn booster_name(lang: Lang, b: usize) -> &'static str {
    tr(lang, [T::Undo, T::PlusSlot, T::Magnet, T::Crane, T::Shuffle][b])
}

/// Icône d'un bonus, dans un carré de côté `s`.
fn booster_icon(b: usize, c: Vec2, s: f32) {
    match b {
        B_UNDO => icon_undo(c, s, WHITE, s * 0.125),
        B_SLOT => icon_plus(c + vec2(-2.0, 0.0), s * 0.8, WHITE, s * 0.175),
        B_MAGNET => icon_magnet(c, s * 1.05, WHITE, rgb(200, 210, 230)),
        B_CRANE => icon_crane(c, s, WHITE, s * 0.12),
        _ => icon_shuffle(c, s, WHITE, s * 0.12),
    }
}

/// Face d'un bouton de bonus. Large (boutique, cartes) : l'icône à gauche et le nom à droite. Étroite (la
/// barre de jeu, cinq boutons) : l'icône en haut et le nom dessous.
pub fn draw_booster_face(ctx: &Ctx, r: Rect, b: usize, col: Color, pressed: bool) {
    let font = &ctx.fonts.main;
    let name = booster_name(ctx.lang, b);
    button_face(r, col, pressed, 22.0);
    let dy = button_content_dy(pressed);
    if r.w < 180.0 {
        booster_icon(b, vec2(r.x + r.w * 0.5, r.y + r.h * 0.36 + dy), 36.0);
        let sz = fit_size(font, name, 22.0, r.w - 14.0);
        text_c_outline(font, name, r.x + r.w * 0.5, r.y + r.h * 0.76 + dy, sz, WHITE, shade(col, 0.5));
        return;
    }
    booster_icon(b, vec2(r.x + 40.0, r.y + r.h * 0.5 + dy), 40.0);
    let sz = fit_size(font, name, 24.0 * (r.h / 72.0).min(1.3), r.w - 92.0);
    text_c_outline(font, name, r.x + r.w * 0.5 + 22.0, r.y + r.h * 0.5 + dy, sz, WHITE, shade(col, 0.5));
}

/// Carte d'un nouveau bonus (assez haute pour la description de Mélanger, la plus longue).
fn card_rect() -> Rect {
    Rect::new(70.0, 250.0, 580.0, 700.0)
}

fn card_button_rect() -> Rect {
    let c = card_rect();
    Rect::new(150.0, c.y + c.h - 110.0, 420.0, 80.0)
}

/// Mélanger tiré au hasard (si `SHUFFLE_CHOSEN` est faux) : une permutation des couleurs entre véhicules du
/// parking de même taille. Renvoie les nouvelles couleurs des véhicules qui changent.
fn random_shuffle(st: &GameState) -> Vec<(usize, u8)> {
    let mut out = Vec::new();
    for k in [Kind::Car, Kind::Van, Kind::Bus] {
        let ids: Vec<usize> = st.vehicles.iter().filter(|v| v.state == VState::Lot && v.kind == k).map(|v| v.id).collect();
        let mut cols: Vec<u8> = ids.iter().map(|&i| st.vehicles[i].color).collect();
        for i in (1..cols.len()).rev() {
            let j = rand::gen_range(0, i + 1);
            cols.swap(i, j);
        }
        out.extend(ids.iter().zip(&cols).filter(|(&id, &c)| c != st.vehicles[id].color).map(|(&id, &c)| (id, c)));
    }
    out
}

/// Un mélange au hasard peut-il changer quelque chose ? (deux couleurs au moins parmi des véhicules du parking
/// de même taille)
fn can_shuffle(st: &GameState) -> bool {
    [Kind::Car, Kind::Van, Kind::Bus].into_iter().any(|k| {
        let mut cols = st.vehicles.iter().filter(|v| v.state == VState::Lot && v.kind == k).map(|v| v.color);
        cols.next().is_some_and(|c0| cols.any(|c| c != c0))
    })
}

fn lateral_of(person: usize) -> f32 {
    let base = [0.0, -12.5, 12.5][person % 3];
    let jitter = (((person.wrapping_mul(2654435761)) >> 7) % 7) as f32 - 3.0;
    base + jitter * 0.7
}

fn slot_dims(cells: i32) -> (f32, f32) {
    match cells {
        1 => (74.0, 52.0),
        2 => (98.0, 52.0),
        _ => (116.0, 52.0),
    }
}

fn confetti_part(p: Vec2, c: Color, v: Vec2) -> Particle {
    Particle {
        pos: p,
        vel: v,
        life: 0.0,
        max: rand::gen_range(0.8, 1.6),
        color: shade(c, rand::gen_range(0.9, 1.2)),
        size: rand::gen_range(8.0, 14.0),
        rot: rand::gen_range(0.0, 6.0),
        spin: rand::gen_range(-12.0, 12.0),
        confetti: true,
        shape: 0,
    }
}

/// Barrière jouet sur une case : poteaux, barre rayée de sa couleur, et un disque avec le nombre de
/// départs pleins qui manquent. `lift` va de 0 (fermée) à 1 (levée, effacée).
fn draw_barrier(font: &Font, c: Vec2, cell: f32, color: u8, left: u32, lift: f32, symbols: bool) {
    let col = palette(color);
    let a = 1.0 - lift;
    let hw = cell * 0.4;
    let post = Color::new(0.18, 0.2, 0.28, a);
    // Ombre de la barre fermée
    if lift == 0.0 {
        rrect(c.x - hw, c.y - cell * 0.06, 2.0 * hw, cell * 0.2, cell * 0.08, Color::new(0.0, 0.0, 0.1, 0.25));
    }
    // La barre pivote autour du poteau gauche.
    let xf = Xf::new(vec2(c.x - hw, c.y - cell * 0.04), -lift * 1.35, 1.0);
    let len = 2.0 * hw;
    let th = cell * 0.22;
    rrect_xf(&xf, len * 0.5, 0.0, len, th, th * 0.45, alpha(shade(col, 0.7), a));
    rrect_xf(&xf, len * 0.5, -1.0, len - 3.0, th - 4.0, th * 0.4, alpha(col, a));
    for k in [1.0f32, 3.0] {
        rrect_xf(&xf, len * (k + 0.5) / 4.0, -1.0, len / 4.0 - 3.0, th - 5.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.9 * a));
    }
    draw_circle(c.x - hw, c.y - cell * 0.04, cell * 0.09, post);
    draw_circle(c.x + hw, c.y - cell * 0.04, cell * 0.06, alpha(post, a * (1.0 - lift)));
    // Disque : départs qui manquent
    if lift < 0.05 {
        let p = vec2(c.x, c.y - cell * 0.04);
        draw_circle(p.x, p.y + 2.0, cell * 0.21, Color::new(0.0, 0.0, 0.1, 0.25));
        draw_circle(p.x, p.y, cell * 0.21, WHITE);
        draw_circle(p.x, p.y, cell * 0.175, col);
        text_c_outline(font, &left.to_string(), p.x, p.y, cell * 0.27, WHITE, shade(col, 0.45));
        if symbols {
            symbol(p + vec2(cell * 0.3, -cell * 0.24), cell * 0.07, color, WHITE, 0.0);
        }
    }
}

pub fn home_rect() -> Rect {
    Rect::new(16.0, 14.0, 64.0, 60.0)
}

pub fn restart_rect() -> Rect {
    Rect::new(V_W - 80.0, 14.0, 64.0, 60.0)
}

/// La barre de bonus : cinq boutons (v0.6).
fn booster_rect(b: usize) -> Rect {
    let (margin, gap) = (14.0, 10.0);
    let w = (V_W - 2.0 * margin - (BOOSTERS - 1) as f32 * gap) / BOOSTERS as f32;
    Rect::new(margin + b as f32 * (w + gap), 1178.0, w, 86.0)
}

/// L'ampoule de l'indice, à gauche de Recommencer.
fn hint_rect() -> Rect {
    Rect::new(V_W - 156.0, 14.0, 64.0, 60.0)
}

/// Carte de l'indice : un peu plus haute que celle d'un bonus.
fn hint_card_rect() -> Rect {
    Rect::new(60.0, 250.0, V_W - 120.0, 700.0)
}

/// « Prendre l'indice », « Pas maintenant ».
fn hint_buttons() -> (Rect, Rect) {
    let c = hint_card_rect();
    (Rect::new(150.0, c.y + c.h - 196.0, 420.0, 80.0), Rect::new(190.0, c.y + c.h - 100.0, 340.0, 70.0))
}

fn lose_sheet() -> Rect {
    Rect::new(16.0, 862.0, V_W - 32.0, 410.0)
}

/// Reprendre là, Recommencer, bonus de secours.
fn lose_buttons() -> (Rect, Rect, Rect) {
    let s = lose_sheet();
    let w = (s.w - 64.0) * 0.5;
    (Rect::new(s.x + 24.0, s.y + 192.0, w, 84.0), Rect::new(s.x + s.w - 24.0 - w, s.y + 192.0, w, 84.0), Rect::new(s.x + 24.0, s.y + 296.0, s.w - 48.0, 74.0))
}

/// Carte de victoire : Suivant, puis Menu et Rejouer côte à côte.
fn end_buttons() -> (Rect, Rect, Rect) {
    let y2 = 380.0 + 360.0 + 96.0;
    (Rect::new(150.0, 380.0 + 360.0, 420.0, 76.0), Rect::new(150.0, y2, 205.0, 64.0), Rect::new(365.0, y2, 205.0, 64.0))
}

pub fn round_button(r: Rect, col: Color, pressed: bool) {
    button_face(r, col, pressed, 20.0);
}

pub fn draw_backdrop(view: Rect) {
    draw_backdrop_to(view, CROWD_BOTTOM);
}

/// Fond : herbe, et place piétonne jusqu'à `crowd_bottom`.
pub fn draw_backdrop_to(view: Rect, crowd_bottom: f32) {
    // Herbe partout, place piétonne en haut.
    draw_rectangle(view.x, view.y, view.w, view.h, grass());
    let step = 48.0;
    let mut y = (view.y / step).floor() * step;
    while y < view.y + view.h {
        let mut x = (view.x / step).floor() * step;
        while x < view.x + view.w {
            if (((x / step) as i32 + (y / step) as i32) & 1) == 0 {
                draw_rectangle(x, y, step, step, grass_dark());
            }
            x += step;
        }
        y += step;
    }
    rrect(14.0, CROWD_TOP - 6.0, V_W - 28.0, crowd_bottom - CROWD_TOP + 6.0, 30.0, shade(plaza(), 0.92));
    rrect(18.0, CROWD_TOP - 2.0, V_W - 36.0, crowd_bottom - CROWD_TOP - 4.0, 28.0, plaza());
}

/// Bandeau de conseil, en haut de la place piétonne ; remonté au besoin pour finir avant `max_bottom`
/// (sans passer sous le titre).
fn draw_banner(font: &Font, text: &str, top: f32, max_bottom: f32, a: f32) {
    let size = 24.0;
    let max_w = 600.0;
    // Coupe en lignes
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for w in text.split(' ') {
        let cand = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
        if text_size(font, &cand, size).x > max_w && !cur.is_empty() {
            lines.push(cur);
            cur = w.to_string();
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    let h = lines.len() as f32 * 32.0 + 20.0;
    let y = top.min(max_bottom - h).max(96.0);
    rrect(V_W * 0.5 - max_w * 0.5 - 20.0, y, max_w + 40.0, h, 18.0, Color::new(0.1, 0.12, 0.22, 0.86 * a));
    for (i, l) in lines.iter().enumerate() {
        text_c(font, l, V_W * 0.5, y + 26.0 + i as f32 * 32.0, size, Color::new(1.0, 1.0, 1.0, a));
    }
}

fn draw_garage(font: &Font, center: Vec2, cell: f32, dir: Dir, remaining: usize, next: Option<u8>) {
    let s = cell * 0.86;
    let xf = Xf::new(center, dir.angle(), 1.0);
    soft_shadow_rrect(&xf, s, s, s * 0.2, 1.0);
    let wall = if remaining > 0 { rgb(232, 214, 186) } else { rgb(190, 190, 196) };
    rrect_xf(&xf, 0.0, 0.0, s, s, s * 0.2, shade(wall, 0.7));
    rrect_xf(&xf, 0.0, -1.0, s - 5.0, s - 6.0, s * 0.18, wall);
    // Toit en tuiles (bandes)
    let roof = if remaining > 0 { rgb(214, 94, 70) } else { rgb(150, 150, 160) };
    rrect_xf(&xf, 0.0, s * 0.1, s * 0.86, s * 0.6, s * 0.12, roof);
    for k in 0..3 {
        rrect_xf(&xf, 0.0, s * (-0.1 + 0.18 * k as f32 + 0.08), s * 0.86, s * 0.04, 1.0, shade(roof, 0.82));
    }
    // Porte (côté sortie, en haut du repère local)
    rrect_xf(&xf, 0.0, -s * 0.36, s * 0.62, s * 0.2, s * 0.06, rgb(40, 40, 52));
    if let Some(c) = next {
        // Le capot de la prochaine voiture dépasse de la porte.
        rrect_xf(&xf, 0.0, -s * 0.4, s * 0.5, s * 0.14, s * 0.06, palette(c));
        rrect_xf(&xf, 0.0, -s * 0.43, s * 0.32, s * 0.05, 1.0, Color::new(1.0, 1.0, 1.0, 0.45));
    }
    // Compteur
    if remaining > 0 {
        let f = vec2(center.x, center.y);
        draw_circle(f.x, f.y + s * 0.08, s * 0.24, Color::new(1.0, 1.0, 1.0, 0.95));
        draw_circle_lines(f.x, f.y + s * 0.08, s * 0.24, 2.5, roof);
        text_c(font, &format!("{remaining}"), f.x, f.y + s * 0.08, s * 0.34, roof);
    }
}

/// Forme associée à une couleur (accessibilité daltoniens).
pub fn symbol(c: Vec2, r: f32, color_idx: u8, col: Color, rot: f32) {
    let xf = Xf::new(c, rot, 1.0);
    match color_idx % 8 {
        0 => draw_circle(c.x, c.y, r, col),
        1 => tri_xf(&xf, (0.0, -r * 1.15), (r * 1.05, r * 0.75), (-r * 1.05, r * 0.75), col),
        2 => rrect_xf(&xf, 0.0, 0.0, r * 1.7, r * 1.7, r * 0.2, col),
        3 => {
            let pts = [xf.p(0.0, -r * 1.25), xf.p(r * 1.0, 0.0), xf.p(0.0, r * 1.25), xf.p(-r * 1.0, 0.0)];
            fill_convex(&pts, col);
        }
        4 => icon_star(c, r * 1.35, col),
        5 => draw_poly(c.x, c.y, 6, r * 1.1, rot.to_degrees(), col),
        6 => {
            rrect_xf(&xf, 0.0, 0.0, r * 2.0, r * 0.7, 1.0, col);
            rrect_xf(&xf, 0.0, 0.0, r * 0.7, r * 2.0, 1.0, col);
        }
        _ => {
            // cœur
            circle_xf(&xf, -r * 0.48, -r * 0.25, r * 0.58, col);
            circle_xf(&xf, r * 0.48, -r * 0.25, r * 0.58, col);
            tri_xf(&xf, (-r * 1.02, -r * 0.05), (r * 1.02, -r * 0.05), (0.0, r * 1.05), col);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bouchon::logic::{LevelDef, VehicleDef};

    fn level(w: i32, h: i32) -> LevelDef {
        LevelDef { w, h, vehicles: vec![VehicleDef { x: 0, y: 0, dir: 0, kind: 0, color: 0 }], garages: vec![], slots: 5, locked: 2, queue: vec![0; 4], tier: 0, ..Default::default() }
    }

    #[test]
    fn exit_routes_reach_their_bay_from_everywhere() {
        for (w, h) in [(3, 3), (6, 7), (8, 9)] {
            let lay = Layout::new(&level(w, h));
            for x in 0..w {
                for y in 0..h {
                    for dir in Dir::ALL {
                        for slot in 0..lay.bays.len() {
                            let from = lay.cell_center((x, y));
                            let path = lay.exit_route(from, dir, slot);
                            let (start, _) = path.at(0.0);
                            let (end, tan) = path.at(path.len());
                            assert!(start.distance(from) < 1.0, "départ {w}x{h} {x},{y} {dir:?} {slot}");
                            assert!(end.distance(lay.bay_center(slot)) < 1.0, "arrivée {w}x{h} {x},{y} {dir:?} {slot}");
                            assert!(tan.y < 0.0, "le véhicule doit arriver en montant");
                            // Jamais à travers le parking, sauf sur sa propre voie de sortie au départ.
                            let lot = lay.lot;
                            let inner = Rect::new(lot.x + 1.0, lot.y + 1.0, lot.w - 2.0, lot.h - 2.0);
                            let mut s = 0.0;
                            let mut left_lot = false;
                            while s < path.len() {
                                let (p, _) = path.at(s);
                                if !inner.contains(p) {
                                    left_lot = true;
                                } else {
                                    assert!(!left_lot, "retour dans le parking {w}x{h} {x},{y} {dir:?} {slot} à {p:?}");
                                }
                                s += 4.0;
                            }
                            assert!(path.len() < 3000.0);
                        }
                    }
                }
            }
        }
    }

    /// La victoire est acquise dès le dernier coup, avant que les voyageurs montent ; jamais avant ce coup, ni si
    /// quelqu'un n'a pas de siège.
    #[test]
    fn la_victoire_est_acquise_des_le_dernier_coup() {
        let mut st = GameState::new(&level(3, 3));
        assert!(!victoire_acquise(&st));
        assert!(matches!(st.tap(0), TapResult::Exit { .. }));
        assert!(!st.is_won(), "personne n'est encore monté");
        assert!(victoire_acquise(&st));
        assert!(!st.is_won(), "la partie elle-même n'avance pas");

        let mut st = GameState::new(&LevelDef { queue: vec![1; 4], ..level(3, 3) });
        st.tap(0);
        assert!(!victoire_acquise(&st), "aucun voyageur de la couleur du véhicule");
    }

    /// Une victoire quittée tôt compte comme une victoire affichée ; le tutoriel et la démonstration ne comptent pas.
    #[test]
    fn une_victoire_quittee_tot_est_comptee() {
        let mut s = SaveData::default();
        assert!(compter_victoire(&mut s, PlayKind::Campaign(0), 3, 0, ""));
        assert_eq!((s.wins, s.stars_earned, s.level_stars(0)), (1, 3, 3));

        s.defi_attempt(27);
        assert!(compter_victoire(&mut s, PlayKind::Defi(27), 3, 0, "3725"));
        let d = s.defi_day(27).unwrap();
        assert!(d.won() && d.first_try());
        assert_eq!(s.wins, 2);

        let n = s.endless();
        assert!(compter_victoire(&mut s, PlayKind::Endless(n), 2, 0, ""));
        assert_eq!((s.wins, s.endless()), (3, n + 1));

        assert!(!compter_victoire(&mut s, PlayKind::Tutorial(0), 3, 0, ""));
        assert!(!compter_victoire(&mut s, PlayKind::Endless(0), 3, 0, ""));
        assert_eq!(s.wins, 3);
    }

    #[test]
    fn crowd_path_is_long_enough() {
        let p = crowd_path(9);
        assert!(p.len() / PERSON_STEP > 400.0, "capacité {}", p.len() / PERSON_STEP);
        assert_eq!(crowd_bottom(9), CROWD_BOTTOM);
        for people in [4usize, 8, 100, 168, 260, 400, 700] {
            let rows = crowd_rows(people);
            assert!(crowd_path(rows).len() / PERSON_STEP >= (people as f32).min(600.0), "{people} passagers, {rows} rangées");
        }
        let (front, _) = p.at(0.0);
        assert!((front.x - V_W * 0.5).abs() < 1.0);
    }
}
