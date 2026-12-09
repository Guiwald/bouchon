//! Effets sonores et musique synthétisés au démarrage (aucun fichier audio) : on génère des WAV en mémoire.

use bouchon::music::{self, Mix, Scene, N_LOOPS};
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use macroquad::experimental::coroutines::{start_coroutine, stop_coroutine};
use macroquad::time::get_time;
use macroquad::window::next_frame;

/// Le thème des menus sous licence, « Let's Start » (Daniel Nunez, GameDev Market), embarqué dans le binaire
/// quand `build.rs` a trouvé le fichier. Il n'est jamais dans le dépôt : voir `assets/sous_licence/LISEZMOI.md`.
/// Sans lui, le thème des menus est la boucle synthétisée [`music::LOOP_MENU`].
#[cfg(bouchon_lets_start)]
const LETS_START: Option<&[u8]> = Some(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/sous_licence/lets_start.ogg")));
#[cfg(not(bouchon_lets_start))]
const LETS_START: Option<&[u8]> = None;

/// Gain de « Let's Start » (dB), mesuré par `outils/musique_menus/preparer.sh` (EBU R128) : avec lui, il sonne
/// aussi fort que le thème synthétisé (-18,3 LUFS) sur une sortie qui rend les graves.
pub const LETS_START_GAIN_DB: f32 = -6.80;

/// Gain en plus pour un haut-parleur de téléphone (dB). Let's Start a bien plus de graves que le thème
/// synthétisé, et un téléphone ne les rend pas : sous un passe-haut de 300 à 1 000 Hz, en mono, il sonnait de
/// 11 à 15 dB plus bas que lui, « presque inaudible » pour Guillaume (09/12). Ce gain le ramène de 0 à 4 dB sous
/// le thème synthétisé sur un téléphone ; sur un casque, il le met 11 dB plus haut, encore sous les bruitages
/// les plus forts (mesures : `docs/idees/musique.md`, §9).
pub const LETS_START_TELEPHONE_DB: f32 = 11.0;

/// Le gain d'un curseur de volume : `v` sa position (0 à 1), `default` sa position par défaut, où le gain vaut 1.
/// La loi est carrée, plus proche de l'oreille qu'une droite : la moitié du curseur, c'est environ -12 dB.
pub fn volume_gain(v: f32, default: f32) -> f32 {
    (v / default).powi(2)
}

/// Au-delà, on renonce à « Let's Start » et on synthétise le thème (s). Seul le navigateur peut attendre : son
/// décodage (`decodeAudioData`) ne signale pas d'échec à macroquad, qui attendrait alors sans fin.
const LETS_START_DELAI: f64 = 10.0;

const RATE: u32 = 22050;

/// La musique (`bouchon::music`) : ses boucles, ses clochettes, et le mélange appliqué à chaque image.
///
/// Les boucles partent toutes ensemble à la première image où la musique doit s'entendre, puis ne
/// s'arrêtent jamais : on ne change que leur volume (couper la musique, c'est la descendre à zéro). Ainsi
/// elles restent calées entre elles, et rien ne claque. Sans sortie audio, le mixeur garde les boucles :
/// elles reprendront si la sortie s'ouvre (voir `vendor/quad-snd/BOUCHON.md`).
pub struct Music {
    loops: Vec<Sound>,
    /// Une par note de `music::BELLS` (rien si elle n'a pas pu se charger).
    bells: Vec<Option<Sound>>,
    mix: Mix,
    started: bool,
    applied: [f32; N_LOOPS],
    /// Le réglage Musique.
    pub enabled: bool,
    /// Gain propre au thème des menus : 1 pour la boucle synthétisée, celui de « Let's Start » s'il la remplace.
    menu_gain: f32,
    /// Le curseur Musique (gain de [`volume_gain`]), sur les boucles comme sur les clochettes.
    pub volume: f32,
}

impl Music {
    /// Pas encore de musique, en attendant la synthèse.
    pub fn silent() -> Music {
        Music {
            loops: Vec::new(),
            bells: Vec::new(),
            mix: Mix::new(),
            started: false,
            applied: [0.0; N_LOOPS],
            enabled: false,
            menu_gain: 1.0,
            volume: 1.0,
        }
    }

    /// Décode « Let's Start », s'il est embarqué. `None` s'il ne l'est pas, ou si le navigateur ne sait pas le
    /// décoder (alors le thème synthétisé le remplace).
    ///
    /// Sur Android et le bureau, le décodage bloque l'image en cours (0,2 s sur un Mac, 1 à 1,4 s sur un émulateur
    /// Android) : il se fait au démarrage, avant que la musique ne commence.
    async fn load_lets_start() -> Option<Sound> {
        let bytes = LETS_START?;
        let t = get_time();
        let loader = start_coroutine(load_sound_from_bytes(bytes));
        loop {
            next_frame().await;
            if loader.is_done() {
                break;
            }
            if get_time() - t > LETS_START_DELAI {
                stop_coroutine(loader);
                macroquad::miniquad::warn!("bouchon : « Let's Start » ne se décode pas, thème des menus synthétisé");
                return None;
            }
        }
        match loader.retrieve() {
            Some(Ok(s)) => {
                macroquad::miniquad::info!("bouchon : thème des menus « Let's Start », décodé en {:.0} ms", (get_time() - t) * 1000.0);
                Some(s)
            }
            _ => {
                macroquad::miniquad::warn!("bouchon : « Let's Start » ne se charge pas, thème des menus synthétisé");
                None
            }
        }
    }

    /// Synthétise et charge la musique, un morceau par image pour que le menu ne fige pas.
    pub async fn load() -> Music {
        let mut synth = 0.0;
        let mut loops = Vec::new();
        let mut menu_gain = 1.0;
        for i in 0..N_LOOPS {
            // Le thème des menus (la dernière boucle) : « Let's Start » s'il est là, sans rien synthétiser.
            if i == music::LOOP_MENU {
                if let Some(s) = Music::load_lets_start().await {
                    loops.push(s);
                    menu_gain = 10f32.powf((LETS_START_GAIN_DB + LETS_START_TELEPHONE_DB) / 20.0);
                    continue;
                }
            }
            let samples = if i == music::LOOP_MENU {
                // Le thème des menus est le plus long : une mesure par image.
                let mut buf = music::menu_buffer();
                for bar in 0..music::MENU_BARS {
                    let t = get_time();
                    music::render_menu_bar(&mut buf, bar);
                    synth += get_time() - t;
                    next_frame().await;
                }
                buf
            } else {
                let t = get_time();
                let s = music::render_loop(i);
                synth += get_time() - t;
                s
            };
            let t = get_time();
            let bytes = music::wav(&samples, music::RATE);
            synth += get_time() - t;
            match load_sound_from_bytes(&bytes).await {
                Ok(s) => loops.push(s),
                Err(_) => return Music::silent(),
            }
            next_frame().await;
        }
        let mut bells = Vec::new();
        for i in 0..music::BELLS.len() {
            let t = get_time();
            let bytes = music::wav(&music::render_bell(i), music::RATE);
            synth += get_time() - t;
            bells.push(load_sound_from_bytes(&bytes).await.ok());
            next_frame().await;
        }
        macroquad::miniquad::info!("bouchon : musique synthétisée en {:.0} ms", synth * 1000.0);
        Music { loops, bells, menu_gain, ..Music::silent() }
    }

    /// À chaque image : rampes de volume, clochettes en attente.
    pub fn update(&mut self, dt: f32, scene: Scene) {
        let bells = self.mix.update(dt, Scene { on: self.enabled, ..scene });
        if self.loops.len() == N_LOOPS {
            let mut g = self.mix.gains();
            g[music::LOOP_MENU] *= self.menu_gain;
            for x in &mut g {
                *x *= self.volume;
            }
            if !self.started && g.iter().any(|&x| x > 0.0) {
                for s in &self.loops {
                    play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
                }
                self.started = true;
            }
            if self.started {
                for (i, s) in self.loops.iter().enumerate() {
                    let (new, old) = (g[i], self.applied[i]);
                    if (new - old).abs() > 0.002 || (new == 0.0) != (old == 0.0) {
                        set_sound_volume(s, new);
                        self.applied[i] = new;
                    }
                }
            }
        }
        let volume = self.mix.bell_gain() * self.volume;
        if volume > 0.0 {
            for b in bells {
                if let Some(Some(s)) = self.bells.get(b) {
                    play_sound(s, PlaySoundParams { looped: false, volume });
                }
            }
        }
    }

    /// La musique vient d'être chargée : elle reprend le mélange en cours (grille, départs en attente) de
    /// celle qui attendait, et entre en fondu.
    pub fn take_over(&mut self, waiting: &mut Music) {
        self.mix = std::mem::take(&mut waiting.mix);
        self.mix.fade_in_from_silence();
        self.enabled = waiting.enabled;
        self.volume = waiting.volume;
    }

    /// Un véhicule part plein : la musique avance d'un pas.
    pub fn depart(&mut self) {
        self.mix.depart();
    }

    /// Un niveau commence : la grille d'accords repart du début.
    pub fn level_start(&mut self) {
        self.mix.level_start();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Go,
    Bump,
    NoSlot,
    Honk,
    Win,
    Lose,
    Click,
    Unlock,
    Magnet,
    Spawn,
    /// Klaxon d'un départ en cascade (un et deux demi-tons plus haut).
    Honk2,
    Honk3,
}

pub struct Audio {
    sounds: Vec<(Sfx, Sound)>,
    pops: Vec<Sound>,
    pop_i: usize,
    pub enabled: bool,
    /// Le curseur Sons (gain de [`volume_gain`]).
    pub volume: f32,
}

impl Audio {
    /// Audio vide, en attendant le chargement.
    pub fn silent() -> Audio {
        Audio { sounds: Vec::new(), pops: Vec::new(), pop_i: 0, enabled: false, volume: 1.0 }
    }

    pub async fn load() -> Audio {
        let mut sounds = Vec::new();
        for (kind, samples) in [
            (Sfx::Go, synth_go()),
            (Sfx::Bump, synth_bump()),
            (Sfx::NoSlot, synth_noslot()),
            (Sfx::Honk, synth_honk(1.0)),
            (Sfx::Honk2, synth_honk(1.0595)),
            (Sfx::Honk3, synth_honk(1.1225)),
            (Sfx::Win, synth_win()),
            (Sfx::Lose, synth_lose()),
            (Sfx::Click, synth_click()),
            (Sfx::Unlock, synth_unlock()),
            (Sfx::Magnet, synth_magnet()),
            (Sfx::Spawn, synth_spawn()),
        ] {
            if let Ok(s) = load_sound_from_bytes(&wav(&samples)).await {
                sounds.push((kind, s));
            }
        }
        let mut pops = Vec::new();
        for i in 0..6 {
            if let Ok(s) = load_sound_from_bytes(&wav(&synth_pop(520.0 * 1.0595f32.powi(i * 2)))).await {
                pops.push(s);
            }
        }
        Audio { sounds, pops, pop_i: 0, enabled: true, volume: 1.0 }
    }

    pub fn play(&self, kind: Sfx) {
        self.play_vol(kind, 1.0);
    }

    pub fn play_vol(&self, kind: Sfx, volume: f32) {
        if !self.enabled {
            return;
        }
        if let Some((_, s)) = self.sounds.iter().find(|(k, _)| *k == kind) {
            play_sound(s, PlaySoundParams { looped: false, volume: volume * self.volume });
        }
    }

    /// Petit « pop » d'embarquement, dont la hauteur monte à chaque passager.
    pub fn pop(&mut self) {
        if !self.enabled || self.pops.is_empty() {
            return;
        }
        let s = &self.pops[self.pop_i % self.pops.len()];
        play_sound(s, PlaySoundParams { looped: false, volume: 0.45 * self.volume });
        self.pop_i += 1;
    }

    pub fn reset_pop(&mut self) {
        self.pop_i = 0;
    }
}

// ---------------------------------------------------------------------------------------------------
// Synthèse
// ---------------------------------------------------------------------------------------------------

fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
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

fn n(secs: f32) -> usize {
    (secs * RATE as f32) as usize
}

/// Bruit blanc déterministe.
struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn env(t: f32, attack: f32, dur: f32) -> f32 {
    if t < attack {
        t / attack
    } else {
        (1.0 - (t - attack) / (dur - attack).max(1e-4)).max(0.0).powf(1.6)
    }
}

fn sq(phase: f32) -> f32 {
    if phase.fract() < 0.5 {
        1.0
    } else {
        -1.0
    }
}

fn tri(phase: f32) -> f32 {
    let p = phase.fract();
    4.0 * (p - 0.5).abs() - 1.0
}

fn synth_go() -> Vec<f32> {
    let dur = 0.22;
    let mut noise = Noise(12345);
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let f = 110.0 + 260.0 * (t / dur);
            ph += f / RATE as f32;
            let raw = 0.6 * (ph.fract() * 2.0 - 1.0) + 0.4 * noise.next();
            lp += (raw - lp) * 0.25;
            lp * env(t, 0.02, dur) * 0.55
        })
        .collect()
}

fn synth_bump() -> Vec<f32> {
    let dur = 0.16;
    let mut noise = Noise(777);
    let mut ph = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let f = 95.0 - 40.0 * (t / dur);
            ph += f / RATE as f32;
            let click = if t < 0.012 { noise.next() * (1.0 - t / 0.012) } else { 0.0 };
            ((ph * std::f32::consts::TAU).sin() * env(t, 0.003, dur) + click * 0.5) * 0.8
        })
        .collect()
}

fn synth_noslot() -> Vec<f32> {
    let dur = 0.28;
    let mut ph = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            ph += 140.0 / RATE as f32;
            let gate = if (t * 14.0).fract() < 0.6 { 1.0 } else { 0.3 };
            sq(ph) * 0.22 * gate * env(t, 0.01, dur)
        })
        .collect()
}

fn synth_honk(pitch: f32) -> Vec<f32> {
    let dur = 0.34;
    let mut ph1 = 0.0f32;
    let mut ph2 = 0.0f32;
    let mut lp = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let on = t < 0.13 || (0.17..0.32).contains(&t);
            ph1 += 392.0 * pitch / RATE as f32;
            ph2 += 494.0 * pitch / RATE as f32;
            let raw = if on { 0.5 * sq(ph1) + 0.5 * sq(ph2) } else { 0.0 };
            lp += (raw - lp) * 0.35;
            lp * 0.2
        })
        .collect()
}

fn notes(seq: &[(f32, f32)], note_dur: f32, shape: fn(f32) -> f32, vol: f32) -> Vec<f32> {
    let mut out = Vec::new();
    for &(f, d) in seq {
        let dur = note_dur * d;
        let mut ph = 0.0f32;
        for i in 0..n(dur) {
            let t = i as f32 / RATE as f32;
            ph += f / RATE as f32;
            out.push(shape(ph) * env(t, 0.008, dur) * vol);
        }
    }
    out
}

fn synth_win() -> Vec<f32> {
    let c = 523.25;
    let seq = [(c, 1.0), (c * 1.26, 1.0), (c * 1.498, 1.0), (c * 2.0, 2.6)];
    let a = notes(&seq, 0.11, tri, 0.5);
    let b = notes(&seq.iter().map(|&(f, d)| (f * 2.0, d)).collect::<Vec<_>>(), 0.11, sq, 0.06);
    a.iter().zip(b.iter().chain(std::iter::repeat(&0.0))).map(|(x, y)| x + y).collect()
}

fn synth_lose() -> Vec<f32> {
    let dur = 0.9;
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let step = (t / 0.3).floor();
            let f = 330.0 * 0.89f32.powf(step) * (1.0 - 0.05 * (t * 0.3f32.recip()).fract()) + 4.0 * (t * 30.0).sin();
            ph += f / RATE as f32;
            lp += (sq(ph) - lp) * 0.2;
            let local = (t % 0.3) / 0.3;
            lp * 0.3 * (1.0 - local * 0.5) * if t > 0.82 { (0.9 - t) / 0.08 } else { 1.0 }
        })
        .collect()
}

fn synth_click() -> Vec<f32> {
    let dur = 0.05;
    let mut ph = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            ph += 1200.0 / RATE as f32;
            (ph * std::f32::consts::TAU).sin() * env(t, 0.002, dur) * 0.35
        })
        .collect()
}

fn synth_pop(f0: f32) -> Vec<f32> {
    let dur = 0.07;
    let mut ph = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let f = f0 * (1.0 + 0.6 * (1.0 - t / dur));
            ph += f / RATE as f32;
            (ph * std::f32::consts::TAU).sin() * env(t, 0.003, dur) * 0.6
        })
        .collect()
}

fn synth_unlock() -> Vec<f32> {
    let c = 659.25;
    notes(&[(c, 1.0), (c * 1.335, 1.0), (c * 1.682, 1.0), (c * 2.0, 2.0)], 0.07, tri, 0.45)
}

fn synth_magnet() -> Vec<f32> {
    let dur = 0.45;
    let mut ph = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let f = 300.0 + 900.0 * (t / dur).powi(2);
            ph += f / RATE as f32;
            let wob = 0.5 + 0.5 * (t * 40.0).sin();
            tri(ph) * env(t, 0.02, dur) * 0.4 * (0.6 + 0.4 * wob)
        })
        .collect()
}

fn synth_spawn() -> Vec<f32> {
    let dur = 0.14;
    let mut noise = Noise(4242);
    let mut lp = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            lp += (noise.next() - lp) * (0.05 + 0.3 * t / dur);
            lp * env(t, 0.01, dur) * 0.9
        })
        .collect()
}
