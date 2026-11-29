//! Générateur procédural de niveaux, toujours résolubles.
//!
//! ÉBAUCHE — à remplacer par l'implémentation complète (branche feat/generator).

use crate::logic::{Dir, Kind, LevelDef, VehicleDef};
use crate::rng::Rng;
use crate::skill::Skill;

#[derive(Clone, Debug)]
pub struct GenParams {
    pub w: i32,
    pub h: i32,
    pub colors: usize,
    /// Véhicules posés dans le parking (hors garages).
    pub vehicles: usize,
    /// Part de véhicules longs (camionnettes et bus), 0..1.
    pub long_ratio: f32,
    pub garages: usize,
    /// Voitures par garage.
    pub garage_cars: usize,
    pub slots: u8,
    pub locked: u8,
    /// 0 = facile (beaucoup de marge sur les places), 1 = très serré.
    pub tightness: f32,
}

/// Paramètres du n-ième niveau du mode infini (n commence à 1).
pub fn endless_params(n: u32, skill: Skill) -> GenParams {
    let n = n as i32 + skill.index() as i32 * 4;
    GenParams {
        w: (5 + n / 4).min(8),
        h: (6 + n / 4).min(9),
        colors: (3 + n as usize / 3).min(7),
        vehicles: (10 + 2 * n as usize).min(34),
        long_ratio: 0.25,
        garages: if n > 3 { 1 } else { 0 },
        garage_cars: 3,
        slots: 5,
        locked: 2,
        tightness: (0.3 + n as f32 * 0.03).min(0.85),
    }
}

/// Génère un niveau résoluble. ÉBAUCHE : niveau trivial en colonnes.
pub fn generate(p: &GenParams, seed: u64) -> LevelDef {
    let mut rng = Rng::new(seed);
    let mut vehicles = Vec::new();
    let mut queue = Vec::new();
    for x in 0..p.w {
        for y in 0..p.h.min(3) {
            let color = rng.below(p.colors.max(1)) as u8;
            vehicles.push(VehicleDef { x, y, dir: Dir::Up.to_u8(), kind: Kind::Car.to_u8(), color });
            queue.extend(std::iter::repeat(color).take(Kind::Car.capacity() as usize));
        }
    }
    LevelDef { w: p.w, h: p.h, vehicles, garages: vec![], slots: p.slots, locked: p.locked, queue, tier: 0 }
}
