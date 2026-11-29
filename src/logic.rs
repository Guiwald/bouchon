//! Règles du jeu, sans rendu ni entrée/sortie.
//!
//! Un niveau ([`LevelDef`]) décrit un parking (grille `w × h`) rempli de véhicules fléchés, des garages
//! qui font sortir des voitures l'une après l'autre, des places d'attente (dont certaines verrouillées)
//! et une file de passagers colorés.
//!
//! Toucher un véhicule le fait rouler tout droit dans le sens de sa flèche. Si la voie jusqu'au bord du
//! parking est libre et qu'une place d'attente est libre, il sort et se gare. Les passagers montent dans
//! l'ordre de la file : celui de devant monte dans un véhicule garé de sa couleur (le plus ancien
//! d'abord). Un véhicule plein s'en va et libère sa place. On gagne quand tout le monde est parti ; on
//! perd quand toutes les places sont prises et que le passager de devant ne trouve aucun véhicule de sa
//! couleur.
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

#[derive(Clone, Debug, PartialEq, Eq, SerJson, DeJson)]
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
        Ok(())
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
    park_counter: u32,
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
            park_counter: 0,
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
                Cell::Empty => {}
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

    /// Couleur du passager de devant.
    pub fn head_color(&self) -> Option<Color> {
        self.queue_order.get(self.head).map(|&p| self.queue[p])
    }

    /// Passagers restants dans la file.
    pub fn queue_len(&self) -> usize {
        self.queue_order.len() - self.head
    }

    /// Couleurs restantes de la file, de l'avant vers l'arrière.
    pub fn queue_colors(&self) -> impl Iterator<Item = Color> + '_ {
        self.queue_order[self.head..].iter().map(move |&p| self.queue[p])
    }

    /// Véhicule garé qui prendrait le passager de devant (le plus ancien de sa couleur), s'il y en a un.
    pub fn boarding_target(&self) -> Option<usize> {
        let c = self.head_color()?;
        self.slots
            .iter()
            .flatten()
            .map(|&id| &self.vehicles[id])
            .filter(|v| v.color == c && v.filled < v.kind.capacity())
            .min_by_key(|v| v.parked_seq)
            .map(|v| v.id)
    }

    /// Fait monter le passager de devant si son véhicule est prêt (`ready(id)` : le rendu dit si le
    /// véhicule est arrivé à sa place).
    pub fn board_one(&mut self, ready: impl Fn(usize) -> bool) -> Option<Boarding> {
        let id = self.boarding_target()?;
        if !ready(id) {
            return None;
        }
        let person = self.queue_order[self.head];
        self.head += 1;
        let VState::Slot(slot) = self.vehicles[id].state else { unreachable!() };
        let v = &mut self.vehicles[id];
        v.filled += 1;
        let color = v.color;
        let departed = v.filled >= v.kind.capacity();
        if departed {
            v.state = VState::Gone;
            self.slots[slot] = None;
        }
        Some(Boarding { vehicle: id, slot, color, person, departed })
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

    /// Partie perdue : toutes les places ouvertes sont prises et personne ne peut monter.
    pub fn is_stuck(&self) -> bool {
        !self.is_won() && self.free_slot().is_none() && self.boarding_target().is_none()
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
    pub fn magnet(&mut self) -> usize {
        let mut parked: Vec<&Vehicle> = self.slots.iter().flatten().map(|&id| &self.vehicles[id]).collect();
        parked.sort_by_key(|v| v.parked_seq);
        let mut need: Vec<(Color, u32)> = parked.iter().map(|v| (v.color, v.remaining())).collect();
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
    }
}
