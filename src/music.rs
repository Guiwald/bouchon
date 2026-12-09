//! Musique de *Bouchon !* : boucles et notes synthétisées par le code, et leur mélange.
//!
//! Les choix et leurs raisons sont dans `docs/idees/musique.md`. Ce module ne dépend pas de macroquad :
//! `sfx.rs` charge les sons, puis applique à chaque image les volumes que [`Mix`] calcule.
//!
//! - [`N_LOOPS`] boucles sur la même horloge : les percussions (deux mesures), le tic-tac de l'alerte (une
//!   mesure), les quatre accords en majeur et en mineur (une mesure chacun), et le thème des menus (huit
//!   mesures à son propre tempo, [`LOOP_MENU`]). Elles partent ensemble et
//!   ne s'arrêtent jamais : seul leur volume change.
//! - Des notes de clochette ([`BELLS`]) : une par départ de véhicule.
//!
//! Chaque note est rendue seule et ajoutée dans la boucle modulo sa longueur : la fin d'une note qui déborde
//! revient au début, et la boucle se raccorde sans saut.

use std::sync::OnceLock;

// ---------------------------------------------------------------------------------------------------
// Réglages, à retoucher à l'oreille
// ---------------------------------------------------------------------------------------------------

/// Fréquence d'échantillonnage : celle du mixeur de quad-snd, qui n'a donc rien à rééchantillonner.
pub const RATE: u32 = 44100;
/// Tempo, en battements par minute.
pub const BPM: u32 = 100;
/// Transposition de toute la musique, en demi-tons (0 : sol majeur).
pub const TRANSPOSE: i32 = 0;
/// Volume général de la musique. Les bruitages vont jusqu'à 0,8 : la musique reste dessous.
pub const VOLUME: f32 = 0.32;
/// Niveaux relatifs des couches. Percussions, tic-tac et accords ont gagné 5 dB à la 1.1.0 (×1,8) : graves,
/// ils se perdaient sur un haut-parleur de téléphone, 11 dB sous les « pops » (`docs/idees/musique.md`, §9).
pub const PERC_LEVEL: f32 = 1.8;
pub const TICK_LEVEL: f32 = 2.5;
pub const HARM_LEVEL: f32 = 1.8;
pub const BELL_LEVEL: f32 = 1.1;
/// Durée du fondu du réglage Musique, de plein volume à zéro (s).
pub const FADE: f32 = 0.3;
/// Durée du passage en couleur d'alerte, et du retour (s).
pub const DANGER_FADE: f32 = 0.15;
/// Durée du fondu d'un accord au suivant, après un départ (s).
pub const CHORD_FADE: f32 = 0.2;
/// En jeu, sans départ depuis `IDLE_SECS`, la grille d'accords avance seule, puis toutes les `IDLE_BARS`
/// mesures, en fondus de `IDLE_CHORD_FADE` : la musique ne tourne pas sur un seul accord (v0.4.1).
pub const IDLE_SECS: f32 = 5.0;
pub const IDLE_BARS: f32 = 2.0;
pub const IDLE_CHORD_FADE: f32 = 0.8;
/// Le thème des menus (v0.4.1) : son volume relatif, son tempo, et le fondu entre lui et la musique de jeu.
pub const MENU_LEVEL: f32 = 1.2;
pub const MENU_BPM: u32 = 90;
pub const MENU_FADE: f32 = 0.8;
/// Volume pendant l'écran de victoire ou de défaite (fraction du volume normal).
pub const DUCK: f32 = 0.4;
/// Délai entre le départ d'un véhicule et sa note de clochette (s) : juste après le klaxon.
pub const BELL_DELAY: f32 = 0.3;

// ---------------------------------------------------------------------------------------------------
// Harmonie
// ---------------------------------------------------------------------------------------------------

/// Échantillons par croche.
pub const EIGHTH: usize = (RATE * 30 / BPM) as usize;
/// Échantillons par mesure (4/4).
pub const BAR: usize = 8 * EIGHTH;
/// Nombre d'accords de la grille.
pub const CHORDS: usize = 4;

/// Durée d'un battement (s) : la pulsation de l'alerte suit ce rythme.
pub fn beat_secs() -> f32 {
    60.0 / BPM as f32
}

fn bar_secs() -> f32 {
    4.0 * beat_secs()
}

/// Un accord : sa basse et trois notes piquées (numéros MIDI, 60 = do 4).
struct Chord {
    bass: i32,
    notes: [i32; 3],
}

/// Sol, mi mineur, do, ré (I–vi–IV–V).
const MAJOR: [Chord; CHORDS] = [
    Chord { bass: 43, notes: [59, 62, 67] },
    Chord { bass: 40, notes: [59, 64, 67] },
    Chord { bass: 48, notes: [60, 64, 67] },
    Chord { bass: 50, notes: [57, 62, 66] },
];

/// La couleur d'alerte : sol mineur, mi bémol, do mineur, ré 7.
const MINOR: [Chord; CHORDS] = [
    Chord { bass: 43, notes: [58, 62, 67] },
    Chord { bass: 39, notes: [58, 63, 67] },
    Chord { bass: 48, notes: [60, 63, 67] },
    Chord { bass: 50, notes: [57, 60, 66] },
];

/// La mélodie des départs, en majeur puis en mineur. Sur l'accord `c`, un départ sonne la note `c` ou
/// `c + 4`, en alternant d'un tour de grille à l'autre. Chaque note appartient à son accord.
const MELODY: [[i32; 8]; 2] = [[79, 71, 76, 74, 71, 76, 79, 78], [79, 70, 75, 74, 70, 75, 79, 78]];

/// Les notes de clochette à préparer (avant transposition).
pub const BELLS: [i32; 7] = [70, 71, 74, 75, 76, 78, 79];

fn freq(midi: i32) -> f32 {
    440.0 * 2f32.powf((midi + TRANSPOSE - 69) as f32 / 12.0)
}

// ---------------------------------------------------------------------------------------------------
// Les boucles
// ---------------------------------------------------------------------------------------------------

pub const LOOP_PERC: usize = 0;
pub const LOOP_TICK: usize = 1;
/// Le thème des menus, après les huit boucles d'accords.
pub const LOOP_MENU: usize = 2 + 2 * CHORDS;
pub const N_LOOPS: usize = LOOP_MENU + 1;

/// Indice de la boucle d'un accord, en majeur ou en mineur.
pub const fn loop_harm(minor: bool, chord: usize) -> usize {
    2 + minor as usize * CHORDS + chord
}

/// Rend une boucle (mono, à [`RATE`]). Sa longueur est un nombre entier de mesures.
pub fn render_loop(i: usize) -> Vec<f32> {
    match i {
        LOOP_PERC => perc_loop(),
        LOOP_TICK => tick_loop(),
        LOOP_MENU => {
            let mut buf = menu_buffer();
            for bar in 0..MENU_BARS {
                render_menu_bar(&mut buf, bar);
            }
            buf
        }
        _ => {
            let k = i - 2;
            harm_loop(k >= CHORDS, k % CHORDS)
        }
    }
}

/// Rend une note de clochette ([`BELLS`]`[i]`).
pub fn render_bell(i: usize) -> Vec<f32> {
    let f = freq(BELLS[i]);
    let dur = 1.5;
    let n = secs(dur);
    let mut out = vec![0.0; n];
    let tab = table();
    // Une phase par partiel : les rapports 2,76 et 5,4 ne sont pas entiers (voir `Partial`).
    let (mut p1, mut p2, mut p3) = (Partial::new(f), Partial::new(f * 2.76), Partial::new(f * 5.4));
    let (mut e1, mut e2, mut e3) = (1.0f32, 1.0f32, 1.0f32);
    let (d1, d2, d3) = (decay(0.55), decay(0.16), decay(0.06));
    let attack = secs(0.002) as f32;
    let tail = secs(0.04);
    for (k, o) in out.iter_mut().enumerate() {
        let a = (k as f32 / attack).min(1.0) * ((n - k) as f32 / tail as f32).min(1.0);
        *o = (p1.next(tab) * e1 + 0.35 * p2.next(tab) * e2 + 0.12 * p3.next(tab) * e3) * a * 0.42;
        e1 *= d1;
        e2 *= d2;
        e3 *= d3;
    }
    out
}

/// Basse : (croche, intervalle en demi-tons, durée en croches, force).
type BassNote = (usize, i32, f32, f32);

/// Majeur : une basse qui sautille (« boum… ba boum… ba »).
const BASS_MAJOR: [BassNote; 4] = [(0, 0, 1.6, 1.0), (3, 7, 0.9, 0.7), (4, 0, 1.6, 0.9), (7, 12, 0.8, 0.6)];
/// Alerte : des croches régulières qui martèlent.
const BASS_MINOR: [BassNote; 8] = [
    (0, 0, 0.8, 1.0),
    (1, 0, 0.8, 0.55),
    (2, 0, 0.8, 0.75),
    (3, 0, 0.8, 0.55),
    (4, 0, 0.8, 0.9),
    (5, 0, 0.8, 0.55),
    (6, 0, 0.8, 0.75),
    (7, 12, 0.8, 0.6),
];
/// Accords piqués sur les contretemps : (croche, force).
const PLUCKS: [(usize, f32); 4] = [(1, 0.9), (3, 0.7), (5, 0.85), (7, 0.7)];

fn harm_loop(minor: bool, chord: usize) -> Vec<f32> {
    let mut buf = vec![0.0; BAR];
    let c = if minor { &MINOR[chord] } else { &MAJOR[chord] };
    let bass_notes: &[BassNote] = if minor { &BASS_MINOR } else { &BASS_MAJOR };
    for &(pos, interval, len, vel) in bass_notes {
        bass(&mut buf, pos * EIGHTH, c.bass + interval, (len * EIGHTH as f32) as usize, vel);
    }
    for &(pos, vel) in &PLUCKS {
        for &n in &c.notes {
            pluck(&mut buf, pos * EIGHTH, n, vel);
        }
    }
    buf
}

// ---------------------------------------------------------------------------------------------------
// Le thème des menus
// ---------------------------------------------------------------------------------------------------

/// Échantillons par croche et par mesure du thème des menus.
pub const MENU_EIGHTH: usize = (RATE * 30 / MENU_BPM) as usize;
pub const MENU_BAR: usize = 8 * MENU_EIGHTH;
/// Mesures du thème.
pub const MENU_BARS: usize = 8;

/// Les accords du thème, mesure par mesure : (croche de début dans la mesure, basse, nappe). Sol, mi mineur,
/// do, ré, sol, mi mineur, la mineur puis ré, sol.
const MENU_CHORDS: [&[(usize, i32, [i32; 3])]; MENU_BARS] = [
    &[(0, 43, [55, 59, 62])],
    &[(0, 40, [55, 59, 64])],
    &[(0, 48, [55, 60, 64])],
    &[(0, 50, [54, 57, 62])],
    &[(0, 43, [55, 59, 62])],
    &[(0, 40, [55, 59, 64])],
    &[(0, 45, [57, 60, 64]), (4, 50, [54, 57, 62])],
    &[(0, 43, [55, 59, 62])],
];

/// La mélodie du thème : (croche depuis le début du thème, note, durée en croches).
const MENU_MELODY: [(usize, i32, usize); 25] = [
    (0, 71, 2),
    (2, 74, 2),
    (4, 79, 4),
    (8, 76, 2),
    (10, 74, 1),
    (11, 71, 1),
    (12, 67, 4),
    (16, 76, 2),
    (18, 79, 2),
    (20, 76, 2),
    (22, 72, 2),
    (24, 74, 6),
    (30, 69, 2),
    (32, 71, 2),
    (34, 74, 2),
    (36, 79, 2),
    (38, 81, 2),
    (40, 83, 2),
    (42, 79, 2),
    (44, 76, 4),
    (48, 72, 2),
    (50, 76, 2),
    (52, 74, 2),
    (54, 78, 2),
    (56, 79, 6),
];

/// Le thème, vide : [`render_menu_bar`] le remplit mesure par mesure (le jeu étale ce calcul sur plusieurs
/// images).
pub fn menu_buffer() -> Vec<f32> {
    vec![0.0; MENU_BARS * MENU_BAR]
}

/// Ajoute au thème les notes qui commencent dans la mesure `bar` : nappe, basse, mélodie, et un shaker léger
/// (pas de grosse caisse : le menu respire).
pub fn render_menu_bar(buf: &mut [f32], bar: usize) {
    let e = MENU_EIGHTH;
    let start = bar * MENU_BAR;
    let segs = MENU_CHORDS[bar];
    for (k, &(pos, bass_note, pad)) in segs.iter().enumerate() {
        let end = segs.get(k + 1).map_or(8, |s| s.0);
        let at = start + pos * e;
        for &n in &pad {
            pad_note(buf, at, n, (end - pos) * e);
        }
        bass(buf, at, bass_note, 3 * e, 0.6);
        if end - pos == 8 {
            bass(buf, at + 4 * e, bass_note + 7, 2 * e, 0.4);
        }
    }
    for &(pos, n, len) in MENU_MELODY.iter().filter(|m| m.0 / 8 == bar) {
        keys(buf, pos * e, n, len * e, 0.9);
    }
    let mut seed = 0x3E4_u32 + bar as u32 * 7919;
    for k in 0..8 {
        shaker(buf, start + k * e, if k % 2 == 1 { 0.6 } else { 0.35 }, &mut seed);
    }
    for k in [2, 6] {
        snap(buf, start + k * e, 0.3, &mut seed);
    }
}

/// Nappe douce : deux sinus un peu désaccordés et une octave légère, attaque lente.
fn pad_note(buf: &mut [f32], at: usize, midi: i32, len: usize) {
    let tab = table();
    let f = freq(midi);
    let (attack, rel) = (secs(0.25), secs(0.35));
    let (mut p1, mut p2, mut p3) = (Partial::new(f * 0.998), Partial::new(f * 1.002), Partial::new(f * 2.0));
    for k in 0..len + rel {
        let a = (k as f32 / attack as f32).min(1.0) * if k < len { 1.0 } else { 1.0 - (k - len) as f32 / rel as f32 };
        put(buf, at, k, (p1.next(tab) + p2.next(tab) + 0.15 * p3.next(tab)) * a * 0.028);
    }
}

/// Mélodie : un timbre de petit piano électrique (harmoniques entières qui s'éteignent vite).
fn keys(buf: &mut [f32], at: usize, midi: i32, len: usize, vel: f32) {
    let tab = table();
    let f = freq(midi);
    let (attack, rel) = (secs(0.004) as f32, secs(0.12));
    let (mut p1, mut p2, mut p3) = (Partial::new(f), Partial::new(2.0 * f), Partial::new(3.0 * f));
    let (mut e1, mut e2, mut e3) = (1.0f32, 1.0f32, 1.0f32);
    let (d1, d2, d3) = (decay(0.7), decay(0.25), decay(0.12));
    for k in 0..len + rel {
        let a = (k as f32 / attack).min(1.0) * if k < len { 1.0 } else { 1.0 - (k - len) as f32 / rel as f32 };
        let s = p1.next(tab) * e1 + 0.22 * p2.next(tab) * e2 + 0.08 * p3.next(tab) * e3;
        put(buf, at, k, s * a * 0.2 * vel);
        e1 *= d1;
        e2 *= d2;
        e3 *= d3;
    }
}

fn perc_loop() -> Vec<f32> {
    let mut buf = vec![0.0; 2 * BAR];
    let mut seed = 0xB0C4_u32;
    for bar in 0..2 {
        let at = |eighths: f32| bar * BAR + (eighths * EIGHTH as f32) as usize;
        kick(&mut buf, at(0.0), 1.0);
        kick(&mut buf, at(4.0), 0.85);
        if bar == 1 {
            // Relance : une petite grosse caisse avant la reprise, et des claquements en doubles croches.
            kick(&mut buf, at(7.0), 0.5);
            snap(&mut buf, at(2.0), 0.8, &mut seed);
            for (k, v) in [0.45, 0.5, 0.6, 0.75].into_iter().enumerate() {
                snap(&mut buf, at(6.0 + 0.5 * k as f32), v, &mut seed);
            }
        } else {
            snap(&mut buf, at(2.0), 0.8, &mut seed);
            snap(&mut buf, at(6.0), 0.8, &mut seed);
        }
        for e in 0..8 {
            shaker(&mut buf, at(e as f32), if e % 2 == 1 { 1.0 } else { 0.55 }, &mut seed);
        }
    }
    buf
}

fn tick_loop() -> Vec<f32> {
    let mut buf = vec![0.0; BAR];
    for e in 0..8 {
        let (f, v) = if e % 2 == 0 { (1600.0, 1.0) } else { (1250.0, 0.6) };
        tick(&mut buf, e * EIGHTH, f, v);
    }
    buf
}

// ---------------------------------------------------------------------------------------------------
// Les instruments
// ---------------------------------------------------------------------------------------------------

fn secs(s: f32) -> usize {
    (s * RATE as f32) as usize
}

/// Facteur par échantillon d'une décroissance exponentielle de constante de temps `tau` secondes.
fn decay(tau: f32) -> f32 {
    (-1.0 / (tau * RATE as f32)).exp()
}

fn wrap(p: f32) -> f32 {
    p - p.floor()
}

/// Ajoute `v` à la boucle, modulo sa longueur.
fn put(buf: &mut [f32], at: usize, k: usize, v: f32) {
    let n = buf.len();
    buf[(at + k) % n] += v;
}

const TABLE: usize = 4096;

fn table() -> &'static [f32] {
    static T: OnceLock<Vec<f32>> = OnceLock::new();
    T.get_or_init(|| (0..=TABLE).map(|i| (i as f32 / TABLE as f32 * std::f32::consts::TAU).sin()).collect())
}

/// Sinus d'une phase exprimée en tours (table et interpolation linéaire : bien moins cher que `sin`).
#[inline]
fn sine(tab: &[f32], phase: f32) -> f32 {
    let x = wrap(phase) * TABLE as f32;
    let i = (x as usize).min(TABLE - 1);
    let fr = x - i as f32;
    tab[i] + (tab[i + 1] - tab[i]) * fr
}

/// Un partiel : sa propre phase, repliée sur [0, 1). Calculer `sine(k * phase)` à partir d'une phase déjà
/// repliée ferait sauter un partiel de rapport `k` non entier à chaque tour du fondamental (un timbre qui
/// grésille).
struct Partial {
    phase: f32,
    step: f32,
}

impl Partial {
    fn new(f: f32) -> Partial {
        Partial { phase: 0.0, step: f / RATE as f32 }
    }

    #[inline]
    fn next(&mut self, tab: &[f32]) -> f32 {
        let s = sine(tab, self.phase);
        self.phase = wrap(self.phase + self.step);
        s
    }
}

/// Bruit blanc déterministe.
fn noise(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// Basse ronde : le fondamental et deux harmoniques, que le haut-parleur d'un téléphone rend mieux.
fn bass(buf: &mut [f32], at: usize, midi: i32, on: usize, vel: f32) {
    let tab = table();
    let f = freq(midi);
    let rel = secs(0.05);
    let attack = secs(0.004) as f32;
    let (mut ph, mut env, mut thump) = (0.0f32, 1.0f32, 1.0f32);
    let (d, dt) = (decay(0.25), decay(0.012));
    for k in 0..on + rel {
        let a = (k as f32 / attack).min(1.0) * if k < on { 1.0 } else { 1.0 - (k - on) as f32 / rel as f32 };
        let s = sine(tab, ph) + 0.45 * sine(tab, 2.0 * ph) + 0.2 * sine(tab, 3.0 * ph);
        put(buf, at, k, s * env * a * 0.3 * vel);
        ph = wrap(ph + f * (1.0 + 0.06 * thump) / RATE as f32);
        env *= d;
        thump *= dt;
    }
}

/// Note piquée, timbre de marimba : un sinus et un partiel aigu très bref (le coup de mailloche).
fn pluck(buf: &mut [f32], at: usize, midi: i32, vel: f32) {
    let tab = table();
    let f = freq(midi);
    let n = secs(0.5);
    let tail = secs(0.02);
    let attack = secs(0.002) as f32;
    let (mut p1, mut p2) = (Partial::new(f), Partial::new(f * 3.95));
    let (mut e1, mut e2) = (1.0f32, 1.0f32);
    let (d1, d2) = (decay(0.17), decay(0.015));
    for k in 0..n {
        let a = (k as f32 / attack).min(1.0) * ((n - k) as f32 / tail as f32).min(1.0);
        let s = p1.next(tab) * e1 + 0.3 * p2.next(tab) * e2;
        put(buf, at, k, s * a * 0.15 * vel);
        e1 *= d1;
        e2 *= d2;
    }
}

fn kick(buf: &mut [f32], at: usize, vel: f32) {
    let tab = table();
    let n = secs(0.3);
    let tail = secs(0.02);
    let (mut ph, mut env, mut sweep) = (0.0f32, 1.0f32, 1.0f32);
    let (d, ds) = (decay(0.11), decay(0.035));
    let mut seed = 0x51CC_u32;
    for k in 0..n {
        let a = (k as f32 / 40.0).min(1.0) * ((n - k) as f32 / tail as f32).min(1.0);
        let click = if k < 64 { noise(&mut seed) * 0.1 * (1.0 - k as f32 / 64.0) } else { 0.0 };
        put(buf, at, k, (sine(tab, ph) * env * 0.55 + click) * a * vel);
        ph = wrap(ph + (48.0 + 100.0 * sweep) / RATE as f32);
        env *= d;
        sweep *= ds;
    }
}

/// Claquement léger : du bruit éclairci et une touche de ton.
fn snap(buf: &mut [f32], at: usize, vel: f32, seed: &mut u32) {
    let tab = table();
    let n = secs(0.12);
    let tail = secs(0.01);
    let (mut ph, mut e1, mut e2, mut prev) = (0.0f32, 1.0f32, 1.0f32, 0.0f32);
    let (d1, d2) = (decay(0.028), decay(0.012));
    for k in 0..n {
        let a = (k as f32 / 30.0).min(1.0) * ((n - k) as f32 / tail as f32).min(1.0);
        let x = noise(seed);
        let hp = (x - prev) * 0.5;
        prev = x;
        put(buf, at, k, (hp * e1 * 0.18 + sine(tab, ph) * e2 * 0.07) * a * vel);
        ph = wrap(ph + 1750.0 / RATE as f32);
        e1 *= d1;
        e2 *= d2;
    }
}

fn shaker(buf: &mut [f32], at: usize, vel: f32, seed: &mut u32) {
    let n = secs(0.07);
    let attack = secs(0.004) as f32;
    let tail = secs(0.01);
    let (mut env, mut prev) = (1.0f32, 0.0f32);
    let d = decay(0.02);
    for k in 0..n {
        let a = (k as f32 / attack).min(1.0) * ((n - k) as f32 / tail as f32).min(1.0);
        let x = noise(seed);
        let hp = (x - prev) * 0.5;
        prev = x;
        put(buf, at, k, hp * env * a * 0.07 * vel);
        env *= d;
    }
}

/// Tic-tac de bloc de bois, dans le médium : il s'entend sur le haut-parleur d'un téléphone.
fn tick(buf: &mut [f32], at: usize, f: f32, vel: f32) {
    let tab = table();
    let n = secs(0.09);
    let tail = secs(0.01);
    let (mut p1, mut p2) = (Partial::new(f), Partial::new(f * 2.32));
    let (mut e1, mut e2) = (1.0f32, 1.0f32);
    let (d1, d2) = (decay(0.02), decay(0.007));
    for k in 0..n {
        let a = (k as f32 / 30.0).min(1.0) * ((n - k) as f32 / tail as f32).min(1.0);
        put(buf, at, k, (p1.next(tab) * e1 + 0.35 * p2.next(tab) * e2) * a * 0.25 * vel);
        e1 *= d1;
        e2 *= d2;
    }
}

/// Un fichier WAV mono 16 bits, pour `load_sound_from_bytes`.
pub fn wav(samples: &[f32], rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32000.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

// ---------------------------------------------------------------------------------------------------
// Le mélange
// ---------------------------------------------------------------------------------------------------

/// Ce que l'écran demande à la musique, à chaque image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scene {
    /// Le réglage Musique.
    pub on: bool,
    /// L'alerte de danger : la musique prend sa couleur mineure.
    pub danger: bool,
    /// Écran de victoire ou de défaite : la musique baisse.
    pub duck: bool,
    /// Menus : leur thème remplace la musique de jeu.
    pub menu: bool,
}

/// Le mélange : quel volume pour chaque boucle, et quand sonner une clochette. Tout change par rampes.
#[derive(Clone, Debug)]
pub struct Mix {
    master: f32,
    danger: f32,
    /// Poids de chaque accord (le courant monte, les autres descendent).
    w: [f32; CHORDS],
    chord: usize,
    /// Départs depuis le début du niveau.
    steps: usize,
    /// En jeu : temps depuis le dernier départ (ou le début du niveau), et depuis le dernier accord avancé seul.
    idle_t: f32,
    auto_t: f32,
    /// Le dernier accord est venu seul : fondu lent.
    slow_fade: bool,
    /// Poids du thème des menus (1 : menu, 0 : en jeu).
    menu_w: f32,
    /// Départs en attente de leur note : temps restant avant la note.
    pending: Vec<f32>,
}

impl Default for Mix {
    fn default() -> Mix {
        Mix::new()
    }
}

impl Mix {
    pub fn new() -> Mix {
        Mix {
            master: 0.0,
            danger: 0.0,
            w: [1.0, 0.0, 0.0, 0.0],
            chord: 0,
            steps: 0,
            idle_t: 0.0,
            auto_t: 0.0,
            slow_fade: false,
            menu_w: 0.0,
            pending: Vec::new(),
        }
    }

    /// Un niveau commence : la grille repart sur sol.
    pub fn level_start(&mut self) {
        self.steps = 0;
        self.chord = 0;
        self.idle_t = 0.0;
        self.auto_t = 0.0;
        self.pending.clear();
    }

    /// Un véhicule part plein : l'accord suivant et sa note arrivent après [`BELL_DELAY`].
    pub fn depart(&mut self) {
        self.pending.push(BELL_DELAY);
    }

    pub fn chord(&self) -> usize {
        self.chord
    }

    /// La couleur mineure l'emporte.
    pub fn minor(&self) -> bool {
        self.danger > 0.5
    }

    /// Volume général (0 : coupée, 1 : pleine).
    pub fn master(&self) -> f32 {
        self.master
    }

    /// Repart du silence, en gardant la grille et les départs en attente (la musique finit de se charger
    /// pendant une partie : elle entre en fondu, là où elle en est).
    pub fn fade_in_from_silence(&mut self) {
        self.master = 0.0;
    }

    /// Avance de `dt` secondes. Renvoie les clochettes à sonner maintenant (indices dans [`BELLS`]).
    pub fn update(&mut self, dt: f32, scene: Scene) -> Vec<usize> {
        // Une image lente (pause, génération d'un niveau) ne fait pas sauter les rampes : elle compte au plus
        // pour 1/30 s.
        let dt = dt.clamp(0.0, 1.0 / 30.0);
        let target = match (scene.on, scene.duck) {
            (false, _) => 0.0,
            (true, true) => DUCK,
            (true, false) => 1.0,
        };
        self.master = approach(self.master, target, dt / FADE);
        self.danger = approach(self.danger, if scene.danger { 1.0 } else { 0.0 }, dt / DANGER_FADE);
        self.menu_w = approach(self.menu_w, if scene.menu { 1.0 } else { 0.0 }, dt / MENU_FADE);
        let mut bells = Vec::new();
        for t in &mut self.pending {
            *t -= dt;
        }
        while let Some(i) = self.pending.iter().position(|&t| t <= 0.0) {
            self.pending.swap_remove(i);
            self.steps += 1;
            self.chord = (self.chord + 1) % CHORDS;
            self.slow_fade = false;
            self.idle_t = 0.0;
            self.auto_t = 0.0;
            let note = MELODY[self.minor() as usize][self.chord + CHORDS * ((self.steps / CHORDS) % 2)];
            if let Some(b) = BELLS.iter().position(|&n| n == note) {
                bells.push(b);
            }
        }
        if scene.menu {
            // Revenu au menu juste après un départ : sa note ne sonne pas.
            self.pending.clear();
            self.idle_t = 0.0;
            self.auto_t = 0.0;
        } else {
            // Personne ne joue : la grille avance seule (tout de suite à `IDLE_SECS`, puis à chaque période).
            let was = self.idle_t;
            self.idle_t += dt;
            if self.idle_t >= IDLE_SECS {
                self.auto_t += dt;
                if was < IDLE_SECS || self.auto_t >= IDLE_BARS * bar_secs() {
                    self.auto_t = 0.0;
                    self.chord = (self.chord + 1) % CHORDS;
                    self.slow_fade = true;
                }
            }
        }
        let fade = if self.slow_fade { IDLE_CHORD_FADE } else { CHORD_FADE };
        for c in 0..CHORDS {
            self.w[c] = approach(self.w[c], if c == self.chord { 1.0 } else { 0.0 }, dt / fade);
        }
        bells
    }

    /// Volume de chaque boucle.
    pub fn gains(&self) -> [f32; N_LOOPS] {
        let m = VOLUME * self.master;
        let game = m * (1.0 - self.menu_w);
        let mut g = [0.0; N_LOOPS];
        g[LOOP_PERC] = game * PERC_LEVEL;
        g[LOOP_TICK] = game * TICK_LEVEL * self.danger;
        for c in 0..CHORDS {
            g[loop_harm(false, c)] = game * HARM_LEVEL * self.w[c] * (1.0 - self.danger);
            g[loop_harm(true, c)] = game * HARM_LEVEL * self.w[c] * self.danger;
        }
        g[LOOP_MENU] = m * MENU_LEVEL * self.menu_w;
        for x in &mut g {
            if *x < 1e-4 {
                *x = 0.0;
            }
        }
        g
    }

    /// Volume d'une clochette.
    pub fn bell_gain(&self) -> f32 {
        VOLUME * BELL_LEVEL * self.master
    }
}

/// Rapproche `x` de `target`, d'au plus `step`.
fn approach(x: f32, target: f32, step: f32) -> f32 {
    if x < target {
        (x + step).min(target)
    } else {
        (x - step).max(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_loops() -> Vec<Vec<f32>> {
        (0..N_LOOPS).map(render_loop).collect()
    }

    /// Chaque boucle dure un nombre entier de mesures, se raccorde sans saut, et garde de la marge.
    #[test]
    fn loops_are_seamless_and_quiet_enough() {
        assert_eq!(BAR, 105_840, "100 battements par minute à 44,1 kHz : une mesure de 2,4 s");
        for (i, l) in all_loops().iter().enumerate() {
            let bar = if i == LOOP_MENU { MENU_BAR } else { BAR };
            assert!(!l.is_empty() && l.len() % bar == 0, "boucle {i} : {} échantillons", l.len());
            assert!(l.iter().all(|x| x.is_finite()), "boucle {i} : NaN");
            let peak = l.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            let rms = (l.iter().map(|x| x * x).sum::<f32>() / l.len() as f32).sqrt();
            eprintln!("boucle {i} : crête {peak:.2}, efficace {rms:.3}");
            assert!(peak > 0.05 && peak < 0.8, "boucle {i} : crête {peak}");
            let dc = l.iter().sum::<f32>() / l.len() as f32;
            assert!(dc.abs() < 0.005, "boucle {i} : composante continue {dc}");
            // Le raccord ne saute pas plus que le pire écart entre deux échantillons voisins.
            let max_step = l.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
            let seam = (l[0] - l[l.len() - 1]).abs();
            assert!(seam <= max_step, "boucle {i} : raccord {seam} > {max_step}");
        }
        assert_eq!(render_loop(LOOP_PERC).len(), 2 * BAR);
        assert_eq!(render_loop(LOOP_MENU).len(), MENU_BARS * MENU_BAR);
        for c in 0..CHORDS {
            assert_eq!(render_loop(loop_harm(false, c)).len(), BAR);
            assert_eq!(render_loop(loop_harm(true, c)).len(), BAR);
        }
    }

    /// Une note seule ne saute jamais plus que ne le permet la pente de ses partiels (un saut de phase
    /// ferait un grésillement).
    #[test]
    fn notes_have_no_phase_jumps() {
        let max_step = |b: &[f32]| b.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
        let slope = |f: f32| std::f32::consts::TAU * f / RATE as f32;
        for i in 0..BELLS.len() {
            let f = freq(BELLS[i]);
            let bound = 0.42 * (slope(f) + 0.35 * slope(2.76 * f) + 0.12 * slope(5.4 * f)) + 0.42 / secs(0.002) as f32;
            let m = max_step(&render_bell(i));
            assert!(m <= bound, "clochette {i} : saut {m} > {bound}");
        }
        for midi in [57, 62, 67] {
            let mut buf = vec![0.0; BAR];
            pluck(&mut buf, 0, midi, 1.0);
            let f = freq(midi);
            let bound = 0.15 * (slope(f) + 0.3 * slope(3.95 * f)) + 0.2 / secs(0.002) as f32;
            assert!(max_step(&buf) <= bound, "marimba {midi}");
        }
        for f in [1250.0, 1600.0] {
            let mut buf = vec![0.0; BAR];
            tick(&mut buf, 0, f, 1.0);
            let bound = 0.25 * (slope(f) + 0.35 * slope(2.32 * f)) + 0.35 / 30.0;
            assert!(max_step(&buf) <= bound, "tic-tac {f}");
        }
    }

    /// Les clochettes commencent et finissent au silence.
    #[test]
    fn bells_start_and_end_silent() {
        for i in 0..BELLS.len() {
            let b = render_bell(i);
            assert!(b.iter().all(|x| x.is_finite()));
            assert!(b[0].abs() < 1e-3 && b[b.len() - 1].abs() < 1e-3, "clochette {i}");
            let peak = b.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.1 && peak < 0.8, "clochette {i} : crête {peak}");
        }
    }

    /// Chaque note de la mélodie appartient à l'accord sur lequel elle tombe, en majeur comme en mineur.
    #[test]
    fn melody_notes_belong_to_their_chord() {
        for (mode, chords) in [&MAJOR, &MINOR].into_iter().enumerate() {
            for step in 0..16 {
                let c = &chords[step % CHORDS];
                let pc = MELODY[mode][step % 8].rem_euclid(12);
                let tones: Vec<i32> = c.notes.iter().chain([c.bass].iter()).map(|n| n.rem_euclid(12)).collect();
                assert!(tones.contains(&pc), "mode {mode}, départ {step}");
                assert!(BELLS.contains(&MELODY[mode][step % 8]));
            }
        }
    }

    const DT: f32 = 1.0 / 60.0;

    fn run(mix: &mut Mix, secs: f32, scene: Scene) -> Vec<usize> {
        let mut bells = Vec::new();
        for _ in 0..(secs / DT).round() as usize {
            bells.extend(mix.update(DT, scene));
        }
        bells
    }

    /// Couper la musique la fait descendre à zéro en `FADE`, sans saut d'une image à l'autre.
    #[test]
    fn toggle_fades_without_jumps() {
        let on = Scene { on: true, ..Default::default() };
        let mut mix = Mix::new();
        let mut prev = mix.gains();
        let mut max_jump = 0.0f32;
        let mut check = |mix: &Mix| {
            let g = mix.gains();
            for i in 0..N_LOOPS {
                max_jump = max_jump.max((g[i] - prev[i]).abs());
            }
            prev = g;
        };
        for scene in [on, Scene::default(), on, Scene { danger: true, ..on }, Scene { danger: true, duck: true, ..on }, Scene::default()] {
            for step in 0..60 {
                if step == 10 {
                    mix.depart();
                }
                mix.update(DT, scene);
                check(&mix);
            }
        }
        // Au plus 15 % du plein volume de la boucle la plus forte en une image (0,07 avant la 1.1.0, quand ses
        // niveaux étaient 1,8 fois plus bas) : la rampe de quad-snd lisse le reste dans le tampon.
        let full = VOLUME * TICK_LEVEL.max(PERC_LEVEL).max(HARM_LEVEL).max(MENU_LEVEL);
        assert!(max_jump < 0.15 * full, "saut de volume {max_jump} en une image (plein volume {full})");
        // Coupée depuis une seconde : tout est à zéro.
        assert!(mix.gains().iter().all(|&g| g == 0.0));
        assert_eq!(mix.bell_gain(), 0.0);
    }

    #[test]
    fn danger_switches_to_minor_and_back() {
        let on = Scene { on: true, ..Default::default() };
        let mut mix = Mix::new();
        run(&mut mix, 1.0, on);
        let g = mix.gains();
        assert!(g[loop_harm(false, 0)] > 0.3 && g[loop_harm(true, 0)] == 0.0 && g[LOOP_TICK] == 0.0);
        run(&mut mix, DANGER_FADE + 0.05, Scene { danger: true, ..on });
        let g = mix.gains();
        assert!(mix.minor() && g[loop_harm(false, 0)] == 0.0 && g[loop_harm(true, 0)] > 0.3 && g[LOOP_TICK] > 0.2);
        run(&mut mix, DANGER_FADE + 0.05, on);
        assert!(!mix.minor() && mix.gains()[LOOP_TICK] == 0.0);
    }

    /// Chaque départ avance la grille d'un accord, et sonne sa note après le klaxon.
    #[test]
    fn each_departure_advances_one_chord() {
        let on = Scene { on: true, ..Default::default() };
        let mut mix = Mix::new();
        run(&mut mix, 0.5, on);
        mix.depart();
        assert!(run(&mut mix, BELL_DELAY - 0.05, on).is_empty());
        assert_eq!(run(&mut mix, 0.1, on), vec![BELLS.iter().position(|&n| n == MELODY[0][1]).unwrap()]);
        assert_eq!(mix.chord(), 1);
        run(&mut mix, CHORD_FADE + 0.05, on);
        let g = mix.gains();
        assert!(g[loop_harm(false, 1)] > 0.3 && g[loop_harm(false, 0)] == 0.0);
        // Trois départs d'un coup (cascade) : trois notes, trois accords plus loin.
        mix.depart();
        mix.depart();
        mix.depart();
        assert_eq!(run(&mut mix, 1.0, on).len(), 3);
        assert_eq!(mix.chord(), 0);
        mix.depart();
        mix.level_start();
        assert!(run(&mut mix, 1.0, on).is_empty());
        assert_eq!(mix.chord(), 0);
    }

    /// Les menus ont leur thème ; en jeu, il laisse la place à la musique de jeu, en fondu.
    #[test]
    fn menu_plays_its_theme_and_duck_lowers() {
        let menu = Scene { on: true, menu: true, ..Default::default() };
        let play = Scene { on: true, ..Default::default() };
        let mut mix = Mix::new();
        run(&mut mix, MENU_FADE + 0.1, menu);
        let g = mix.gains();
        assert!(g[LOOP_MENU] > 0.3 && g.iter().enumerate().all(|(i, &x)| i == LOOP_MENU || x == 0.0), "{g:?}");
        run(&mut mix, MENU_FADE + 0.1, play);
        let g = mix.gains();
        assert!(g[LOOP_MENU] == 0.0 && g[LOOP_PERC] > 0.3 && g[loop_harm(false, 0)] > 0.3, "{g:?}");
        run(&mut mix, 1.0, Scene { duck: true, ..play });
        assert!((mix.master() - DUCK).abs() < 1e-4);
    }

    /// Sans départ, la grille avance seule : à `IDLE_SECS`, puis toutes les `IDLE_BARS` mesures. Un départ
    /// remet le compte à zéro.
    #[test]
    fn idle_music_moves_on() {
        let play = Scene { on: true, ..Default::default() };
        let mut mix = Mix::new();
        run(&mut mix, IDLE_SECS - 0.2, play);
        assert_eq!(mix.chord(), 0);
        run(&mut mix, 0.4, play);
        assert_eq!(mix.chord(), 1);
        run(&mut mix, IDLE_BARS * bar_secs(), play);
        assert_eq!(mix.chord(), 2);
        mix.depart();
        run(&mut mix, BELL_DELAY + 0.05, play);
        assert_eq!(mix.chord(), 3);
        run(&mut mix, IDLE_SECS - 0.5, play);
        assert_eq!(mix.chord(), 3);
        // Les notes des départs restent dans leur accord, même quand la grille a avancé seule.
        for _ in 0..9 {
            mix.depart();
            let bells = run(&mut mix, BELL_DELAY + 0.05, play);
            let note = BELLS[bells[0]];
            let c = &MAJOR[mix.chord()];
            let tones: Vec<i32> = c.notes.iter().chain([c.bass].iter()).map(|n| n.rem_euclid(12)).collect();
            assert!(tones.contains(&note.rem_euclid(12)), "accord {} note {note}", mix.chord());
        }
    }

    /// La synthèse reste rapide : toutes les boucles et clochettes en moins d'une seconde (en release, on en
    /// est très loin ; la durée réelle s'affiche dans le journal du jeu).
    #[test]
    fn synthesis_is_cheap() {
        let t = std::time::Instant::now();
        let n: usize = all_loops().iter().map(|l| l.len()).sum::<usize>() + (0..BELLS.len()).map(|i| render_bell(i).len()).sum::<usize>();
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        eprintln!("musique : {n} échantillons en {ms:.1} ms");
        assert!(ms < 1000.0);
    }
}
