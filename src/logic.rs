//! Règles du jeu, sans rendu ni entrée/sortie.
//!
//! Un niveau ([`LevelDef`]) décrit un parking (grille `w × h`) rempli de véhicules fléchés, des garages
//! qui font sortir des voitures l'une après l'autre, des places d'attente (dont certaines verrouillées)
//! et une file de passagers colorés.
//!
//! Toucher un véhicule le fait rouler tout droit dans le sens de sa flèche. Si la voie jusqu'au bord du
//! parking est libre et qu'une place d'attente est libre, il sort et se gare. Les passagers montent dans
//! l'ordre de la file : celui de devant monte dans un véhicule garé de sa couleur (le plus ancien
//! d'abord). Un véhicule plein s'en va et libère sa place. On gagne quand tout le monde est parti.
//!
//! Deux mécaniques s'ajoutent (chapitre 2) :
//! - **les groupes de voyageurs** ([`LevelDef::groups`]) : un groupe de 2 ou 3 monte d'un bloc dans le
//!   plus ancien véhicule garé de sa couleur qui a assez de sièges ; un véhicule à qui il reste des
//!   sièges que plus aucun groupe ne peut remplir exactement ne partira jamais (« siège perdu ») ;
//! - **les barrières de couleur** ([`LevelDef::barriers`]) : une case qui bloque les voies tant que
//!   `k` véhicules de sa couleur ne sont pas partis pleins.
//!
//! Le chapitre 3 (v0.5) ajoute **le banc** ([`LevelDef::bench`]) : une place à côté de la tête de file.
//! Toucher la personne de tête l'y assoit ([`GameState::sit`]) et la file avance. Elle monte en priorité
//! dès qu'un véhicule garé de sa couleur a un siège libre ; le banc reste pris jusque-là. Un groupe ne
//! s'assoit pas (spécification : `docs/idees/banc.md`).
//!
//! On perd ([`GameState::defeat`]) sur un siège perdu, ou quand personne ne peut monter et qu'aucun
//! coup n'est possible : aucune place libre, ou aucun véhicule libre de sortir, et personne à asseoir.
//!
//! Le moteur est « instantané » : chaque action modifie l'état tout de suite. Le rendu anime ensuite les
//! événements renvoyés, et décide du rythme d'embarquement grâce à [`GameState::board_one`].

use nanoserde::{DeJson, SerJson};

pub type Color = u8;

/// Nombre maximal de couleurs prévu par la palette du rendu.
pub const MAX_COLORS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    pub fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    pub fn from_u8(v: u8) -> Dir {
        match v % 4 {
            0 => Dir::Up,
            1 => Dir::Down,
            2 => Dir::Left,
            _ => Dir::Right,
        }
    }

    pub fn to_u8(self) -> u8 {
        match self {
            Dir::Up => 0,
            Dir::Down => 1,
            Dir::Left => 2,
            Dir::Right => 3,
        }
    }

    /// Angle de rotation (radians, sens horaire à l'écran, y vers le bas) d'un sprite dessiné pointant
    /// vers le haut.
    pub fn angle(self) -> f32 {
        use std::f32::consts::{FRAC_PI_2, PI};
        match self {
            Dir::Up => 0.0,
            Dir::Right => FRAC_PI_2,
            Dir::Down => PI,
            Dir::Left => -FRAC_PI_2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Car,
    Van,
    Bus,
}

impl Kind {
    /// Nombre de cases occupées.
    pub fn len(self) -> i32 {
        match self {
            Kind::Car => 1,
            Kind::Van => 2,
            Kind::Bus => 3,
        }
    }

    /// Nombre de passagers.
    pub fn capacity(self) -> u32 {
        match self {
            Kind::Car => 4,
            Kind::Van => 6,
            Kind::Bus => 10,
        }
    }

    pub fn from_u8(v: u8) -> Kind {
        match v {
            1 => Kind::Van,
            2 => Kind::Bus,
            _ => Kind::Car,
        }
    }

    pub fn to_u8(self) -> u8 {
        match self {
            Kind::Car => 0,
            Kind::Van => 1,
            Kind::Bus => 2,
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Description d'un niveau (sérialisable)
// ---------------------------------------------------------------------------------------------------

/// Un véhicule posé dans le parking. `(x, y)` est la case de **tête** (celle vers laquelle pointe la
/// flèche) ; le corps s'étend derrière, dans le sens opposé à `dir`, sur `Kind::len()` cases.
#[derive(Clone, Debug, PartialEq, Eq, SerJson, DeJson)]
pub struct VehicleDef {
    pub x: i32,
    pub y: i32,
    /// 0 haut, 1 bas, 2 gauche, 3 droite.
    pub dir: u8,
    /// 0 voiture, 1 camionnette, 2 bus.
    pub kind: u8,
    pub color: u8,
}

/// Un garage : une case fixe qui fait sortir ses voitures, une par une, sur la case devant lui
/// (`(x, y) + dir`). Les voitures sortent avec la direction du garage.
#[derive(Clone, Debug, PartialEq, Eq, SerJson, DeJson)]
pub struct GarageDef {
    pub x: i32,
    pub y: i32,
    pub dir: u8,
    /// Couleurs des voitures, dans l'ordre de sortie.
    pub cars: Vec<u8>,
}

/// Une barrière de couleur, posée sur une case vide du parking : un obstacle tant que `k` véhicules de
/// sa couleur ne sont pas partis pleins (les voitures sorties d'un garage comptent), puis la case
/// redevient vide pour de bon.
#[derive(Clone, Debug, Default, PartialEq, Eq, SerJson, DeJson)]
pub struct BarrierDef {
    pub x: i32,
    pub y: i32,
    pub color: u8,
    /// Départs de sa couleur nécessaires pour la lever : 1 à 3.
    pub k: u8,
}

/// Nombre maximal de barrières d'un niveau.
pub const MAX_BARRIERS: usize = 2;
/// Taille maximale d'un groupe de voyageurs.
pub const MAX_GROUP: u8 = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq, SerJson, DeJson)]
pub struct LevelDef {
    pub w: i32,
    pub h: i32,
    pub vehicles: Vec<VehicleDef>,
    pub garages: Vec<GarageDef>,
    /// Places d'attente ouvertes.
    pub slots: u8,
    /// Places supplémentaires, verrouillées (un bonus en ouvre une).
    pub locked: u8,
    /// Couleurs des passagers, de l'avant de la file vers l'arrière.
    pub queue: Vec<u8>,
    /// 0 normal, 1 difficile, 2 très difficile (affichage).
    pub tier: u8,
    /// « Par » : nombre de places occupées en même temps qui suffit pour gagner (le minimum connu,
    /// donné par le solveur). Sert à la 3e étoile. 0 : inconnu (alors les places ouvertes).
    #[nserde(default)]
    pub par: u8,
    /// Tailles des groupes de voyageurs (1 à 3), dans l'ordre de la file ; leur somme vaut
    /// `queue.len()` et chaque groupe est d'une seule couleur. Vide : tout le monde voyage seul.
    #[nserde(default)]
    pub groups: Vec<u8>,
    /// Barrières de couleur (au plus [`MAX_BARRIERS`]).
    #[nserde(default)]
    pub barriers: Vec<BarrierDef>,
    /// Le niveau a un banc d'une place à côté de la tête de file (v0.5, chapitre 3).
    #[nserde(default)]
    pub bench: bool,
}

impl VehicleDef {
    pub fn cells(&self) -> Vec<(i32, i32)> {
        vehicle_cells(self.x, self.y, Dir::from_u8(self.dir), Kind::from_u8(self.kind))
    }
}

impl GarageDef {
    pub fn front(&self) -> (i32, i32) {
        let (dx, dy) = Dir::from_u8(self.dir).delta();
        (self.x + dx, self.y + dy)
    }
}

/// Cases occupées par un véhicule de tête `(x, y)`.
pub fn vehicle_cells(x: i32, y: i32, dir: Dir, kind: Kind) -> Vec<(i32, i32)> {
    let (dx, dy) = dir.delta();
    (0..kind.len()).map(|i| (x - dx * i, y - dy * i)).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LevelError {
    OutOfBounds(usize),
    Overlap((i32, i32)),
    GarageFrontBlocked(usize),
    TooManyColors,
    ColorCountMismatch { color: u8, seats: u32, people: u32 },
    NoSlots,
    /// La somme des tailles des groupes ne vaut pas la longueur de la file.
    GroupSum { groups: usize, people: usize },
    /// Groupe d'une taille hors de 1 à 3 (index du groupe).
    GroupSize(usize),
    /// Groupe de plusieurs couleurs (index du groupe).
    GroupColors(usize),
    /// Plus de [`MAX_BARRIERS`] barrières.
    TooManyBarriers,
    /// Barrière hors de la grille, sur un véhicule, un garage, la case de sortie d'un garage ou une
    /// autre barrière (index de la barrière).
    BarrierCell(usize),
    /// `k` hors de 1 à 3, ou plus grand que le nombre de véhicules de sa couleur (index de la barrière).
    BarrierK(usize),
}

impl LevelDef {
    /// Nombre de couleurs utilisées (plus grande couleur + 1).
    pub fn color_count(&self) -> usize {
        let mut m = 0usize;
        for v in &self.vehicles {
            m = m.max(v.color as usize + 1);
        }
        for g in &self.garages {
            for &c in &g.cars {
                m = m.max(c as usize + 1);
            }
        }
        for &c in &self.queue {
            m = m.max(c as usize + 1);
        }
        m
    }

    /// Nombre total de véhicules (parking + garages).
    pub fn vehicle_count(&self) -> usize {
        self.vehicles.len() + self.garages.iter().map(|g| g.cars.len()).sum::<usize>()
    }

    /// Vérifie la cohérence du niveau : rien hors grille, pas de chevauchement, et autant de sièges que
    /// de passagers pour chaque couleur. Ne vérifie pas qu'il est résoluble (c'est le rôle du solveur).
    pub fn validate(&self) -> Result<(), LevelError> {
        if self.slots == 0 {
            return Err(LevelError::NoSlots);
        }
        if self.color_count() > MAX_COLORS {
            return Err(LevelError::TooManyColors);
        }
        let inb = |(x, y): (i32, i32)| x >= 0 && y >= 0 && x < self.w && y < self.h;
        let mut occ = vec![false; (self.w * self.h).max(0) as usize];
        let put = |c: (i32, i32), occ: &mut Vec<bool>| -> Result<(), LevelError> {
            let i = (c.1 * self.w + c.0) as usize;
            if occ[i] {
                return Err(LevelError::Overlap(c));
            }
            occ[i] = true;
            Ok(())
        };
        for (i, v) in self.vehicles.iter().enumerate() {
            for c in v.cells() {
                if !inb(c) {
                    return Err(LevelError::OutOfBounds(i));
                }
                put(c, &mut occ)?;
            }
        }
        for (i, g) in self.garages.iter().enumerate() {
            if !inb((g.x, g.y)) {
                return Err(LevelError::OutOfBounds(self.vehicles.len() + i));
            }
            put((g.x, g.y), &mut occ)?;
        }
        for (i, g) in self.garages.iter().enumerate() {
            let f = g.front();
            if !g.cars.is_empty() {
                if !inb(f) || occ[(f.1 * self.w + f.0) as usize] {
                    return Err(LevelError::GarageFrontBlocked(i));
                }
                // La première voiture du garage occupera cette case : on la réserve.
                occ[(f.1 * self.w + f.0) as usize] = true;
            }
        }
        let n = self.color_count();
        let mut seats = vec![0u32; n];
        let mut people = vec![0u32; n];
        for v in &self.vehicles {
            seats[v.color as usize] += Kind::from_u8(v.kind).capacity();
        }
        for g in &self.garages {
            for &c in &g.cars {
                seats[c as usize] += Kind::Car.capacity();
            }
        }
        for &c in &self.queue {
            people[c as usize] += 1;
        }
        for c in 0..n {
            if seats[c] != people[c] {
                return Err(LevelError::ColorCountMismatch { color: c as u8, seats: seats[c], people: people[c] });
            }
        }
        if !self.groups.is_empty() {
            let sum: usize = self.groups.iter().map(|&g| g as usize).sum();
            if sum != self.queue.len() {
                return Err(LevelError::GroupSum { groups: sum, people: self.queue.len() });
            }
            let mut i = 0;
            for (gi, &g) in self.groups.iter().enumerate() {
                if g == 0 || g > MAX_GROUP {
                    return Err(LevelError::GroupSize(gi));
                }
                let members = &self.queue[i..i + g as usize];
                if members.iter().any(|&c| c != members[0]) {
                    return Err(LevelError::GroupColors(gi));
                }
                i += g as usize;
            }
        }
        if self.barriers.len() > MAX_BARRIERS {
            return Err(LevelError::TooManyBarriers);
        }
        let mut vehicles_of = vec![0u32; n.max(MAX_COLORS)];
        for v in &self.vehicles {
            vehicles_of[v.color as usize] += 1;
        }
        for g in &self.garages {
            for &c in &g.cars {
                vehicles_of[c as usize] += 1;
            }
        }
        for (bi, b) in self.barriers.iter().enumerate() {
            let c = (b.x, b.y);
            if !inb(c) || occ[(c.1 * self.w + c.0) as usize] || self.garages.iter().any(|g| g.front() == c) {
                return Err(LevelError::BarrierCell(bi));
            }
            occ[(c.1 * self.w + c.0) as usize] = true;
            if b.k == 0 || b.k > 3 || b.color as usize >= vehicles_of.len() || b.k as u32 > vehicles_of[b.color as usize] {
                return Err(LevelError::BarrierK(bi));
            }
        }
        Ok(())
    }

    /// Tailles des groupes de la file, dans l'ordre : `groups`, ou des 1 si le niveau n'a pas de
    /// groupes (ou des groupes incohérents avec la file).
    pub fn group_sizes(&self) -> Vec<u8> {
        let sum: usize = self.groups.iter().map(|&g| g as usize).sum();
        if self.groups.is_empty() || sum != self.queue.len() || self.groups.contains(&0) {
            vec![1; self.queue.len()]
        } else {
            self.groups.clone()
        }
    }

    /// Le niveau a au moins un groupe de plus d'une personne.
    pub fn has_groups(&self) -> bool {
        self.group_sizes().iter().any(|&g| g > 1)
    }

    /// « Par » utilisable : le par connu, sinon les places ouvertes.
    pub fn par_or_open(&self) -> u8 {
        if self.par == 0 {
            self.slots
        } else {
            self.par.min(self.slots)
        }
    }

    pub fn to_json(&self) -> String {
        self.serialize_json()
    }

    pub fn from_json(s: &str) -> Result<LevelDef, nanoserde::DeJsonErr> {
        LevelDef::deserialize_json(s)
    }
}

// ---------------------------------------------------------------------------------------------------
// État de partie
// ---------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VState {
    /// Encore dans son garage.
    InGarage,
    /// Dans le parking.
    Lot,
    /// Garé sur une place d'attente (index de la place).
    Slot(usize),
    /// Parti, plein.
    Gone,
}

#[derive(Clone, Debug)]
pub struct Vehicle {
    pub id: usize,
    pub kind: Kind,
    pub color: Color,
    pub dir: Dir,
    /// Case de tête dans le parking (pour une voiture de garage : la case devant le garage).
    pub x: i32,
    pub y: i32,
    pub state: VState,
    /// Passagers déjà montés.
    pub filled: u32,
    /// Garage d'origine, le cas échéant.
    pub garage: Option<usize>,
    /// Ordre d'arrivée sur les places d'attente (pour départager l'embarquement).
    pub parked_seq: u32,
}

impl Vehicle {
    pub fn cells(&self) -> Vec<(i32, i32)> {
        vehicle_cells(self.x, self.y, self.dir, self.kind)
    }

    pub fn remaining(&self) -> u32 {
        self.kind.capacity() - self.filled
    }
}

#[derive(Clone, Debug)]
pub struct Garage {
    pub x: i32,
    pub y: i32,
    pub dir: Dir,
    /// Identifiants des voitures du garage, dans l'ordre de sortie.
    pub cars: Vec<usize>,
    /// Index de la prochaine voiture à sortir.
    pub next: usize,
}

impl Garage {
    pub fn front(&self) -> (i32, i32) {
        let (dx, dy) = self.dir.delta();
        (self.x + dx, self.y + dy)
    }

    pub fn remaining(&self) -> usize {
        self.cars.len() - self.next
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Vehicle(usize),
    Garage(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocker {
    Vehicle(usize),
    Garage(usize),
    /// Une barrière fermée (index dans [`GameState::barriers`]).
    Barrier(usize),
}

/// Une barrière de couleur, côté partie. Son compteur se déduit de l'état (véhicules de sa couleur
/// partis pleins) : rien n'est stocké, Annuler la restaure d'elle-même.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Barrier {
    pub x: i32,
    pub y: i32,
    pub color: Color,
    /// Départs de sa couleur nécessaires pour la lever.
    pub k: u32,
}

/// État d'une barrière, pour l'affichage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarrierState {
    pub x: i32,
    pub y: i32,
    pub color: Color,
    pub k: u32,
    /// Départs de sa couleur qui manquent encore (0 : levée).
    pub left: u32,
    pub open: bool,
}

/// Cause d'une défaite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Defeat {
    /// Ce véhicule garé ne partira jamais : les sièges qui lui restent ne s'obtiennent en
    /// additionnant aucune des tailles de groupes restants de sa couleur. Prioritaire sur les autres.
    LostSeat(usize),
    /// Toutes les places ouvertes sont prises, personne ne peut monter ni s'asseoir.
    SlotsFull,
    /// Des places sont libres, mais aucun véhicule ne peut sortir et personne ne peut monter (en
    /// pratique : une barrière fermée coupe les dernières voies).
    NoMove,
}

/// Ce qui se passe quand on touche un véhicule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TapResult {
    /// Le véhicule sort et se gare sur `slot`. `spawned` : voitures sorties de leur garage dans la foulée.
    Exit { id: usize, slot: usize, spawned: Vec<usize> },
    /// Bloqué par `blocker`, après `free` cases libres.
    Blocked { id: usize, blocker: Blocker, free: i32 },
    /// La voie est libre mais aucune place d'attente n'est libre.
    NoFreeSlot { id: usize },
    /// Ce véhicule n'est pas dans le parking.
    NotInLot,
}

/// Un passager vient de monter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boarding {
    pub vehicle: usize,
    pub slot: usize,
    pub color: Color,
    /// Index du passager dans la file d'origine.
    pub person: usize,
    /// Le véhicule est plein et s'en va (sa place est libérée).
    pub departed: bool,
    /// Le passager venait du banc (et non de la tête de file).
    pub from_bench: bool,
}

/// Pourquoi la personne de tête ne peut pas s'asseoir sur le banc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SitRefusal {
    /// Le niveau n'a pas de banc.
    NoBench,
    /// La file est vide.
    Empty,
    /// Le banc est déjà pris.
    Taken,
    /// La tête est un groupe (ou un groupe est en train de monter) : il ne tient pas sur le banc.
    Group,
    /// La tête a déjà un véhicule : elle va monter.
    Boarding,
}

#[derive(Clone, Debug)]
pub struct GameState {
    pub w: i32,
    pub h: i32,
    pub vehicles: Vec<Vehicle>,
    pub garages: Vec<Garage>,
    pub grid: Vec<Cell>,
    /// Places d'attente : `Some(id)` si occupée. Les `unlocked` premières sont utilisables.
    pub slots: Vec<Option<usize>>,
    pub unlocked: usize,
    /// File d'origine ; `queue_order[i]` = index du passager d'origine à la position `i`.
    pub queue: Vec<Color>,
    pub queue_order: Vec<usize>,
    /// Position du passager de devant dans `queue_order`.
    pub head: usize,
    /// Groupe de chaque passager d'origine (index dans `group_len`). Les membres d'un groupe sont
    /// toujours consécutifs dans `queue_order`, même après l'aimant.
    pub group_id: Vec<u32>,
    /// Taille de chaque groupe (1 : voyageur seul).
    pub group_len: Vec<u8>,
    /// Barrières de couleur.
    pub barriers: Vec<Barrier>,
    /// Le niveau a un banc.
    pub has_bench: bool,
    /// Personne assise sur le banc (index dans la file d'origine).
    pub bench: Option<usize>,
    park_counter: u32,
    /// Véhicule où monte le groupe en cours, quand une partie seulement de ses membres est montée.
    group_vehicle: Option<usize>,
    /// Au moins un groupe de plus d'une personne.
    grouped: bool,
}

impl GameState {
    pub fn new(level: &LevelDef) -> GameState {
        let mut vehicles = Vec::with_capacity(level.vehicle_count());
        for v in &level.vehicles {
            let id = vehicles.len();
            vehicles.push(Vehicle {
                id,
                kind: Kind::from_u8(v.kind),
                color: v.color,
                dir: Dir::from_u8(v.dir),
                x: v.x,
                y: v.y,
                state: VState::Lot,
                filled: 0,
                garage: None,
                parked_seq: 0,
            });
        }
        let mut garages = Vec::with_capacity(level.garages.len());
        for (gi, g) in level.garages.iter().enumerate() {
            let (fx, fy) = g.front();
            let mut cars = Vec::with_capacity(g.cars.len());
            for &c in &g.cars {
                let id = vehicles.len();
                vehicles.push(Vehicle {
                    id,
                    kind: Kind::Car,
                    color: c,
                    dir: Dir::from_u8(g.dir),
                    x: fx,
                    y: fy,
                    state: VState::InGarage,
                    filled: 0,
                    garage: Some(gi),
                    parked_seq: 0,
                });
                cars.push(id);
            }
            garages.push(Garage { x: g.x, y: g.y, dir: Dir::from_u8(g.dir), cars, next: 0 });
        }
        let total_slots = (level.slots + level.locked) as usize;
        let sizes = level.group_sizes();
        let mut group_id = Vec::with_capacity(level.queue.len());
        for (gi, &g) in sizes.iter().enumerate() {
            group_id.extend(std::iter::repeat(gi as u32).take(g as usize));
        }
        let barriers = level.barriers.iter().map(|b| Barrier { x: b.x, y: b.y, color: b.color, k: b.k as u32 }).collect();
        let mut st = GameState {
            w: level.w,
            h: level.h,
            vehicles,
            garages,
            grid: vec![Cell::Empty; (level.w * level.h).max(0) as usize],
            slots: vec![None; total_slots],
            unlocked: level.slots as usize,
            queue: level.queue.clone(),
            queue_order: (0..level.queue.len()).collect(),
            head: 0,
            group_id,
            grouped: sizes.iter().any(|&g| g > 1),
            group_len: sizes,
            barriers,
            has_bench: level.bench,
            bench: None,
            park_counter: 0,
            group_vehicle: None,
        };
        for v in &st.vehicles {
            if v.state == VState::Lot {
                for c in v.cells() {
                    let i = st.idx(c);
                    st.grid[i] = Cell::Vehicle(v.id);
                }
            }
        }
        for gi in 0..st.garages.len() {
            let g = &st.garages[gi];
            let i = st.idx((g.x, g.y));
            st.grid[i] = Cell::Garage(gi);
        }
        st.spawn_garages();
        st
    }

    #[inline]
    pub fn in_bounds(&self, (x, y): (i32, i32)) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }

    #[inline]
    pub fn idx(&self, (x, y): (i32, i32)) -> usize {
        (y * self.w + x) as usize
    }

    pub fn cell(&self, c: (i32, i32)) -> Cell {
        if self.in_bounds(c) {
            self.grid[self.idx(c)]
        } else {
            Cell::Empty
        }
    }

    /// Fait sortir des garages les voitures dont la case de sortie est libre. Renvoie leurs ids.
    fn spawn_garages(&mut self) -> Vec<usize> {
        let mut spawned = Vec::new();
        for gi in 0..self.garages.len() {
            let g = &self.garages[gi];
            if g.next >= g.cars.len() {
                continue;
            }
            let f = g.front();
            if !self.in_bounds(f) || self.cell(f) != Cell::Empty {
                continue;
            }
            let id = g.cars[g.next];
            self.garages[gi].next += 1;
            self.vehicles[id].state = VState::Lot;
            let i = self.idx(f);
            self.grid[i] = Cell::Vehicle(id);
            spawned.push(id);
        }
        spawned
    }

    /// Premier obstacle sur la route de sortie d'un véhicule du parking, avec le nombre de cases libres
    /// avant lui. `None` si la voie est libre jusqu'au bord.
    pub fn obstacle(&self, id: usize) -> Option<(Blocker, i32)> {
        let v = &self.vehicles[id];
        let (dx, dy) = v.dir.delta();
        let (mut x, mut y) = (v.x + dx, v.y + dy);
        let mut free = 0;
        while self.in_bounds((x, y)) {
            match self.grid[self.idx((x, y))] {
                Cell::Empty => {
                    if let Some(b) = self.closed_barrier_at((x, y)) {
                        return Some((Blocker::Barrier(b), free));
                    }
                }
                Cell::Vehicle(o) => return Some((Blocker::Vehicle(o), free)),
                Cell::Garage(g) => return Some((Blocker::Garage(g), free)),
            }
            free += 1;
            x += dx;
            y += dy;
        }
        None
    }

    pub fn can_exit(&self, id: usize) -> bool {
        self.vehicles[id].state == VState::Lot && self.obstacle(id).is_none()
    }

    /// Véhicules du parking dont la voie est libre.
    pub fn exitable(&self) -> Vec<usize> {
        self.vehicles.iter().filter(|v| v.state == VState::Lot).map(|v| v.id).filter(|&id| self.obstacle(id).is_none()).collect()
    }

    pub fn free_slot(&self) -> Option<usize> {
        (0..self.unlocked).find(|&s| self.slots[s].is_none())
    }

    /// Touche un véhicule.
    pub fn tap(&mut self, id: usize) -> TapResult {
        if id >= self.vehicles.len() || self.vehicles[id].state != VState::Lot {
            return TapResult::NotInLot;
        }
        if let Some((blocker, free)) = self.obstacle(id) {
            return TapResult::Blocked { id, blocker, free };
        }
        let Some(slot) = self.free_slot() else {
            return TapResult::NoFreeSlot { id };
        };
        self.park(id, slot)
    }

    /// Le véhicule `id`, encore au parking, quitte sa case et se gare sur `slot` (libre).
    fn park(&mut self, id: usize, slot: usize) -> TapResult {
        for c in self.vehicles[id].cells() {
            let i = self.idx(c);
            self.grid[i] = Cell::Empty;
        }
        self.park_counter += 1;
        let v = &mut self.vehicles[id];
        v.state = VState::Slot(slot);
        v.parked_seq = self.park_counter;
        self.slots[slot] = Some(id);
        let spawned = self.spawn_garages();
        TapResult::Exit { id, slot, spawned }
    }

    /// Bonus « Grue » (v0.6) : sort du parking un véhicule bloqué, par-dessus véhicules, garages et
    /// barrières, et le gare sur la première place libre. Une voiture encore dans son garage ne se prend
    /// pas. Un véhicule libre de sortir n'est pas pris non plus (`Exit` serait le même coup qu'un
    /// toucher) : `NotInLot` pour l'un comme pour l'autre.
    pub fn crane(&mut self, id: usize) -> TapResult {
        if !self.crane_targets().contains(&id) {
            return TapResult::NotInLot;
        }
        let Some(slot) = self.free_slot() else {
            return TapResult::NoFreeSlot { id };
        };
        self.park(id, slot)
    }

    /// Véhicules que la Grue peut prendre : ceux du parking qui ne peuvent pas sortir seuls.
    pub fn crane_targets(&self) -> Vec<usize> {
        self.vehicles.iter().filter(|v| v.state == VState::Lot).map(|v| v.id).filter(|&id| self.obstacle(id).is_some()).collect()
    }

    /// Couleur du passager de devant.
    pub fn head_color(&self) -> Option<Color> {
        self.queue_order.get(self.head).map(|&p| self.queue[p])
    }

    /// Passagers restants dans la file.
    pub fn queue_len(&self) -> usize {
        self.queue_order.len() - self.head
    }

    /// Passagers qui ne sont pas encore montés : la file et le banc.
    pub fn people_left(&self) -> usize {
        self.queue_len() + self.bench.is_some() as usize
    }

    /// Couleur de la personne assise sur le banc.
    pub fn bench_color(&self) -> Option<Color> {
        self.bench.map(|p| self.queue[p])
    }

    /// Véhicule garé que vise la personne assise : le plus ancien de sa couleur qui a un siège libre.
    pub fn bench_target(&self) -> Option<usize> {
        let c = self.bench_color()?;
        self.slots
            .iter()
            .flatten()
            .map(|&id| &self.vehicles[id])
            .filter(|v| v.color == c && v.remaining() >= 1)
            .min_by_key(|v| v.parked_seq)
            .map(|v| v.id)
    }

    /// La personne de tête peut-elle s'asseoir sur le banc ? Il faut un banc libre, une tête qui voyage
    /// seule, et qu'elle n'ait pas déjà un véhicule (elle monterait de toute façon).
    pub fn sit_status(&self) -> Result<(), SitRefusal> {
        if !self.has_bench {
            return Err(SitRefusal::NoBench);
        }
        let Some(&p) = self.queue_order.get(self.head) else { return Err(SitRefusal::Empty) };
        if self.bench.is_some() {
            return Err(SitRefusal::Taken);
        }
        if self.group_vehicle.is_some() || self.group_len[self.group_id[p] as usize] > 1 {
            return Err(SitRefusal::Group);
        }
        if self.boarding_target().is_some() {
            return Err(SitRefusal::Boarding);
        }
        Ok(())
    }

    pub fn can_sit(&self) -> bool {
        self.sit_status().is_ok()
    }

    /// Assoit la personne de tête sur le banc ; la file avance. Renvoie son index dans la file d'origine.
    pub fn sit(&mut self) -> Result<usize, SitRefusal> {
        self.sit_status()?;
        let p = self.queue_order[self.head];
        self.head += 1;
        self.bench = Some(p);
        Ok(p)
    }

    /// Couleurs restantes de la file, de l'avant vers l'arrière.
    pub fn queue_colors(&self) -> impl Iterator<Item = Color> + '_ {
        self.queue_order[self.head..].iter().map(move |&p| self.queue[p])
    }

    /// Passagers restants du groupe de tête (ceux qui ne sont pas encore montés). 0 si la file est vide.
    pub fn head_group_len(&self) -> usize {
        let Some(&p) = self.queue_order.get(self.head) else { return 0 };
        let g = self.group_id[p];
        self.queue_order[self.head..].iter().take_while(|&&q| self.group_id[q] == g).count()
    }

    /// Groupes restants de la file, dans l'ordre : (couleur, taille). Le groupe de tête compte ses
    /// seuls membres pas encore montés.
    pub fn queue_groups(&self) -> Vec<(Color, u8)> {
        let rest = &self.queue_order[self.head..];
        let mut out: Vec<(Color, u8)> = Vec::new();
        let mut last = None;
        for &p in rest {
            let g = self.group_id[p];
            if last == Some(g) {
                if let Some(e) = out.last_mut() {
                    e.1 += 1;
                }
            } else {
                out.push((self.queue[p], 1));
                last = Some(g);
            }
        }
        out
    }

    /// Le niveau a des groupes de plus d'une personne.
    pub fn is_grouped(&self) -> bool {
        self.grouped
    }

    /// Véhicule où monte le groupe en cours, si une partie de ses membres seulement est montée.
    pub fn group_vehicle(&self) -> Option<usize> {
        self.group_vehicle
    }

    /// Véhicule garé que vise le groupe de tête : le plus ancien de sa couleur qui a assez de sièges
    /// pour tout le groupe (ou celui où le groupe a commencé à monter). `None` : il attend. Sans
    /// groupes, c'est le plus ancien véhicule garé de sa couleur.
    pub fn boarding_target(&self) -> Option<usize> {
        if let Some(v) = self.group_vehicle {
            return Some(v);
        }
        let c = self.head_color()?;
        let need = self.head_group_len() as u32;
        self.slots
            .iter()
            .flatten()
            .map(|&id| &self.vehicles[id])
            .filter(|v| v.color == c && v.remaining() >= need)
            .min_by_key(|v| v.parked_seq)
            .map(|v| v.id)
    }

    /// Fait monter le passager de devant si son véhicule est prêt (`ready(id)` : le rendu dit si le
    /// véhicule est arrivé à sa place). Une personne à la fois : les autres membres de son groupe
    /// suivent dans le même véhicule aux appels suivants. Après un siège perdu, le groupe en cours
    /// finit de monter, puis plus personne ne monte.
    ///
    /// La personne assise sur le banc passe avant la tête de file, dès qu'elle a un véhicule (pas au
    /// milieu d'un groupe qui monte) ; tant que ce véhicule n'est pas prêt, la tête attend aussi.
    pub fn board_one(&mut self, ready: impl Fn(usize) -> bool) -> Option<Boarding> {
        if self.group_vehicle.is_none() && self.lost_seat().is_some() {
            return None;
        }
        self.board_next(ready)
    }

    /// Fait monter tout le monde possible sans s'arrêter sur un siège perdu (pour l'oracle des tests,
    /// qui ne doit rien savoir de cette règle).
    #[cfg(test)]
    pub(crate) fn board_all_unchecked(&mut self) {
        while self.board_next(|_| true).is_some() {}
    }

    /// `board_one` sans le test du siège perdu.
    fn board_next(&mut self, ready: impl Fn(usize) -> bool) -> Option<Boarding> {
        if self.group_vehicle.is_none() {
            if let (Some(person), Some(id)) = (self.bench, self.bench_target()) {
                if !ready(id) {
                    return None;
                }
                self.bench = None;
                return Some(self.seat_in(id, person, true));
            }
        }
        let id = self.boarding_target()?;
        if !ready(id) {
            return None;
        }
        let rest = self.head_group_len();
        let person = self.queue_order[self.head];
        self.head += 1;
        self.group_vehicle = if rest > 1 { Some(id) } else { None };
        Some(self.seat_in(id, person, false))
    }

    /// Le passager `person` monte dans le véhicule garé `id`.
    fn seat_in(&mut self, id: usize, person: usize, from_bench: bool) -> Boarding {
        let VState::Slot(slot) = self.vehicles[id].state else { unreachable!() };
        let v = &mut self.vehicles[id];
        v.filled += 1;
        let color = v.color;
        let departed = v.filled >= v.kind.capacity();
        if departed {
            v.state = VState::Gone;
            self.slots[slot] = None;
        }
        Boarding { vehicle: id, slot, color, person, departed, from_bench }
    }

    /// Fait monter tous les passagers possibles d'un coup (pour le solveur et les tests).
    pub fn board_all(&mut self) -> usize {
        let mut n = 0;
        while self.board_one(|_| true).is_some() {
            n += 1;
        }
        n
    }

    pub fn is_won(&self) -> bool {
        self.vehicles.iter().all(|v| v.state == VState::Gone)
    }

    /// Véhicule garé au « siège perdu », s'il y en a un (le plus ancien) : les sièges qui lui restent
    /// ne s'obtiennent en additionnant aucune des tailles de groupes restants de sa couleur, il ne
    /// partira jamais. Les membres du groupe en cours qui ne sont pas encore montés comptent comme
    /// montés dans leur véhicule. Toujours `None` sans groupes.
    pub fn lost_seat(&self) -> Option<usize> {
        self.lost_seats().map(|(v, _)| v)
    }

    /// Comme [`GameState::lost_seat`], avec le nombre de sièges qui ne se rempliront jamais : les sièges
    /// libres du véhicule, moins le plus grand remplissage exact que les groupes restants de sa couleur
    /// permettent encore (indice du siège perdu, v0.6).
    pub fn lost_seats(&self) -> Option<(usize, u32)> {
        if !self.grouped {
            return None;
        }
        let mut start = self.head;
        let mut reserved = (usize::MAX, 0u32);
        if let Some(v) = self.group_vehicle {
            let k = self.head_group_len();
            reserved = (v, k as u32);
            start += k;
        }
        // Sommes atteignables (bit r : r sièges) avec les groupes restants, par couleur.
        let mut reach = [1u16; 256];
        let rest = &self.queue_order[start..];
        let mut i = 0;
        while i < rest.len() {
            let g = self.group_id[rest[i]];
            let mut j = i;
            while j < rest.len() && self.group_id[rest[j]] == g {
                j += 1;
            }
            let c = self.queue[rest[i]] as usize;
            reach[c] |= (reach[c] << (j - i).min(15)) & 0x7FF;
            i = j;
        }
        // La personne assise sur le banc est un voyageur seul de plus.
        if let Some(c) = self.bench_color() {
            let c = c as usize;
            reach[c] |= (reach[c] << 1) & 0x7FF;
        }
        let mut parked: Vec<&Vehicle> = self.slots.iter().flatten().map(|&id| &self.vehicles[id]).collect();
        parked.sort_by_key(|v| v.parked_seq);
        parked.iter().find_map(|v| {
            let r = v.remaining() - if v.id == reserved.0 { reserved.1.min(v.remaining()) } else { 0 };
            let ok = reach[v.color as usize];
            if r == 0 || (r <= 10 && ok & (1 << r) != 0) {
                return None;
            }
            // Le plus grand remplissage exact encore possible (0 au moins).
            let best = (0..=r.min(10)).rev().find(|&s| ok & (1 << s) != 0).unwrap_or(0);
            Some((v.id, r - best))
        })
    }

    /// Le coup `play`, joué sur une copie après l'embarquement en attente, puis l'embarquement qu'il
    /// déclenche : fait-il perdre un siège ? Renvoie le véhicule qui ne partira jamais et le nombre de
    /// sièges perdus (indice payant, v0.6). `None` si le coup n'est pas possible (`play` renvoie faux), ou
    /// si un siège était déjà perdu avant lui.
    pub fn lost_after(&self, play: impl FnOnce(&mut GameState) -> bool) -> Option<(usize, u32)> {
        let mut s = self.clone();
        s.board_all();
        if s.lost_seat().is_some() || !play(&mut s) {
            return None;
        }
        s.board_all();
        s.lost_seats()
    }

    /// Cause de la défaite, si la partie est perdue : un siège perdu, ou personne ne peut monter et
    /// aucun coup n'est possible (aucune place libre, ou aucun véhicule libre de sortir, et personne à
    /// asseoir sur le banc).
    pub fn defeat(&self) -> Option<Defeat> {
        if self.is_won() {
            return None;
        }
        if let Some(v) = self.lost_seat() {
            return Some(Defeat::LostSeat(v));
        }
        if self.boarding_target().is_some() || self.bench_target().is_some() || self.can_sit() {
            return None;
        }
        if self.free_slot().is_none() {
            return Some(Defeat::SlotsFull);
        }
        if self.exitable().is_empty() {
            return Some(Defeat::NoMove);
        }
        None
    }

    /// Partie perdue (voir [`GameState::defeat`]).
    pub fn is_stuck(&self) -> bool {
        self.defeat().is_some()
    }

    /// Départs de sa couleur qui manquent encore à la barrière `i` (0 : levée).
    pub fn barrier_left(&self, i: usize) -> u32 {
        let b = &self.barriers[i];
        let gone = self.vehicles.iter().filter(|v| v.color == b.color && v.state == VState::Gone).count() as u32;
        b.k.saturating_sub(gone)
    }

    pub fn barrier_open(&self, i: usize) -> bool {
        self.barrier_left(i) == 0
    }

    /// État de chaque barrière, dans l'ordre de [`GameState::barriers`].
    pub fn barrier_states(&self) -> Vec<BarrierState> {
        (0..self.barriers.len())
            .map(|i| {
                let b = self.barriers[i];
                let left = self.barrier_left(i);
                BarrierState { x: b.x, y: b.y, color: b.color, k: b.k, left, open: left == 0 }
            })
            .collect()
    }

    /// Barrière fermée sur cette case, s'il y en a une.
    pub fn closed_barrier_at(&self, c: (i32, i32)) -> Option<usize> {
        (0..self.barriers.len()).find(|&i| (self.barriers[i].x, self.barriers[i].y) == c && !self.barrier_open(i))
    }

    /// Bonus : ouvre une place verrouillée. Renvoie la place ouverte.
    pub fn unlock_slot(&mut self) -> Option<usize> {
        if self.unlocked < self.slots.len() {
            self.unlocked += 1;
            Some(self.unlocked - 1)
        } else {
            None
        }
    }

    pub fn locked_slots(&self) -> usize {
        self.slots.len() - self.unlocked
    }

    /// Bonus « aimant » : fait passer devant, dans l'ordre d'arrivée des véhicules garés, les passagers
    /// qui peuvent les remplir. Le reste de la file garde son ordre. Renvoie le nombre de passagers
    /// déplacés.
    ///
    /// Avec des groupes, l'aimant déplace des groupes entiers : pour chaque véhicule garé, il prend
    /// les premiers groupes de sa couleur dont la taille tient dans les sièges restants, en sautant
    /// un groupe qui rendrait le remplissage exact impossible (s'il n'y en a pas, il prend ceux qui
    /// tiennent). Les membres du groupe en cours restent devant. La personne assise sur le banc garde
    /// son siège.
    pub fn magnet(&mut self) -> usize {
        if !self.grouped {
            return self.magnet_singles();
        }
        let mut parked: Vec<&Vehicle> = self.slots.iter().flatten().map(|&id| &self.vehicles[id]).collect();
        parked.sort_by_key(|v| v.parked_seq);
        let mut need: Vec<(Color, u32)> = parked.iter().map(|v| (v.color, v.remaining())).collect();
        self.reserve_bench_seat(&mut need);
        let mut start = self.head;
        let mut front: Vec<usize> = Vec::new();
        if let Some(gv) = self.group_vehicle {
            let k = self.head_group_len();
            front.extend_from_slice(&self.queue_order[start..start + k]);
            start += k;
            if let Some(i) = parked.iter().position(|v| v.id == gv) {
                need[i].1 = need[i].1.saturating_sub(k as u32);
            }
        }
        let committed = front.len();
        // Groupes restants : (couleur, taille, passagers).
        let rest = &self.queue_order[start..];
        let mut groups: Vec<(Color, u32, &[usize])> = Vec::new();
        let mut i = 0;
        while i < rest.len() {
            let g = self.group_id[rest[i]];
            let mut j = i;
            while j < rest.len() && self.group_id[rest[j]] == g {
                j += 1;
            }
            groups.push((self.queue[rest[i]], (j - i) as u32, &rest[i..j]));
            i = j;
        }
        let mut taken = vec![false; groups.len()];
        for &(c, n0) in &need {
            let mut n = n0;
            // Premier passage : remplissage exact ; second : ce qui tient.
            for exact in [true, false] {
                for gi in 0..groups.len() {
                    if n == 0 {
                        break;
                    }
                    let (gc, size, members) = groups[gi];
                    if taken[gi] || gc != c || size > n {
                        continue;
                    }
                    if exact && size < n {
                        let mut reach = 1u32;
                        for (gj, &(oc, os, _)) in groups.iter().enumerate().skip(gi + 1) {
                            if !taken[gj] && oc == c {
                                reach |= (reach << os.min(20)) & 0x7FF;
                            }
                        }
                        if reach & (1 << (n - size)) == 0 {
                            continue;
                        }
                    }
                    taken[gi] = true;
                    front.extend_from_slice(members);
                    n -= size;
                }
            }
        }
        let moved = front.len() - committed;
        let mut new_rest = front;
        for (gi, g) in groups.iter().enumerate() {
            if !taken[gi] {
                new_rest.extend_from_slice(g.2);
            }
        }
        self.queue_order.truncate(self.head);
        self.queue_order.extend(new_rest);
        moved
    }

    /// La personne assise sur le banc prendra un siège du plus ancien véhicule garé de sa couleur.
    fn reserve_bench_seat(&self, need: &mut [(Color, u32)]) {
        if let Some(c) = self.bench_color() {
            if let Some(n) = need.iter_mut().find(|(nc, n)| *nc == c && *n > 0) {
                n.1 -= 1;
            }
        }
    }

    /// L'aimant sans groupes (inchangé depuis la v0.2, sauf le siège de la personne assise).
    fn magnet_singles(&mut self) -> usize {
        let mut parked: Vec<&Vehicle> = self.slots.iter().flatten().map(|&id| &self.vehicles[id]).collect();
        parked.sort_by_key(|v| v.parked_seq);
        let mut need: Vec<(Color, u32)> = parked.iter().map(|v| (v.color, v.remaining())).collect();
        self.reserve_bench_seat(&mut need);
        let rest: Vec<usize> = self.queue_order[self.head..].to_vec();
        let mut taken = vec![false; rest.len()];
        let mut front = Vec::new();
        for (c, n) in need.iter_mut() {
            for (i, &p) in rest.iter().enumerate() {
                if *n == 0 {
                    break;
                }
                if !taken[i] && self.queue[p] == *c {
                    taken[i] = true;
                    front.push(p);
                    *n -= 1;
                }
            }
        }
        let moved = front.len();
        let mut new_rest = front;
        new_rest.extend(rest.iter().enumerate().filter(|(i, _)| !taken[*i]).map(|(_, &p)| p));
        self.queue_order.truncate(self.head);
        self.queue_order.extend(new_rest);
        moved
    }

    /// Véhicules du parking sur la voie de sortie de `id` (jusqu'au bord), et si un garage ou une barrière
    /// fermée la coupe.
    fn lane_blockers(&self, id: usize) -> (Vec<usize>, bool) {
        let v = &self.vehicles[id];
        let (dx, dy) = v.dir.delta();
        let (mut x, mut y) = (v.x + dx, v.y + dy);
        let mut out = Vec::new();
        let mut cut = false;
        while self.in_bounds((x, y)) {
            match self.grid[self.idx((x, y))] {
                Cell::Empty => cut |= self.closed_barrier_at((x, y)).is_some(),
                Cell::Vehicle(o) => {
                    if o != id && !out.contains(&o) {
                        out.push(o);
                    }
                }
                Cell::Garage(_) => cut = true,
            }
            x += dx;
            y += dy;
        }
        (out, cut)
    }

    /// Ce qu'il en coûte de sortir le véhicule `id` du parking : le nombre de véhicules à sortir avant lui
    /// (bloqueurs directs et indirects), plus 1000 si un garage ou une barrière fermée coupe l'une de ces
    /// voies.
    fn access_cost(&self, id: usize) -> u32 {
        let mut seen = vec![id];
        let mut stack = vec![id];
        let mut cut = false;
        while let Some(x) = stack.pop() {
            let (blockers, c) = self.lane_blockers(x);
            cut |= c;
            for b in blockers {
                if !seen.contains(&b) {
                    seen.push(b);
                    stack.push(b);
                }
            }
        }
        (seen.len() - 1) as u32 + if cut { 1000 } else { 0 }
    }

    /// Véhicules du parking, du plus facile à sortir au plus enfoui (voir [`GameState::shuffle_plan`]), avec
    /// ce qu'il en coûte de les sortir.
    fn access_costs(&self) -> Vec<(u32, usize)> {
        let mut cost: Vec<(u32, usize)> = self.vehicles.iter().filter(|v| v.state == VState::Lot).map(|v| (self.access_cost(v.id), v.id)).collect();
        cost.sort();
        cost
    }

    /// Véhicules du parking, du plus facile à sortir au plus enfoui (voir [`GameState::shuffle_plan`]).
    pub fn access_order(&self) -> Vec<usize> {
        self.access_costs().into_iter().map(|(_, id)| id).collect()
    }

    /// Bonus « Mélanger » (v0.6), la permutation choisie : les couleurs attendues le plus tôt vont aux
    /// véhicules du parking les plus faciles à sortir, entre véhicules de même taille. Seuls les véhicules
    /// du parking changent ; chaque taille garde ses couleurs, donc le nombre de véhicules et de sièges de
    /// chaque couleur ne change pas. Déterministe (`docs/idees/aides_v06.md`, §2) :
    /// - on fait monter à blanc la personne du banc, puis la file groupe par groupe ; les sièges des
    ///   véhicules garés servent d'abord (le plus ancien qui a la place) ;
    /// - une personne ou un groupe sans siège de sa couleur demande un véhicule : le plus accessible des
    ///   véhicules du parking pas encore attribués, assez grand, dont la taille a encore cette couleur (à
    ///   accès égal, celui qui l'a déjà : on ne change que le nécessaire). S'il ne l'a pas, il l'échange avec
    ///   le moins accessible des véhicules de même taille et de cette couleur.
    ///
    /// On s'arrête après `max_requests` demandes. Renvoie les nouvelles couleurs des véhicules qui
    /// changent (vide : rien ne changerait).
    pub fn shuffle_plan(&self, max_requests: usize) -> Vec<(usize, Color)> {
        let mut st = self.clone();
        st.board_all();
        let costs = st.access_costs();
        let order: Vec<usize> = costs.iter().map(|&(_, id)| id).collect();
        let n = st.vehicles.len();
        let mut color: Vec<Color> = st.vehicles.iter().map(|v| v.color).collect();
        let mut fixed = vec![false; n];
        let mut parked: Vec<&Vehicle> = st.slots.iter().flatten().map(|&id| &st.vehicles[id]).collect();
        parked.sort_by_key(|v| v.parked_seq);
        let mut seats: Vec<(Color, u32)> = parked.iter().map(|v| (v.color, v.remaining())).collect();
        let mut people: Vec<(Color, u32)> = st.bench_color().map(|c| (c, 1)).into_iter().collect();
        people.extend(st.queue_groups().into_iter().map(|(c, g)| (c, g as u32)));
        let kind = |id: usize| st.vehicles[id].kind;
        let mut requests = 0;
        for (c, g) in people {
            if requests >= max_requests {
                break;
            }
            if let Some(s) = seats.iter_mut().find(|(sc, left)| *sc == c && *left >= g) {
                s.1 -= g;
                continue;
            }
            let has_color = |k: Kind, color: &[Color], fixed: &[bool]| order.iter().any(|&o| !fixed[o] && kind(o) == k && color[o] == c);
            let Some(a) = costs
                .iter()
                .filter(|&&(_, id)| !fixed[id] && kind(id).capacity() >= g && has_color(kind(id), &color, &fixed))
                .min_by_key(|&&(cost, id)| (cost, color[id] != c, id))
                .map(|&(_, id)| id)
            else {
                continue;
            };
            if color[a] != c {
                if let Some(b) = order.iter().rev().copied().find(|&o| o != a && !fixed[o] && kind(o) == kind(a) && color[o] == c) {
                    color.swap(a, b);
                }
            }
            fixed[a] = true;
            requests += 1;
            seats.push((c, kind(a).capacity() - g));
        }
        (0..n).filter(|&id| color[id] != self.vehicles[id].color).map(|id| (id, color[id])).collect()
    }

    /// Applique de nouvelles couleurs (un mélange).
    pub fn set_colors(&mut self, plan: &[(usize, Color)]) {
        for &(id, c) in plan {
            self.vehicles[id].color = c;
        }
    }

    /// Nombre de véhicules encore dans le parking ou dans un garage.
    pub fn vehicles_left(&self) -> usize {
        self.vehicles.iter().filter(|v| matches!(v.state, VState::Lot | VState::InGarage)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: i32, y: i32, dir: Dir, kind: Kind, color: u8) -> VehicleDef {
        VehicleDef { x, y, dir: dir.to_u8(), kind: kind.to_u8(), color }
    }

    fn simple() -> LevelDef {
        // 3x3 : une voiture rouge (0) en (1,1) vers le haut, bloquée par une bleue (1) en (1,0) vers la gauche.
        LevelDef {
            w: 3,
            h: 3,
            vehicles: vec![v(1, 1, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Left, Kind::Car, 1)],
            garages: vec![],
            slots: 2,
            locked: 1,
            queue: vec![1, 1, 1, 1, 0, 0, 0, 0],
            tier: 0,
            par: 0,
            ..Default::default()
        }
    }

    #[test]
    fn validate_ok_and_mismatch() {
        let l = simple();
        assert_eq!(l.validate(), Ok(()));
        let mut bad = l.clone();
        bad.queue.pop();
        assert!(matches!(bad.validate(), Err(LevelError::ColorCountMismatch { .. })));
        let mut overlap = l.clone();
        overlap.vehicles.push(v(1, 1, Dir::Down, Kind::Car, 0));
        assert!(matches!(overlap.validate(), Err(LevelError::Overlap(_))));
    }

    #[test]
    fn blocked_then_exit_and_board() {
        let l = simple();
        let mut s = GameState::new(&l);
        assert_eq!(s.tap(0), TapResult::Blocked { id: 0, blocker: Blocker::Vehicle(1), free: 0 });
        assert!(matches!(s.tap(1), TapResult::Exit { id: 1, slot: 0, .. }));
        assert_eq!(s.board_all(), 4);
        assert_eq!(s.vehicles[1].state, VState::Gone);
        assert!(matches!(s.tap(0), TapResult::Exit { id: 0, slot: 0, .. }));
        s.board_all();
        assert!(s.is_won());
    }

    #[test]
    fn long_vehicle_cells_and_exit() {
        let l = LevelDef {
            w: 4,
            h: 4,
            vehicles: vec![v(3, 1, Dir::Right, Kind::Bus, 0)],
            garages: vec![],
            slots: 1,
            locked: 0,
            queue: vec![0; 10],
            tier: 0,
            par: 0,
            ..Default::default()
        };
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        assert_eq!(s.vehicles[0].cells(), vec![(3, 1), (2, 1), (1, 1)]);
        assert!(s.can_exit(0));
        s.tap(0);
        assert!(s.grid.iter().all(|c| *c == Cell::Empty));
    }

    #[test]
    fn garage_spawns_one_after_another() {
        let l = LevelDef {
            w: 3,
            h: 3,
            vehicles: vec![],
            garages: vec![GarageDef { x: 1, y: 2, dir: Dir::Up.to_u8(), cars: vec![0, 1] }],
            slots: 2,
            locked: 0,
            queue: vec![0, 0, 0, 0, 1, 1, 1, 1],
            tier: 0,
            par: 0,
            ..Default::default()
        };
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        assert_eq!(s.vehicles[0].state, VState::Lot);
        assert_eq!(s.vehicles[1].state, VState::InGarage);
        assert_eq!(s.cell((1, 1)), Cell::Vehicle(0));
        match s.tap(0) {
            TapResult::Exit { spawned, .. } => assert_eq!(spawned, vec![1]),
            r => panic!("{r:?}"),
        }
        assert_eq!(s.cell((1, 1)), Cell::Vehicle(1));
        assert_eq!(s.garages[0].remaining(), 0);
    }

    #[test]
    fn stuck_when_slots_full_and_no_match() {
        let l = LevelDef {
            w: 3,
            h: 1,
            vehicles: vec![v(0, 0, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Up, Kind::Car, 1), v(2, 0, Dir::Up, Kind::Car, 2)],
            garages: vec![],
            slots: 2,
            locked: 1,
            queue: [vec![2; 4], vec![0; 4], vec![1; 4]].concat(),
            tier: 0,
            par: 0,
            ..Default::default()
        };
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        s.tap(0);
        s.tap(1);
        s.board_all();
        assert!(s.is_stuck());
        assert_eq!(s.unlock_slot(), Some(2));
        assert!(!s.is_stuck());
        s.tap(2);
        s.board_all();
        assert!(s.is_won());
    }

    #[test]
    fn magnet_pulls_matching_people_forward() {
        let l = LevelDef {
            w: 2,
            h: 1,
            vehicles: vec![v(0, 0, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Up, Kind::Car, 1)],
            garages: vec![],
            slots: 2,
            locked: 0,
            queue: vec![1, 0, 1, 0, 1, 0, 1, 0],
            tier: 0,
            par: 0,
            ..Default::default()
        };
        let mut s = GameState::new(&l);
        s.tap(0);
        assert_eq!(s.board_all(), 0);
        assert_eq!(s.magnet(), 4);
        assert_eq!(s.queue_colors().take(4).collect::<Vec<_>>(), vec![0, 0, 0, 0]);
        assert_eq!(s.board_all(), 4);
    }

    #[test]
    fn json_roundtrip() {
        let l = simple();
        let j = l.to_json();
        assert_eq!(LevelDef::from_json(&j).unwrap(), l);
        let mut g = groups_level();
        g.barriers.push(BarrierDef { x: 0, y: 0, color: 1, k: 1 });
        assert_eq!(LevelDef::from_json(&g.to_json()).unwrap(), g);
    }

    /// Un niveau d'avant les mécaniques (sans `groups` ni `barriers`) se lit toujours.
    #[test]
    fn old_json_still_reads() {
        let j = r#"{"w":3,"h":3,"vehicles":[{"x":1,"y":1,"dir":0,"kind":0,"color":0}],"garages":[],"slots":2,"locked":1,"queue":[0,0,0,0],"tier":0,"par":1}"#;
        let l = LevelDef::from_json(j).unwrap();
        assert!(l.groups.is_empty() && l.barriers.is_empty());
        assert_eq!(l.group_sizes(), vec![1; 4]);
        assert_eq!(l.validate(), Ok(()));
    }

    /// Une voiture et une camionnette vertes (3), libres ; la file : 3, 3, puis 2, 2.
    fn groups_level() -> LevelDef {
        LevelDef {
            w: 4,
            h: 5,
            vehicles: vec![v(1, 1, Dir::Up, Kind::Van, 3), v(2, 3, Dir::Down, Kind::Car, 3), v(3, 1, Dir::Right, Kind::Car, 1)],
            slots: 5,
            locked: 2,
            queue: [vec![3; 10], vec![1; 4]].concat(),
            groups: vec![3, 3, 2, 2, 1, 1, 1, 1],
            ..Default::default()
        }
    }

    #[test]
    fn validate_groups_and_barriers() {
        let l = groups_level();
        assert_eq!(l.validate(), Ok(()));
        assert!(l.has_groups());
        let bad = |f: &dyn Fn(&mut LevelDef)| {
            let mut b = l.clone();
            f(&mut b);
            b.validate()
        };
        assert!(matches!(bad(&|b| b.groups.push(1)), Err(LevelError::GroupSum { .. })));
        assert!(matches!(bad(&|b| b.groups = vec![3, 3, 4, 1, 1, 1, 1]), Err(LevelError::GroupSize(2))));
        assert!(matches!(bad(&|b| b.groups = vec![3, 3, 2, 3, 1, 1, 1]), Err(LevelError::GroupColors(3))));
        let bar = |x, y, color, k| BarrierDef { x, y, color, k };
        assert_eq!(bad(&|b| b.barriers = vec![bar(0, 0, 3, 2)]), Ok(()));
        assert!(matches!(bad(&|b| b.barriers = vec![bar(1, 1, 3, 1)]), Err(LevelError::BarrierCell(0))));
        assert!(matches!(bad(&|b| b.barriers = vec![bar(9, 0, 3, 1)]), Err(LevelError::BarrierCell(0))));
        assert!(matches!(bad(&|b| b.barriers = vec![bar(0, 0, 3, 1), bar(0, 0, 1, 1)]), Err(LevelError::BarrierCell(1))));
        assert!(matches!(bad(&|b| b.barriers = vec![bar(0, 0, 3, 3)]), Err(LevelError::BarrierK(0))));
        assert!(matches!(bad(&|b| b.barriers = vec![bar(0, 0, 1, 0)]), Err(LevelError::BarrierK(0))));
        assert!(matches!(bad(&|b| b.barriers = vec![bar(0, 0, 1, 1), bar(0, 1, 1, 1), bar(0, 2, 1, 1)]), Err(LevelError::TooManyBarriers)));
        // Pas sur la case de sortie d'un garage, même vide.
        let mut gar = l.clone();
        gar.garages.push(GarageDef { x: 0, y: 4, dir: Dir::Up.to_u8(), cars: vec![] });
        gar.barriers.push(bar(0, 3, 1, 1));
        assert!(matches!(gar.validate(), Err(LevelError::BarrierCell(0))));
    }

    /// Camionnette d'abord : les deux 3 la remplissent, puis les deux 2 la voiture. Voiture d'abord :
    /// le premier 3 lui laisse 1 siège que personne ne remplira.
    #[test]
    fn groups_board_together_and_lost_seat() {
        let l = groups_level();
        let mut s = GameState::new(&l);
        assert!(s.is_grouped());
        assert_eq!(s.queue_groups(), vec![(3, 3), (3, 3), (3, 2), (3, 2), (1, 1), (1, 1), (1, 1), (1, 1)]);
        assert_eq!(s.head_group_len(), 3);
        assert!(matches!(s.tap(0), TapResult::Exit { .. }));
        // Une personne à la fois, dans le même véhicule.
        let b = s.board_one(|_| true).unwrap();
        assert_eq!((b.vehicle, b.person), (0, 0));
        assert_eq!(s.group_vehicle(), Some(0));
        assert_eq!(s.head_group_len(), 2);
        assert_eq!(s.queue_groups()[0], (3, 2));
        assert_eq!(s.board_all(), 5);
        assert_eq!(s.vehicles[0].state, VState::Gone);
        // Les 2 attendent : pas de véhicule vert garé.
        assert_eq!(s.boarding_target(), None);
        assert_eq!(s.defeat(), None);
        s.tap(1);
        assert_eq!(s.board_all(), 4);
        s.tap(2);
        s.board_all();
        assert!(s.is_won());

        let mut s = GameState::new(&l);
        s.tap(1); // la voiture d'abord
        assert_eq!(s.boarding_target(), Some(1));
        assert_eq!(s.lost_seat(), None);
        s.board_one(|_| true);
        // Dès que le premier membre monte, ses deux compagnons sont réservés : il restera 1 siège.
        assert_eq!(s.lost_seat(), Some(1));
        assert_eq!(s.defeat(), Some(Defeat::LostSeat(1)));
        // Le groupe finit de monter, puis plus personne.
        assert_eq!(s.board_all(), 2);
        assert_eq!(s.vehicles[1].filled, 3);
        s.tap(0);
        assert_eq!(s.board_all(), 0);
        assert!(s.is_stuck());
    }

    /// Le groupe de tête saute un véhicule plus ancien qui n'a pas assez de sièges.
    #[test]
    fn head_group_skips_a_vehicle_without_room() {
        let l = LevelDef {
            w: 3,
            h: 2,
            vehicles: vec![v(0, 0, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Up, Kind::Van, 0), v(2, 0, Dir::Up, Kind::Car, 1)],
            slots: 3,
            locked: 0,
            queue: [vec![0; 2], vec![0; 3], vec![1; 4], vec![0; 2], vec![0; 3]].concat(),
            groups: vec![2, 3, 1, 1, 1, 1, 2, 3],
            ..Default::default()
        };
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        s.tap(0);
        assert_eq!(s.board_all(), 2); // le 2 dans la voiture ; le 3 attend (2 sièges seulement)
        assert_eq!(s.boarding_target(), None);
        assert_eq!(s.lost_seat(), None); // 2 = le dernier 2
        s.tap(1);
        assert_eq!(s.boarding_target(), Some(1)); // la camionnette, plus récente
        assert_eq!(s.board_all(), 3);
        s.tap(2);
        s.board_all();
        assert_eq!(s.vehicles[0].filled, 4);
        assert_eq!(s.vehicles[1].filled, 6);
        assert!(s.is_won());
    }

    /// Une barrière rouge, k = 1, coupe la voie de la voiture bleue : elle cogne, puis le départ d'un
    /// rouge lève la barrière.
    #[test]
    fn barrier_blocks_until_its_color_departs() {
        let l = LevelDef {
            w: 4,
            h: 5,
            vehicles: vec![v(1, 2, Dir::Up, Kind::Car, 1), v(3, 3, Dir::Right, Kind::Car, 0)],
            slots: 5,
            locked: 2,
            queue: [vec![0; 4], vec![1; 4]].concat(),
            barriers: vec![BarrierDef { x: 1, y: 0, color: 0, k: 1 }],
            ..Default::default()
        };
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        assert_eq!(s.barrier_states(), vec![BarrierState { x: 1, y: 0, color: 0, k: 1, left: 1, open: false }]);
        assert_eq!(s.tap(0), TapResult::Blocked { id: 0, blocker: Blocker::Barrier(0), free: 1 });
        assert_eq!(s.exitable(), vec![1]);
        assert!(matches!(s.tap(1), TapResult::Exit { .. }));
        assert!(!s.barrier_open(0));
        s.board_all();
        assert!(s.barrier_open(0));
        assert_eq!(s.closed_barrier_at((1, 0)), None);
        assert!(s.can_exit(0));
        s.tap(0);
        s.board_all();
        assert!(s.is_won());
    }

    /// Des places libres, une seule voie, barrée par une barrière qui ne se lèvera jamais : la partie
    /// est perdue sans que les places soient pleines.
    #[test]
    fn no_move_is_a_defeat() {
        let l = LevelDef {
            w: 2,
            h: 3,
            vehicles: vec![v(0, 2, Dir::Up, Kind::Car, 1), v(1, 2, Dir::Up, Kind::Car, 0)],
            slots: 3,
            locked: 0,
            queue: [vec![1; 4], vec![0; 4]].concat(),
            barriers: vec![BarrierDef { x: 0, y: 0, color: 0, k: 1 }],
            ..Default::default()
        };
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        assert_eq!(s.defeat(), None);
        s.tap(1); // le rouge se gare mais les bleus sont devant : personne ne monte
        s.board_all();
        assert_eq!(s.exitable(), Vec::<usize>::new());
        assert!(s.free_slot().is_some());
        assert_eq!(s.defeat(), Some(Defeat::NoMove));
        assert!(s.is_stuck());
    }

    /// Trois voitures libres (rouge, bleue, verte), 2 places ; la file : R, B, V, 3 B, 3 V, 3 R. Il
    /// faudrait trois places sans banc ; avec le banc, deux suffisent.
    fn bench_level() -> LevelDef {
        LevelDef {
            w: 4,
            h: 5,
            vehicles: vec![v(0, 1, Dir::Left, Kind::Car, 0), v(3, 3, Dir::Right, Kind::Car, 1), v(2, 4, Dir::Down, Kind::Car, 3)],
            slots: 2,
            locked: 0,
            queue: [vec![0, 1, 3], vec![1; 3], vec![3; 3], vec![0; 3]].concat(),
            bench: true,
            ..Default::default()
        }
    }

    #[test]
    fn bench_holds_the_head_and_boards_first() {
        let l = bench_level();
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        assert_eq!(s.sit_status(), Ok(()));
        s.tap(0);
        assert_eq!(s.sit_status(), Err(SitRefusal::Boarding));
        s.board_all();
        s.tap(1);
        s.board_all();
        // Places pleines, le vert n'a pas de véhicule : sans banc, c'est perdu ; avec, on peut l'asseoir.
        assert_eq!(s.head_color(), Some(3));
        assert_eq!(s.free_slot(), None);
        assert_eq!(s.defeat(), None);
        let mut no_bench = GameState::new(&LevelDef { bench: false, ..l.clone() });
        no_bench.tap(0);
        no_bench.board_all();
        no_bench.tap(1);
        no_bench.board_all();
        assert_eq!(no_bench.defeat(), Some(Defeat::SlotsFull));
        assert_eq!(no_bench.sit(), Err(SitRefusal::NoBench));
        // On assoit le vert : la file avance, les bleus montent, la bleue part.
        assert_eq!(s.sit(), Ok(2));
        assert_eq!((s.bench_color(), s.people_left(), s.queue_len()), (Some(3), 10, 9));
        assert_eq!(s.sit_status(), Err(SitRefusal::Taken));
        assert_eq!(s.board_all(), 3);
        assert_eq!(s.vehicles[1].state, VState::Gone);
        // La verte se gare : le vert du banc monte le premier, puis les trois verts de la file.
        s.tap(2);
        let b = s.board_one(|_| true).unwrap();
        assert!(b.from_bench && b.person == 2 && b.vehicle == 2);
        assert_eq!(s.bench, None);
        assert_eq!(s.board_all(), 3 + 3);
        assert!(s.is_won());
    }

    /// La personne assise attend que son véhicule soit prêt, et la tête attend avec elle.
    #[test]
    fn bench_priority_is_strict() {
        let l = LevelDef {
            w: 3,
            h: 1,
            vehicles: vec![v(0, 0, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Up, Kind::Car, 1)],
            slots: 3,
            locked: 0,
            queue: [vec![0], vec![1; 4], vec![0; 3]].concat(),
            bench: true,
            ..Default::default()
        };
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        s.sit().unwrap();
        s.tap(1);
        s.tap(0);
        // La rouge n'est pas prête : personne ne monte, même les bleus dont la voiture est prête.
        assert_eq!(s.board_one(|id| id != 0), None);
        let b = s.board_one(|_| true).unwrap();
        assert!(b.from_bench && b.vehicle == 0);
        assert_eq!(s.vehicles[0].filled, 1);
        assert_eq!(s.board_all(), 4 + 3);
        assert!(s.is_won());
    }

    /// Un groupe ne s'assoit pas ; la personne assise compte pour le siège perdu, attend la fin d'un
    /// groupe qui monte, et l'aimant lui garde son siège.
    #[test]
    fn bench_with_groups_and_magnet() {
        // Une camionnette verte (6) et une voiture rouge (4) ; la file : 3 verts, 1 rouge, 3 verts, 3 rouges.
        let l = LevelDef {
            w: 2,
            h: 2,
            vehicles: vec![v(0, 0, Dir::Up, Kind::Van, 3), v(1, 0, Dir::Up, Kind::Car, 0)],
            slots: 2,
            locked: 0,
            queue: [vec![3; 3], vec![0], vec![3; 3], vec![0; 3]].concat(),
            groups: vec![3, 1, 3, 1, 1, 1],
            bench: true,
            ..Default::default()
        };
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        assert_eq!(s.sit(), Err(SitRefusal::Group));
        s.tap(0);
        s.board_one(|_| true);
        // Un groupe monte : personne ne s'assoit.
        assert_eq!(s.sit_status(), Err(SitRefusal::Group));
        s.board_all();
        assert_eq!(s.head_color(), Some(0));
        s.sit().unwrap();
        assert_eq!(s.lost_seat(), None);
        s.board_all();
        assert_eq!(s.vehicles[0].state, VState::Gone);
        // La rouge garée : il lui reste 4 sièges, pour les 3 rouges de la file et celui du banc.
        s.tap(1);
        assert_eq!(s.lost_seat(), None);
        s.board_all();
        assert!(s.is_won());

        // L'aimant : la personne assise prendra un siège de la rouge, il n'en amène que 3.
        let l2 = LevelDef { queue: [vec![0], vec![1; 4], vec![0; 3]].concat(), groups: vec![], vehicles: vec![v(0, 0, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Up, Kind::Car, 1)], ..l };
        l2.validate().unwrap();
        let mut s = GameState::new(&l2);
        s.sit().unwrap();
        s.tap(0);
        let mut m = s.clone();
        // (embarquement retenu : le véhicule roule encore)
        assert_eq!(m.magnet(), 3);
        assert_eq!(m.queue_colors().take(3).collect::<Vec<_>>(), vec![0, 0, 0]);
        m.board_all();
        assert_eq!(m.vehicles[0].state, VState::Gone);
        assert_eq!(m.bench, None);
    }

    #[test]
    fn bench_json() {
        let l = bench_level();
        assert_eq!(LevelDef::from_json(&l.to_json()).unwrap(), l);
        assert!(l.to_json().ends_with(r#","bench":true}"#));
        assert!(!simple().bench);
    }

    /// L'aimant déplace des groupes entiers, sans en couper, et garde devant un groupe en train de
    /// monter.
    #[test]
    fn magnet_moves_whole_groups() {
        let l = LevelDef {
            w: 3,
            h: 2,
            vehicles: vec![v(0, 0, Dir::Up, Kind::Van, 0), v(1, 0, Dir::Up, Kind::Van, 0), v(2, 0, Dir::Up, Kind::Car, 1)],
            slots: 3,
            locked: 0,
            queue: [vec![1; 4], vec![0; 3], vec![0; 2], vec![0; 2], vec![0; 2], vec![0; 3]].concat(),
            groups: vec![1, 1, 1, 1, 3, 2, 2, 2, 3],
            ..Default::default()
        };
        l.validate().unwrap();
        // Une camionnette (6) garée : 3 puis 2 lui laisseraient 1 siège ; l'aimant prend 3 + 3.
        let mut s = GameState::new(&l);
        s.tap(0);
        assert_eq!(s.board_all(), 0);
        assert_eq!(s.magnet(), 6);
        assert_eq!(s.queue_groups(), vec![(0, 3), (0, 3), (1, 1), (1, 1), (1, 1), (1, 1), (0, 2), (0, 2), (0, 2)]);
        assert_eq!(s.board_all(), 6);
        assert_eq!(s.vehicles[0].state, VState::Gone);
        // Groupe en cours de montée : ses membres restent devant, leurs sièges sont réservés.
        let l2 = LevelDef {
            queue: [vec![0; 2], vec![1; 4], vec![0; 2], vec![0; 2], vec![0; 3], vec![0; 3]].concat(),
            groups: vec![2, 1, 1, 1, 1, 2, 2, 3, 3],
            ..l.clone()
        };
        l2.validate().unwrap();
        let mut s = GameState::new(&l2);
        s.tap(0);
        s.board_one(|_| true);
        assert_eq!(s.group_vehicle(), Some(0));
        assert_eq!(s.magnet(), 4);
        assert_eq!(s.queue_groups(), vec![(0, 1), (0, 2), (0, 2), (1, 1), (1, 1), (1, 1), (1, 1), (0, 3), (0, 3)]);
        assert_eq!(s.board_all(), 5);
        assert_eq!(s.vehicles[0].state, VState::Gone);
    }

    /// La Grue prend un véhicule bloqué (par un véhicule, une barrière ou un garage) et le gare ; pas un
    /// véhicule libre, ni une voiture encore dans son garage.
    #[test]
    fn crane_lifts_blocked_vehicles() {
        let mut s = GameState::new(&simple());
        assert_eq!(s.crane_targets(), vec![0]);
        assert_eq!(s.crane(1), TapResult::NotInLot);
        assert_eq!(s.crane(0), TapResult::Exit { id: 0, slot: 0, spawned: vec![] });
        assert_eq!(s.cell((1, 1)), Cell::Empty);
        assert!(s.crane_targets().is_empty());
        // Une voiture sortie d'un garage, bloquée : la grue la prend, la suivante sort.
        let l = LevelDef {
            w: 3,
            h: 3,
            vehicles: vec![v(1, 0, Dir::Right, Kind::Car, 1)],
            garages: vec![GarageDef { x: 1, y: 2, dir: Dir::Up.to_u8(), cars: vec![0, 0] }],
            slots: 1,
            locked: 0,
            queue: [vec![0; 8], vec![1; 4]].concat(),
            ..Default::default()
        };
        l.validate().unwrap();
        let mut s = GameState::new(&l);
        assert_eq!((s.crane_targets(), s.vehicles[2].state), (vec![1], VState::InGarage));
        assert_eq!(s.crane(2), TapResult::NotInLot);
        assert_eq!(s.crane(1), TapResult::Exit { id: 1, slot: 0, spawned: vec![2] });
        // Plus de place libre : la grue attend.
        assert_eq!(s.crane(2), TapResult::NoFreeSlot { id: 2 });
        s.board_all();
        assert_eq!(s.crane(2), TapResult::Exit { id: 2, slot: 0, spawned: vec![] });
        // Par-dessus une barrière fermée.
        let l = LevelDef {
            w: 4,
            h: 5,
            vehicles: vec![v(1, 2, Dir::Up, Kind::Car, 1), v(3, 3, Dir::Right, Kind::Car, 0)],
            slots: 5,
            locked: 2,
            queue: [vec![0; 4], vec![1; 4]].concat(),
            barriers: vec![BarrierDef { x: 1, y: 0, color: 0, k: 1 }],
            ..Default::default()
        };
        let mut s = GameState::new(&l);
        assert_eq!(s.crane_targets(), vec![0]);
        assert!(matches!(s.crane(0), TapResult::Exit { id: 0, .. }));
    }

    /// Le compte des sièges perdus, et l'indice qui joue un coup sur une copie.
    #[test]
    fn lost_seats_and_lost_after() {
        // Verts : camionnette (6) et voiture (4) ; groupes 3, 3, 2, 2. La voiture d'abord : 3 monte, il lui
        // reste 1 siège, et il ne reste que 3, 2, 2.
        let l = groups_level();
        let s = GameState::new(&l);
        let tap = |id: usize| move |s: &mut GameState| matches!(s.tap(id), TapResult::Exit { .. });
        assert_eq!(s.lost_after(tap(1)), Some((1, 1)));
        assert_eq!(s.lost_after(tap(0)), None);
        // Impossible : rien à dire. Le coup n'a pas été joué sur la partie elle-même.
        assert_eq!(s.lost_after(|_| false), None);
        assert_eq!(s.vehicles[1].state, VState::Lot);
        let mut t = s.clone();
        t.tap(1);
        t.board_all();
        assert_eq!((t.lost_seats(), t.lost_seat()), (Some((1, 1)), Some(1)));
        // Une fois le siège perdu, l'indice ne dit plus rien (la partie est déjà perdue).
        assert_eq!(t.lost_after(tap(0)), None);
        // Sans groupes, jamais.
        assert_eq!(GameState::new(&simple()).lost_after(|s| s.crane(0) != TapResult::NotInLot), None);
    }

    /// Le cas du 30/11/2026, en Infini 1 Expert (`docs/v1.0.md`, §2.5). La camionnette rouge garée quand
    /// un groupe rouge de 3 est en tête prend 3 + 2 et garde un siège que plus personne ne remplit ; le
    /// bus rouge garé à sa place prend 3 + 2 + 2 + 3 et part plein. L'indice (`lost_after`, appelé tel
    /// quel par le jeu) prévient pour la camionnette, pas pour le bus. Dans les deux ordres des
    /// camionnettes.
    #[test]
    fn hint_warns_on_the_infini1_expert_van() {
        use crate::gen::{endless_params, endless_seed, generate};
        use crate::skill::Skill;
        use crate::solver::{solve_state, Solve};
        let l = generate(&endless_params(1, Skill::Expert), endless_seed(1, Skill::Expert));
        const RED: u8 = 0;
        // Les véhicules rouges : la camionnette v2, le bus v6, la camionnette v13, la voiture v18.
        let reds: Vec<(usize, u8)> = l.vehicles.iter().enumerate().filter(|(_, x)| x.color == RED).map(|(i, x)| (i, x.kind)).collect();
        assert_eq!(reds, vec![(2, 1), (6, 2), (13, 1), (18, 0)]);
        let mut i = 0;
        let mut sizes = Vec::new();
        for &g in &l.groups {
            if l.queue[i] == RED {
                sizes.push(g);
            }
            i += g as usize;
        }
        assert_eq!(sizes, vec![2, 2, 2, 2, 2, 3, 2, 2, 3, 3, 3]);
        let tap = |id: usize| move |s: &mut GameState| matches!(s.tap(id), TapResult::Exit { .. });
        for (first, other) in [(2, 13), (13, 2)] {
            // Une partie (tirée d'une solution du solveur) où la voiture et la camionnette `first` partent
            // pleines : 2 + 2, puis 2 + 2 + 2.
            let mut s = GameState::new(&l);
            s.board_all();
            for id in [18, first, 11, 16, 14, 9, 19, 15, 12, 20, 8] {
                assert!(matches!(s.tap(id), TapResult::Exit { .. }), "coup {id}");
                s.board_all();
            }
            assert_eq!((s.vehicles[18].state, s.vehicles[first].state, s.vehicles[other].state), (VState::Gone, VState::Gone, VState::Lot));
            assert_eq!(s.queue_groups()[0], (RED, 3));
            assert!(s.can_exit(other) && s.can_exit(6) && s.free_slot().is_some());
            // La camionnette : 1 siège perdu, et c'est bien la défaite si on la joue.
            assert_eq!(s.lost_after(tap(other)), Some((other, 1)), "camionnette {other}");
            let mut van = s.clone();
            van.tap(other);
            van.board_all();
            assert_eq!(van.defeat(), Some(Defeat::LostSeat(other)));
            // Le bus : rien à signaler, et la partie reste gagnable.
            assert_eq!(s.lost_after(tap(6)), None);
            let mut bus = s.clone();
            bus.tap(6);
            assert!(matches!(solve_state(&bus, 300_000), Solve::Solved(_)));
        }
    }

    /// Mélanger : la couleur de tête passe sur le véhicule libre, la sienne sur le véhicule enfoui ; seul le
    /// parking change, et chaque taille garde ses couleurs.
    #[test]
    fn shuffle_gives_the_head_color_to_a_free_vehicle() {
        // Une voiture rouge (0) bloquée par une bleue (1) libre ; la file : 4 rouges, puis 4 bleus.
        let l = LevelDef {
            w: 3,
            h: 3,
            vehicles: vec![v(1, 1, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Left, Kind::Car, 1)],
            slots: 1,
            locked: 0,
            queue: [vec![0; 4], vec![1; 4]].concat(),
            ..Default::default()
        };
        l.validate().unwrap();
        let s = GameState::new(&l);
        // Sans mélange, perdu : la bleue prend la seule place.
        assert_eq!(s.access_order(), vec![1, 0]);
        let plan = s.shuffle_plan(usize::MAX);
        assert_eq!(plan, vec![(0, 1), (1, 0)]);
        let mut t = s.clone();
        t.set_colors(&plan);
        t.tap(1);
        t.board_all();
        t.tap(0);
        t.board_all();
        assert!(t.is_won());
        // Déjà bien rangé : rien à mélanger.
        assert!(t.shuffle_plan(usize::MAX).is_empty());
        // Une voiture garée ne change pas ; une voiture encore au garage non plus.
        let mut u = s.clone();
        u.set_colors(&plan);
        u.tap(1);
        assert!(u.shuffle_plan(usize::MAX).iter().all(|&(id, _)| u.vehicles[id].state == VState::Lot));
    }
}
