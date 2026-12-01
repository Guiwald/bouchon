//! Le défi du jour (v0.7) : un niveau par jour, le même pour tous, en natif comme sur le web.
//!
//! Spécification : `docs/idees/defi_du_jour.md`. Ce module ne dessine rien et ne lit pas l'horloge : il part
//! d'un numéro de jour (le n° 1 est le 01/12/2026) et en tire tout le reste :
//! - les modificateurs du jour ([`modifiers`]), un calcul fermé sur la date, sans générer de niveau ;
//! - les paramètres ([`params`]) : la forme du niveau 22 de l'infini Difficile, plus les modificateurs ;
//! - le niveau ([`level`]), généré puis relu : s'il n'a pas ce que ses modificateurs annoncent, on prend la
//!   graine suivante ;
//! - son empreinte et son code court ([`fingerprint`], [`code`]), pour voir que deux joueurs ont le même niveau.
//!
//! Rien n'y dépend de la sauvegarde, de la difficulté choisie, de la langue ni de la plateforme : un défi ne
//! dépend que de la date et de [`DEFI_VERSION`]. Un test fige l'empreinte des défis du 01/12/2026 au
//! 31/12/2027 : une retouche du générateur, du solveur ou du moteur qui changerait un défi le fait échouer.
//!
//! La Tournée du jour (après la 1.0) reprendra la date, [`seed`] (index 1 à 8) et [`DEFI_VERSION`].

use crate::gen::{endless_shape, generate_info, grouped_mask, set_density, GenInfo, GenParams};
use crate::logic::{Kind, LevelDef};
use crate::rng::Rng;
use crate::skill::Skill;

/// Version des défis. La monter change tous les défis, passés compris (les résultats notés restent).
pub const DEFI_VERSION: u32 = 1;

// Les réponses de Guillaume du 01/12/2026 (`docs/idees/defi_du_jour.md`, §9) : chacune se règle ici.
/// Le défi suit la date locale du téléphone (sinon la date universelle).
pub const DEFI_LOCAL_DATE: bool = true;
/// Étoiles de plus pour un défi réussi au premier essai (en plus des 1 à 3 habituelles).
pub const DEFI_FIRST_TRY_STARS: u32 = 1;
/// Bonus permis dans le défi, dans l'ordre de la réserve : Annuler, + Place, Aimant, Grue, Mélanger.
pub const DEFI_BOOSTERS: [bool; 5] = [true, false, false, false, false];
/// L'indice du siège perdu est permis dans le défi.
pub const DEFI_HINT: bool = true;

/// Victoires nécessaires pour ouvrir le défi.
pub const DEFI_WINS: u32 = 10;
/// Niveau de l'infini Difficile dont le défi prend la forme (un niveau normal, progression 0,825).
pub const BASE_LEVEL: u32 = 22;
/// Baisse de la bande visée de l'anticipateur pour les modificateurs qui sortent plus faciles.
pub const LOOK_SHIFT: f32 = 0.1;
/// Graines essayées au plus pour un défi (la première qui livre ce que les modificateurs annoncent).
pub const SEEDS: u64 = 8;

// ---------------------------------------------------------------------------------------------------
// Dates
// ---------------------------------------------------------------------------------------------------

/// Une date du calendrier civil (mois et jour à partir de 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub y: i32,
    pub m: u32,
    pub d: u32,
}

/// Le jour du défi n° 1 : le mardi 1er décembre 2026.
pub const EPOCH: Date = Date { y: 2026, m: 12, d: 1 };

impl Date {
    /// Une date écrite `AAAAMMJJ`, si elle existe.
    pub fn from_ymd(v: u32) -> Option<Date> {
        let date = Date { y: (v / 10_000) as i32, m: v / 100 % 100, d: v % 100 };
        (date.m >= 1 && date.m <= 12 && date.d >= 1 && date.d <= days_in_month(date.y, date.m)).then_some(date)
    }

    /// Jours depuis le 01/01/1970 (calcul en entiers, d'après H. Hinnant, *chrono-Compatible Low-Level Date
    /// Algorithms*).
    pub fn days(self) -> i64 {
        let y = self.y as i64 - (self.m <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = self.m as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.d as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// La date `z` jours après le 01/01/1970.
    pub fn from_days(z: i64) -> Date {
        let z = z + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        Date { y: (yoe + era * 400 + (m <= 2) as i64) as i32, m, d }
    }

    /// Jour de la semaine : 0 lundi … 6 dimanche.
    pub fn weekday(self) -> u32 {
        (self.days() + 3).rem_euclid(7) as u32
    }
}

pub fn is_leap(y: i32) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        2 if is_leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Numéro du défi d'une date (le n° 1 est le 01/12/2026 ; une date plus ancienne donne le n° 1).
pub fn number(date: Date) -> u32 {
    (date.days() - EPOCH.days() + 1).clamp(1, u32::MAX as i64) as u32
}

/// Date du défi n° `day`.
pub fn date_of(day: u32) -> Date {
    Date::from_days(EPOCH.days() + day.max(1) as i64 - 1)
}

// ---------------------------------------------------------------------------------------------------
// Graines
// ---------------------------------------------------------------------------------------------------

/// Sel des graines du jour.
const SALT: u64 = 0xDEF1_0D0A_7E5E_ED00;

/// Mélange deux graines (arithmétique 64 bits, identique sur toutes les plateformes).
fn mix(a: u64, b: u64) -> u64 {
    Rng::new(a ^ b.wrapping_mul(0xD1B5_4A32_D192_ED03)).next_u64()
}

/// Graine du jour `day` : l'index 0 est le défi ; les index 1 à 8 sont réservés à la Tournée du jour.
pub fn seed(day: u32, index: u32) -> u64 {
    mix(mix(SALT ^ DEFI_VERSION as u64, day as u64), index as u64)
}

// ---------------------------------------------------------------------------------------------------
// Modificateurs
// ---------------------------------------------------------------------------------------------------

/// Un modificateur du défi : un compromis, « un plus, mais un moins ». Tous sont passés au générateur avant la
/// génération (famille (a) de `docs/idees/roguelike/plan.md`, §4.2) : le niveau est prouvé gagnable avec eux.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Modifier {
    /// Une place de plus, mais une couleur de plus.
    Place,
    /// Le banc, mais une place de moins.
    Bench,
    /// Des barrières qui se lèvent vite (au premier départ), mais il y en a deux.
    Barriers,
    /// Une couleur de moins, mais des groupes de voyageurs (deux couleurs groupées).
    Groups,
    /// Pas de bus, mais trois garages.
    Garages,
    /// Moins de véhicules, mais des bus partout.
    Buses,
    /// Que des voitures, mais une couleur de plus.
    Cars,
    /// Un grand parking, mais plus de véhicules.
    BigLot,
    /// Un petit parking, mais plein à craquer.
    SmallLot,
}

/// Ce qu'un modificateur touche : deux modificateurs qui touchent la même chose ne vont pas ensemble.
const T_PLACES: u8 = 1;
const T_COLORS: u8 = 2;
const T_VEHICLES: u8 = 4;
const T_GRID: u8 = 8;

impl Modifier {
    pub const ALL: [Modifier; 9] = [
        Modifier::Place,
        Modifier::Bench,
        Modifier::Barriers,
        Modifier::Groups,
        Modifier::Garages,
        Modifier::Buses,
        Modifier::Cars,
        Modifier::BigLot,
        Modifier::SmallLot,
    ];

    pub fn index(self) -> usize {
        Modifier::ALL.iter().position(|&m| m == self).unwrap()
    }

    fn touches(self) -> u8 {
        match self {
            Modifier::Place => T_PLACES | T_COLORS,
            Modifier::Bench => T_PLACES,
            Modifier::Barriers => 0,
            Modifier::Groups => T_COLORS,
            Modifier::Garages => T_VEHICLES,
            Modifier::Buses => T_VEHICLES,
            Modifier::Cars => T_VEHICLES | T_COLORS,
            Modifier::BigLot => T_GRID,
            Modifier::SmallLot => T_GRID,
        }
    }

    /// Deux modificateurs différents vont-ils ensemble le même jour ? Un petit parking perdrait ses garages.
    pub fn compatible(self, other: Modifier) -> bool {
        self != other
            && self.touches() & other.touches() == 0
            && !matches!((self, other), (Modifier::Garages, Modifier::SmallLot) | (Modifier::SmallLot, Modifier::Garages))
    }

    /// Les niveaux de ce modificateur sortent plus faciles que les autres (mesuré : l'anticipateur en gagne 66 à
    /// 69 %, contre 50 à 61 % ailleurs) : le générateur vise alors un peu plus dur ([`LOOK_SHIFT`]).
    fn easier(self) -> bool {
        matches!(self, Modifier::Barriers | Modifier::Buses | Modifier::SmallLot)
    }

    /// Change les paramètres et la part de cases occupées visée.
    fn apply(self, p: &mut GenParams, density: &mut f32) {
        match self {
            Modifier::Place => {
                p.slots += 1;
                p.colors += 1;
            }
            Modifier::Bench => {
                p.bench = true;
                p.slots -= 1;
            }
            Modifier::Barriers => {
                p.barriers = 2;
                p.barrier_k = 1;
            }
            Modifier::Groups => {
                p.colors -= 1;
                p.grouped = 2;
            }
            Modifier::Garages => {
                p.bus_share = 0.0;
                p.garages = 3;
                p.garage_cars = 3;
            }
            Modifier::Buses => {
                p.long_ratio = 0.6;
                p.bus_share = 0.8;
            }
            Modifier::Cars => {
                p.long_ratio = 0.0;
                p.colors += 1;
            }
            Modifier::BigLot => {
                p.w = 8;
                p.h = 10;
                *density = 0.6;
            }
            Modifier::SmallLot => {
                p.w = 5;
                p.h = 7;
                *density = 0.85;
            }
        }
    }
}

/// Les 9 modificateurs d'une semaine, avant d'éviter ceux du dimanche d'avant : un ordre tiré du numéro de la
/// semaine, puis des paires compatibles le samedi (places 5 et 6) et le dimanche (7 et 8). Les places 0 à 4 vont
/// du lundi au vendredi. Seules les places 3 à 8 bougent ici.
fn week_raw(week: i64) -> [Modifier; 9] {
    let mut w = Modifier::ALL;
    Rng::new(mix(SALT ^ 0x5E3A_14E5 ^ DEFI_VERSION as u64, week as u64)).shuffle(&mut w);
    let tail: [Modifier; 6] = w[3..].try_into().unwrap();
    if let Some(t) = weekend(&tail) {
        w[3..].copy_from_slice(&t);
    }
    w
}

/// Range six modificateurs (jeudi, vendredi, samedi ×2, dimanche ×2) pour que les paires du week-end soient
/// compatibles, en gardant l'ordre tiré s'il convient ; sinon la première solution dans l'ordre des indices.
fn weekend(s: &[Modifier; 6]) -> Option<[Modifier; 6]> {
    if s[2].compatible(s[3]) && s[4].compatible(s[5]) {
        return Some(*s);
    }
    for a in 0..6 {
        for b in a + 1..6 {
            if !s[a].compatible(s[b]) {
                continue;
            }
            for c in 0..6 {
                for d in c + 1..6 {
                    if [a, b].contains(&c) || [a, b].contains(&d) || !s[c].compatible(s[d]) {
                        continue;
                    }
                    let rest: Vec<Modifier> = (0..6).filter(|i| ![a, b, c, d].contains(i)).map(|i| s[i]).collect();
                    return Some([rest[0], rest[1], s[a], s[b], s[c], s[d]]);
                }
            }
        }
    }
    None
}

/// Les 9 modificateurs d'une semaine (lundi d'abord) : le lundi ne reprend aucun des deux du dimanche d'avant.
/// Seules les places 0 à 2 bougent ici : le dimanche d'avant ne dépend que de [`week_raw`], sans récurrence.
fn week_mods(week: i64) -> [Modifier; 9] {
    let mut w = week_raw(week);
    let prev = week_raw(week - 1);
    let sunday = [prev[7], prev[8]];
    if let Some(i) = (0..3).find(|&i| !sunday.contains(&w[i])) {
        w.swap(0, i);
    }
    w
}

/// Modificateurs du défi n° `day` : un du lundi au vendredi, deux le samedi et le dimanche.
pub fn modifiers(day: u32) -> Vec<Modifier> {
    let z = date_of(day).days();
    let (week, wd) = ((z + 3).div_euclid(7), (z + 3).rem_euclid(7) as usize);
    let w = week_mods(week);
    match wd {
        5 => vec![w[5], w[6]],
        6 => vec![w[7], w[8]],
        _ => vec![w[wd]],
    }
}

// ---------------------------------------------------------------------------------------------------
// Le niveau
// ---------------------------------------------------------------------------------------------------

/// Paramètres du défi n° `day` : la forme du niveau [`BASE_LEVEL`] de l'infini Difficile, sans ses mécaniques,
/// changée par les modificateurs du jour. Places cadenassées : 2 si + Place est permis, aucune sinon.
pub fn params(day: u32) -> GenParams {
    let (mut p, mut density) = endless_shape(BASE_LEVEL, Skill::Hard);
    let mods = modifiers(day);
    for &m in &mods {
        m.apply(&mut p, &mut density);
    }
    if mods.iter().any(|m| m.easier()) {
        p.look = ((p.look.0 - LOOK_SHIFT).max(0.02), p.look.1 - LOOK_SHIFT);
    }
    p.colors = p.colors.clamp(2, 7);
    p.locked = if DEFI_BOOSTERS[1] { 2.min(7 - p.slots) } else { 0 };
    set_density(&mut p, density);
    p
}

/// Mécaniques d'un niveau : garages, groupes, barrières, banc.
pub fn mechanics(level: &LevelDef) -> u8 {
    (!level.garages.is_empty()) as u8 + (grouped_mask(level) != 0) as u8 + (!level.barriers.is_empty()) as u8 + level.bench as u8
}

/// Le niveau livré a-t-il ce que les paramètres et les modificateurs annoncent ?
pub fn delivers(level: &LevelDef, p: &GenParams, info: &GenInfo, mods: &[Modifier]) -> bool {
    let count = |k: Kind| level.vehicles.iter().filter(|v| v.kind == k.to_u8()).count();
    let base = info.stage == 0
        && (level.w, level.h, level.slots, level.locked) == (p.w, p.h, p.slots, p.locked)
        && level.color_count() == p.colors
        && level.garages.len() == p.garages
        && level.bench == p.bench
        && level.barriers.len() == p.barriers as usize
        && grouped_mask(level).count_ones() as u8 == p.grouped
        && mechanics(level) <= 2;
    base && mods.iter().all(|m| match m {
        Modifier::Garages => count(Kind::Bus) == 0,
        Modifier::Cars => count(Kind::Van) + count(Kind::Bus) == 0,
        Modifier::Buses => count(Kind::Bus) >= 3,
        _ => true,
    })
}

/// Le défi n° `day`, et la graine qui l'a donné (0 : la première). Si aucune des [`SEEDS`] graines ne livre ce
/// que les modificateurs annoncent (jamais vu sur la période testée), le niveau de la première.
pub fn level_info(day: u32) -> (LevelDef, u64, GenInfo) {
    let p = params(day);
    let mods = modifiers(day);
    let base = seed(day, 0);
    let mut first = None;
    for k in 0..SEEDS {
        let s = if k == 0 { base } else { mix(base, k) };
        let (level, info) = generate_info(&p, s);
        if delivers(&level, &p, &info, &mods) {
            return (level, k, info);
        }
        first.get_or_insert((level, k, info));
    }
    first.unwrap()
}

/// Le défi n° `day`.
pub fn level(day: u32) -> LevelDef {
    level_info(day).0
}

/// Empreinte FNV-1a 64 bits du JSON d'un niveau.
pub fn fingerprint(level: &LevelDef) -> u64 {
    level.to_json().bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01B3))
}

/// Code court d'un niveau (4 caractères hexadécimaux), montré à la victoire et dans le partage.
pub fn code(level: &LevelDef) -> String {
    let f = fingerprint(level);
    format!("{:04x}", (f ^ (f >> 16) ^ (f >> 32) ^ (f >> 48)) & 0xFFFF)
}

/// Empreinte des défis n° `from` à `to` (inclus) : la vérification WASM la recalcule (`examples/defi_empreinte.rs`).
pub fn fingerprint_range(from: u32, to: u32) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for day in from..=to {
        for b in fingerprint(&level(day)).to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x0100_0000_01B3);
        }
    }
    h
}

// ---------------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::{self, Solve};

    /// Dernier jour de la période figée : le 31/12/2027 (n° 396).
    const LAST: u32 = 396;

    #[test]
    fn dates() {
        assert_eq!(Date::from_days(0), Date { y: 1970, m: 1, d: 1 });
        assert_eq!(EPOCH.weekday(), 1, "le 01/12/2026 est un mardi");
        assert_eq!(number(EPOCH), 1);
        assert_eq!(number(Date { y: 2026, m: 11, d: 3 }), 1);
        assert_eq!(date_of(LAST), Date { y: 2027, m: 12, d: 31 });
        assert_eq!(date_of(LAST).weekday(), 4, "le 31/12/2027 est un vendredi");
        assert_eq!(number(Date { y: 2028, m: 3, d: 1 }) - number(Date { y: 2028, m: 2, d: 28 }), 2, "2028 est bissextile");
        assert_eq!(Date::from_ymd(20280229), Some(Date { y: 2028, m: 2, d: 29 }));
        assert_eq!(Date::from_ymd(20270229), None);
        assert_eq!(Date::from_ymd(20261301), None);
        // Aller et retour, jour par jour, de 1990 à 2110 (2000 bissextile, 2100 non).
        let start = Date { y: 1990, m: 1, d: 1 }.days();
        let mut prev = Date::from_days(start - 1);
        for z in start..start + 120 * 366 {
            let d = Date::from_days(z);
            assert_eq!(d.days(), z);
            assert!(d > prev && d.d <= days_in_month(d.y, d.m));
            assert_eq!(d.weekday(), (prev.weekday() + 1) % 7);
            prev = d;
        }
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(2100, 2), 28);
    }

    /// Chaque ensemble de six modificateurs (ceux du jeudi au dimanche) se range en deux paires compatibles :
    /// le week-end trouve toujours ses paires.
    #[test]
    fn every_weekend_has_compatible_pairs() {
        let n = Modifier::ALL.len();
        let mut sets = 0;
        for mask in 0u32..1 << n {
            if mask.count_ones() != 6 {
                continue;
            }
            let s: Vec<Modifier> = (0..n).filter(|i| mask >> i & 1 == 1).map(|i| Modifier::ALL[i]).collect();
            let t = weekend(&s.clone().try_into().unwrap()).unwrap_or_else(|| panic!("{s:?}"));
            assert!(t[2].compatible(t[3]) && t[4].compatible(t[5]));
            let mut a = s.clone();
            let mut b = t.to_vec();
            a.sort_by_key(|m| m.index());
            b.sort_by_key(|m| m.index());
            assert_eq!(a, b);
            sets += 1;
        }
        assert_eq!(sets, 84);
    }

    /// Un modificateur par jour en semaine, deux compatibles le week-end ; aucun modificateur ne revient deux
    /// jours de suite, ni dans la même semaine ; chacun revient chaque semaine.
    #[test]
    fn modifier_calendar() {
        let mut prev: Vec<Modifier> = Vec::new();
        let mut week: Vec<Modifier> = Vec::new();
        for day in 1..=1500 {
            let m = modifiers(day);
            let wd = date_of(day).weekday();
            assert_eq!(m.len(), if wd >= 5 { 2 } else { 1 }, "n° {day}");
            if m.len() == 2 {
                assert!(m[0].compatible(m[1]), "n° {day} : {m:?}");
            }
            assert!(m.iter().all(|x| !prev.contains(x)), "n° {day} : {prev:?} puis {m:?}");
            if wd == 0 {
                week.clear();
            }
            assert!(m.iter().all(|x| !week.contains(x)), "n° {day}");
            week.extend(&m);
            if wd == 6 && day > 6 {
                assert_eq!(week.len(), 9, "n° {day}");
            }
            prev = m;
        }
    }

    #[test]
    fn deterministic_and_pure() {
        for day in [1, 5, 6, 40] {
            assert_eq!(params(day), params(day));
            assert_eq!(level(day), level(day));
            assert_ne!(seed(day, 0), seed(day, 1));
            assert_ne!(seed(day, 0), seed(day + 1, 0));
        }
        assert_eq!(code(&level(1)).len(), 4);
    }

    /// Empreinte des défis n° 1 à 396 (01/12/2026 au 31/12/2027), niveaux à banc compris : figée le 01/12/2026.
    /// Si ce test échoue, une retouche a changé des défis déjà publiés : la refaire sans toucher au défi, ou
    /// monter [`DEFI_VERSION`] (tous les défis changent alors, passés compris).
    const DEFIS_2027: u64 = 0x0FAE_1933_262C_F4CB;

    /// Les défis du 01/12/2026 au 31/12/2027 : valides, prouvés par le solveur et rejoués gagnants dans le
    /// moteur, gagnables avec leur par, avec ce que leurs modificateurs annoncent ; assez rapides à générer (en
    /// release) ; et leur empreinte est celle qui est figée.
    #[test]
    fn defis_of_the_period_are_solvable_and_frozen() {
        let mut print = 0xCBF2_9CE4_8422_2325u64;
        let (mut retries, mut worst) = (0u64, (0u128, 0u32));
        for day in 1..=LAST {
            let t0 = std::time::Instant::now();
            let (level, k, info) = level_info(day);
            let dt = t0.elapsed().as_micros();
            if dt > worst.0 {
                worst = (dt, day);
            }
            retries += k;
            let p = params(day);
            assert!(delivers(&level, &p, &info, &modifiers(day)), "n° {day} : {:?} {}", modifiers(day), level.to_json());
            level.validate().unwrap_or_else(|e| panic!("n° {day} : {e:?}"));
            match solver::solve(&level, 200_000) {
                Solve::Solved(path) => assert!(solver::replay(&level, &path), "n° {day}"),
                r => panic!("n° {day} : {r:?}"),
            }
            assert!(level.par >= 1 && level.par <= level.slots, "n° {day}");
            let tight = LevelDef { slots: level.par, ..level.clone() };
            assert!(matches!(solver::solve(&tight, 200_000), Solve::Solved(_)), "n° {day} : par {}", level.par);
            for b in fingerprint(&level).to_le_bytes() {
                print = (print ^ b as u64).wrapping_mul(0x0100_0000_01B3);
            }
        }
        println!("défis 1..={LAST} : {retries} graines de plus, pire {} ms (n° {})", worst.0 / 1000, worst.1);
        if cfg!(not(debug_assertions)) {
            assert!(worst.0 < 1_500_000, "n° {} trop lent : {} ms", worst.1, worst.0 / 1000);
        }
        assert_eq!(print, fingerprint_range(1, LAST));
        assert_eq!(print, DEFIS_2027, "0x{print:016X}");
    }
}

#[cfg(test)]
mod calibrate {
    use super::*;
    use crate::solver;

    /// Rapport de mesure des modificateurs (hors suite normale) :
    /// `cargo test --release --lib defi::calibrate -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn report_modifiers() {
        let n = Modifier::ALL.len();
        // Par modificateur : jours, graines de plus, temps, part gagnée par l'anticipateur, pénalité > 0.
        let mut stats = vec![(0u32, 0u64, 0u128, 0f32, 0u32); n];
        let mut plain = (0u32, 0f32);
        for day in 1..=396 {
            let t0 = std::time::Instant::now();
            let (level, k, info) = level_info(day);
            let dt = t0.elapsed().as_micros();
            let look = solver::difficulty(&level, 40, 7).lookahead_win;
            plain = (plain.0 + 1, plain.1 + look);
            for m in modifiers(day) {
                let s = &mut stats[m.index()];
                s.0 += 1;
                s.1 += k;
                s.2 = s.2.max(dt);
                s.3 += look;
                s.4 += (info.penalty > 0.0) as u32;
            }
        }
        println!("tous : {} jours, anticipateur {:.2}", plain.0, plain.1 / plain.0 as f32);
        // Repères : la forme seule (sans modificateur), et le vrai niveau 22 de l'infini Difficile, sur 60 graines.
        let (mut base, density) = endless_shape(BASE_LEVEL, Skill::Hard);
        base.locked = 0;
        set_density(&mut base, density);
        for (name, p) in [("forme seule", base), ("infini 22", crate::gen::endless_params(BASE_LEVEL, Skill::Hard))] {
            let look: f32 = (0..60u64).map(|s| solver::difficulty(&crate::gen::generate(&p, 0xBA5E ^ s * 7919), 40, 7).lookahead_win).sum();
            println!("{name} : anticipateur {:.2}", look / 60.0);
        }
        for (i, s) in stats.iter().enumerate() {
            println!(
                "{:?} : {} jours, {} graines de plus, pire {} ms, anticipateur {:.2}, pénalité > 0 : {}",
                Modifier::ALL[i],
                s.0,
                s.1,
                s.2 / 1000,
                s.3 / s.0.max(1) as f32,
                s.4
            );
        }
    }
}
