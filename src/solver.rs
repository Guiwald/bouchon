//! Solveur : dit si un niveau est résoluble (sans bonus) et donne une suite de coups gagnante.
//! Mesure aussi la difficulté d'un niveau ([`difficulty`]).
//!
//! Le solveur ne manipule pas [`GameState`] (trop lent à cloner) mais un modèle compact du même jeu :
//! [`Model`] contient ce qui ne change pas (cases, voies de sortie, bloqueurs, file), [`St`] l'état
//! (masques de bits des véhicules et des cases, places d'attente, tête de file). Les règles sont
//! exactement celles de `logic.rs` ; un test différentiel le vérifie.
//!
//! Recherche : parcours en profondeur avec mémoire des états perdants (clé canonique), ordre des
//! coups guidé par la file et élagage exact des impasses (voir [`Model::feasible`]).

use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};

use crate::logic::{GameState, LevelDef, TapResult, VState};
use crate::rng::Rng;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Solve {
    /// Suite d'ids de véhicules à toucher (embarquement complet après chaque coup).
    Solved(Vec<usize>),
    Unsolvable,
    /// Budget de nœuds épuisé (ou niveau hors des limites du modèle compact).
    Unknown,
}

/// Cherche une solution en explorant au plus `node_budget` états, avec les seules places ouvertes
/// (aucun bonus). Un niveau qui ne passe pas [`LevelDef::validate`] est déclaré insoluble.
pub fn solve(level: &LevelDef, node_budget: usize) -> Solve {
    if level.validate().is_err() {
        return Solve::Unsolvable;
    }
    solve_state(&GameState::new(level), node_budget)
}

/// Comme [`solve`], mais depuis une partie en cours (bonus déjà utilisés compris : places ouvertes,
/// aimant). Les passagers prêts à monter sont d'abord embarqués. Les ids renvoyés sont ceux de
/// `state.vehicles`. Utile pour un indice : le premier coup de la solution.
pub fn solve_state(state: &GameState, node_budget: usize) -> Solve {
    let mut st = state.clone();
    st.board_all();
    match Model::from_state(&st) {
        Some((m, s)) => m.solve(&s, m.open, node_budget).0,
        None => Solve::Unknown,
    }
}

/// Rejoue une solution dans le vrai moteur (`GameState`) et dit si elle gagne.
pub fn replay(level: &LevelDef, path: &[usize]) -> bool {
    if level.validate().is_err() {
        return false;
    }
    let mut st = GameState::new(level);
    st.board_all();
    for &id in path {
        if !matches!(st.tap(id), TapResult::Exit { .. }) {
            return false;
        }
        st.board_all();
    }
    st.is_won()
}

// ---------------------------------------------------------------------------------------------------
// Mesure de difficulté
// ---------------------------------------------------------------------------------------------------

/// Mesures de difficulté d'un niveau.
#[derive(Clone, Debug, PartialEq)]
pub struct Difficulty {
    /// Part des parties gagnées par un joueur qui touche au hasard un véhicule libre.
    pub random_win: f32,
    /// Part des parties gagnées par un joueur glouton : il prend un véhicule libre de la couleur de
    /// tête, sinon celui dont la couleur sera demandée le plus tôt (10 % de coups au hasard).
    pub greedy_win: f32,
    /// Part des parties gagnées par un joueur qui anticipe : il essaie chaque coup et regarde
    /// [`LOOKAHEAD_DEPTH`] coups plus loin (en sachant reconnaître une impasse), puis joue le meilleur.
    /// Un niveau « intéressant » : le glouton y échoue souvent, l'anticipateur y gagne presque toujours.
    pub lookahead_win: f32,
    /// Nœuds explorés par le solveur pour conclure.
    pub solver_nodes: usize,
    /// `Some(true)` résoluble, `Some(false)` insoluble, `None` budget épuisé.
    pub solvable: Option<bool>,
    /// Nombre de coups de la solution trouvée (= nombre de véhicules).
    pub solution_len: usize,
    /// Plus grand nombre de véhicules garés en même temps le long de la solution trouvée.
    pub peak_slots: u8,
    /// Nombre moyen de places occupées juste après chaque coup de la solution trouvée.
    pub mean_slots: f32,
    /// Plus petit nombre de places ouvertes qui suffit encore (`None` si le budget n'a pas permis de
    /// conclure). La marge du niveau est `slots - min_slots`.
    pub min_slots: Option<u8>,
    /// Note synthétique, de 0 (trivial) à 1 (presque personne ne gagne sans réfléchir) :
    /// `1 - (0.3 × random_win + 0.7 × greedy_win)`.
    pub score: f32,
}

/// Profondeur d'anticipation du joueur « anticipateur ».
pub const LOOKAHEAD_DEPTH: usize = 2;
/// Budget du solveur pour [`difficulty`].
const DIFF_BUDGET: usize = 300_000;
/// Budget par nombre de places essayé pour `min_slots`.
const MIN_SLOTS_BUDGET: usize = 100_000;

/// Mesure la difficulté : `playouts` parties de chacun des trois joueurs simulés (graine `seed`),
/// puis le solveur, puis la marge de places. Peut prendre du temps sur un gros niveau (preuves
/// d'insolubilité avec moins de places) : à réserver aux outils hors ligne ; le générateur utilise
/// une version allégée.
pub fn difficulty(level: &LevelDef, playouts: usize, seed: u64) -> Difficulty {
    let mut d = Difficulty {
        random_win: 0.0,
        greedy_win: 0.0,
        lookahead_win: 0.0,
        solver_nodes: 0,
        solvable: Some(false),
        solution_len: 0,
        peak_slots: 0,
        mean_slots: 0.0,
        min_slots: None,
        score: 1.0,
    };
    if level.validate().is_err() {
        return d;
    }
    let Some((m, s)) = Model::from_level(level) else {
        d.solvable = None;
        return d;
    };
    let mut rng = Rng::new(seed);
    let n = playouts.max(1) as f32;
    let (rw, gw) = m.playouts(&s, playouts, &mut rng);
    let lw = m.lookahead_playouts(&s, playouts, LOOKAHEAD_DEPTH, &mut rng);
    d.random_win = rw as f32 / n;
    d.greedy_win = gw as f32 / n;
    d.lookahead_win = lw as f32 / n;
    d.score = score(d.random_win, d.greedy_win);
    let (res, nodes) = m.solve(&s, m.open, DIFF_BUDGET);
    d.solver_nodes = nodes;
    match res {
        Solve::Solved(path) => {
            d.solvable = Some(true);
            d.solution_len = path.len();
            let (peak, sum) = m.occupancy(&s, &path);
            d.peak_slots = peak;
            d.mean_slots = sum as f32 / path.len().max(1) as f32;
            // Marge : on essaie avec de moins en moins de places, à partir du pic de la solution.
            let mut min = (peak as usize).max(1);
            let mut known = true;
            while min > 1 {
                match m.solve(&s, min - 1, MIN_SLOTS_BUDGET).0 {
                    Solve::Solved(p) => min = (m.occupancy(&s, &p).0 as usize).clamp(1, min - 1),
                    Solve::Unsolvable => break,
                    Solve::Unknown => {
                        known = false;
                        break;
                    }
                }
            }
            if known {
                d.min_slots = Some(min as u8);
            }
        }
        Solve::Unsolvable => d.solvable = Some(false),
        Solve::Unknown => d.solvable = None,
    }
    d
}

/// Note synthétique de difficulté à partir des taux de victoire.
pub(crate) fn score(random_win: f32, greedy_win: f32) -> f32 {
    1.0 - (0.3 * random_win + 0.7 * greedy_win)
}

// ---------------------------------------------------------------------------------------------------
// Modèle compact
// ---------------------------------------------------------------------------------------------------

/// Nombre maximal de places d'attente du modèle compact. Au-delà, on résout avec moins de places
/// (une solution trouvée reste valable ; un échec devient « inconnu »).
pub(crate) const MAX_SLOTS: usize = 8;
const NONE: u8 = u8::MAX;

#[inline]
pub(crate) fn bit(i: usize) -> u128 {
    1u128 << i
}

/// Itère sur les bits à 1 d'un masque, du plus petit au plus grand.
#[inline]
pub(crate) fn bits(mut m: u128) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if m == 0 {
            None
        } else {
            let i = m.trailing_zeros() as usize;
            m &= m - 1;
            Some(i)
        }
    })
}

/// Un garage, côté modèle.
#[derive(Clone, Debug)]
pub(crate) struct GarageM {
    /// Case de sortie (0 si hors grille : le garage ne peut rien sortir).
    pub front: u128,
    /// Voitures, dans l'ordre de sortie.
    pub cars: Vec<u8>,
}

/// Partie fixe d'un niveau : tout ce qui ne change pas pendant la partie.
#[derive(Clone, Debug)]
pub(crate) struct Model {
    pub n: usize,
    pub color: Vec<u8>,
    pub kind: Vec<u8>,
    pub cap: Vec<u8>,
    /// Cases occupées dans le parking (pour une voiture de garage : la case de sortie du garage).
    pub cells: Vec<u128>,
    /// Cases qui doivent être vides pour sortir (de la case devant la tête jusqu'au bord).
    pub lane: Vec<u128>,
    /// Véhicules qui ne pourront jamais sortir (voie barrée par un garage, ou garage sans sortie).
    pub never: u128,
    /// Garages à réveiller quand ce véhicule quitte le parking.
    pub touches: Vec<Vec<u8>>,
    /// Bloqueurs potentiels : véhicules qui doivent être partis avant que celui-ci puisse sortir.
    pub blockers: Vec<Vec<u8>>,
    pub garages: Vec<GarageM>,
    /// Véhicules de chaque couleur.
    pub color_mask: [u128; 16],
    /// File restante, de l'avant vers l'arrière.
    pub queue: Vec<u8>,
    /// Places d'attente ouvertes (bornées à [`MAX_SLOTS`]).
    pub open: usize,
    /// Le nombre de places a été borné : un « insoluble » n'est alors pas une preuve.
    pub clamped: bool,
}

/// État d'une partie dans le modèle compact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct St {
    /// Véhicules dans le parking.
    pub lot: u128,
    /// Véhicules pas encore touchés (dans le parking ou dans un garage).
    pub present: u128,
    /// Cases occupées (véhicules du parking et garages).
    pub occ: u128,
    /// Véhicules garés, dans l'ordre d'arrivée, et passagers déjà montés.
    pub slot_v: [u8; MAX_SLOTS],
    pub slot_f: [u8; MAX_SLOTS],
    pub ns: u8,
    /// Index du passager de devant dans `Model::queue`.
    pub head: u16,
}

impl Model {
    /// Modèle d'un niveau, passagers de départ embarqués.
    pub fn from_level(level: &LevelDef) -> Option<(Model, St)> {
        Model::from_state(&GameState::new(level))
    }

    /// Construit le modèle à partir d'une partie, puis embarque ce qui peut l'être.
    /// `None` si la partie dépasse les limites du modèle (128 cases, 128 véhicules, 16 couleurs,
    /// [`MAX_SLOTS`] véhicules garés).
    pub fn from_state(st: &GameState) -> Option<(Model, St)> {
        let (w, h) = (st.w, st.h);
        let n = st.vehicles.len();
        if w <= 0 || h <= 0 || (w * h) as usize > 128 || n > 128 {
            return None;
        }
        let inb = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h;
        let cbit = |x: i32, y: i32| bit((y * w + x) as usize);
        let mut garage_cells = 0u128;
        let mut garages = Vec::with_capacity(st.garages.len());
        for g in &st.garages {
            if inb(g.x, g.y) {
                garage_cells |= cbit(g.x, g.y);
            }
            let (fx, fy) = g.front();
            let front = if inb(fx, fy) { cbit(fx, fy) } else { 0 };
            garages.push(GarageM { front, cars: g.cars.iter().map(|&c| c as u8).collect() });
        }
        let mut m = Model {
            n,
            color: Vec::with_capacity(n),
            kind: Vec::with_capacity(n),
            cap: Vec::with_capacity(n),
            cells: Vec::with_capacity(n),
            lane: Vec::with_capacity(n),
            never: 0,
            touches: vec![Vec::new(); n],
            blockers: vec![Vec::new(); n],
            garages,
            color_mask: [0; 16],
            queue: st.queue_colors().collect(),
            open: st.unlocked.min(MAX_SLOTS),
            clamped: st.unlocked > MAX_SLOTS,
        };
        if m.queue.iter().any(|&c| c >= 16) || m.queue.len() >= u16::MAX as usize {
            return None;
        }
        for v in &st.vehicles {
            if v.color >= 16 {
                return None;
            }
            let mut cells = 0u128;
            let mut out = false;
            for (x, y) in v.cells() {
                if inb(x, y) {
                    cells |= cbit(x, y);
                } else {
                    out = true;
                }
            }
            let (dx, dy) = v.dir.delta();
            let (mut x, mut y) = (v.x + dx, v.y + dy);
            let mut lane = 0u128;
            while inb(x, y) {
                lane |= cbit(x, y);
                x += dx;
                y += dy;
            }
            if out || lane & garage_cells != 0 {
                m.never |= bit(v.id);
            }
            m.color.push(v.color);
            m.kind.push(v.kind.to_u8());
            m.cap.push(v.kind.capacity() as u8);
            m.cells.push(cells);
            m.lane.push(lane);
            m.color_mask[v.color as usize] |= bit(v.id);
        }
        // Garages : à réveiller par leurs voitures et par tout véhicule posé sur leur case de sortie.
        for (gi, g) in m.garages.iter().enumerate() {
            if g.front == 0 {
                for &c in &g.cars {
                    m.never |= bit(c as usize);
                }
            }
            for v in 0..n {
                let own = st.vehicles[v].garage == Some(gi);
                if own || (st.vehicles[v].garage.is_none() && m.cells[v] & g.front != 0) {
                    m.touches[v].push(gi as u8);
                }
            }
        }
        // Bloqueurs potentiels (statiques ; on filtre ensuite par `present`).
        for v in 0..n {
            let mut b = 0u128;
            for u in 0..n {
                if u != v && st.vehicles[u].garage.is_none() && m.cells[u] & m.lane[v] != 0 {
                    b |= bit(u);
                }
            }
            for g in &m.garages {
                if g.front & m.lane[v] != 0 {
                    for &c in &g.cars {
                        b |= bit(c as usize);
                    }
                }
            }
            if let Some(gi) = st.vehicles[v].garage {
                let g = &m.garages[gi];
                for &c in g.cars.iter().take_while(|&&c| c as usize != v) {
                    b |= bit(c as usize);
                }
                for u in 0..n {
                    if st.vehicles[u].garage.is_none() && m.cells[u] & g.front != 0 {
                        b |= bit(u);
                    }
                }
            }
            b &= !bit(v);
            m.blockers[v] = bits(b).map(|i| i as u8).collect();
        }
        // État.
        let mut s = St { lot: 0, present: 0, occ: garage_cells, slot_v: [NONE; MAX_SLOTS], slot_f: [0; MAX_SLOTS], ns: 0, head: 0 };
        let mut parked: Vec<(u32, usize)> = Vec::new();
        for v in &st.vehicles {
            match v.state {
                VState::Lot => {
                    s.lot |= bit(v.id);
                    s.present |= bit(v.id);
                    s.occ |= m.cells[v.id];
                }
                VState::InGarage => s.present |= bit(v.id),
                VState::Slot(_) => parked.push((v.parked_seq, v.id)),
                VState::Gone => {}
            }
        }
        if parked.len() > MAX_SLOTS {
            return None;
        }
        parked.sort();
        for (i, &(_, id)) in parked.iter().enumerate() {
            s.slot_v[i] = id as u8;
            s.slot_f[i] = st.vehicles[id].filled as u8;
        }
        s.ns = parked.len() as u8;
        m.board_all(&mut s);
        Some((m, s))
    }

    /// Véhicules qui peuvent sortir (dans le parking, voie libre).
    #[inline]
    pub fn free_mask(&self, s: &St) -> u128 {
        let mut f = 0u128;
        for v in bits(s.lot) {
            if self.lane[v] & s.occ == 0 {
                f |= bit(v);
            }
        }
        f
    }

    /// Fait sortir `v` (supposé libre, avec une place libre) et le gare.
    pub fn tap(&self, s: &mut St, v: usize) {
        let b = bit(v);
        s.lot &= !b;
        s.present &= !b;
        s.occ &= !self.cells[v];
        let i = s.ns as usize;
        s.slot_v[i] = v as u8;
        s.slot_f[i] = 0;
        s.ns += 1;
        for &g in &self.touches[v] {
            self.spawn(s, g as usize);
        }
    }

    /// Fait sortir la prochaine voiture du garage si sa case de sortie est libre.
    fn spawn(&self, s: &mut St, gi: usize) {
        let g = &self.garages[gi];
        if g.front == 0 || s.occ & g.front != 0 {
            return;
        }
        if let Some(&c) = g.cars.iter().find(|&&c| s.present & bit(c as usize) != 0) {
            s.lot |= bit(c as usize);
            s.occ |= g.front;
        }
    }

    /// Fait monter un passager de couleur `c` dans le plus ancien véhicule garé de sa couleur.
    /// Renvoie faux si aucun véhicule garé n'a cette couleur.
    #[inline]
    pub fn board_color(&self, s: &mut St, c: u8) -> bool {
        let ns = s.ns as usize;
        let Some(i) = (0..ns).find(|&i| self.color[s.slot_v[i] as usize] == c) else {
            return false;
        };
        s.slot_f[i] += 1;
        if s.slot_f[i] >= self.cap[s.slot_v[i] as usize] {
            for j in i..ns - 1 {
                s.slot_v[j] = s.slot_v[j + 1];
                s.slot_f[j] = s.slot_f[j + 1];
            }
            s.slot_v[ns - 1] = NONE;
            s.slot_f[ns - 1] = 0;
            s.ns -= 1;
        }
        true
    }

    /// Embarque tant que le passager de devant trouve un véhicule.
    pub fn board_all(&self, s: &mut St) {
        while (s.head as usize) < self.queue.len() && self.board_color(s, self.queue[s.head as usize]) {
            s.head += 1;
        }
    }

    #[inline]
    pub fn won(&self, s: &St) -> bool {
        s.present == 0 && s.ns == 0
    }

    /// Ensemble des véhicules qui doivent quitter le parking avant `v` (fermeture transitive de ses
    /// bloqueurs encore présents) et sa taille. `None` si `v` ne pourra jamais sortir ou si la
    /// taille dépasse `limit`.
    pub fn closure(&self, s: &St, v: usize, limit: usize) -> Option<(usize, u128)> {
        if self.never & bit(v) != 0 {
            return None;
        }
        let mut seen = bit(v);
        let mut stack = [0u8; 128];
        let mut top = 1usize;
        stack[0] = v as u8;
        let mut count = 0usize;
        while top > 0 {
            top -= 1;
            let x = stack[top] as usize;
            for &b in &self.blockers[x] {
                let bb = bit(b as usize);
                if s.present & bb != 0 && seen & bb == 0 {
                    if self.never & bb != 0 {
                        return None;
                    }
                    seen |= bb;
                    count += 1;
                    if count > limit {
                        return None;
                    }
                    stack[top] = b;
                    top += 1;
                }
            }
        }
        Some((count, seen & !bit(v)))
    }

    /// Condition nécessaire de victoire, exacte pour le prochain embarquement : après
    /// l'embarquement, le passager de devant (couleur X) n'a aucun véhicule garé ; personne ne
    /// montera avant qu'un véhicule X se gare, donc les places ne font que se remplir. Il faut un
    /// véhicule X dont les bloqueurs (directs et indirects) tiennent, avec lui, dans les places
    /// libres. Renvoie le meilleur véhicule X (le moins enfoui) et l'ensemble de ses bloqueurs.
    pub fn feasible(&self, s: &St, open: usize) -> Option<(usize, u128)> {
        let head = s.head as usize;
        if head >= self.queue.len() {
            return None; // des véhicules restent mais plus personne pour les remplir
        }
        let free_slots = open.saturating_sub(s.ns as usize);
        if free_slots == 0 {
            return None;
        }
        let x = self.queue[head] as usize;
        let mut best: Option<(usize, usize, u128)> = None;
        for v in bits(s.present & self.color_mask[x]) {
            let limit = match best {
                None => free_slots - 1,
                Some((0, _, _)) => break,
                Some((c, _, _)) => c - 1,
            };
            if let Some((c, mask)) = self.closure(s, v, limit) {
                best = Some((c, v, mask));
            }
        }
        best.map(|(_, v, mask)| (v, mask))
    }

    /// Pour chaque couleur, position (dans la file restante) du premier passager qui ne trouvera pas
    /// de place dans les véhicules déjà garés. `u16::MAX` si aucun.
    pub fn demand(&self, s: &St) -> [u16; 16] {
        let mut cover = [0u16; 16];
        for i in 0..s.ns as usize {
            let v = s.slot_v[i] as usize;
            cover[self.color[v] as usize] += (self.cap[v] - s.slot_f[i]) as u16;
        }
        let mut need = 0u16;
        for v in bits(s.present) {
            need |= 1 << self.color[v];
        }
        let mut first = [u16::MAX; 16];
        for (k, &c) in self.queue[s.head as usize..].iter().enumerate() {
            if need == 0 {
                break;
            }
            let c = c as usize;
            if cover[c] > 0 {
                cover[c] -= 1;
            } else if need & (1 << c) != 0 {
                first[c] = k as u16;
                need &= !(1 << c);
            }
        }
        first
    }

    /// Clé canonique d'un état : véhicules restants, tête de file et contenu des places, décrit par
    /// (couleur, gabarit, passagers montés) et trié par couleur. L'ordre entre couleurs différentes
    /// n'a pas d'effet ; l'ordre au sein d'une couleur en a un, on le garde. Les véhicules garés sont
    /// anonymes : seuls leur couleur, leur gabarit et leur remplissage comptent pour la suite.
    fn key(&self, s: &St) -> (u128, u128) {
        let ns = s.ns as usize;
        let mut e = [0u32; MAX_SLOTS];
        for (i, slot) in e.iter_mut().enumerate().take(ns) {
            let v = s.slot_v[i] as usize;
            let entry = ((self.kind[v] as u32) << 4) | s.slot_f[i] as u32;
            *slot = ((self.color[v] as u32) << 24) | ((i as u32) << 16) | entry;
        }
        e[..ns].sort_unstable();
        let mut lo = s.head as u128 | ((ns as u128) << 16);
        for (i, &x) in e[..ns].iter().enumerate() {
            let packed = (((x >> 24) & 0xF) << 6) | (x & 0x3F);
            lo |= (packed as u128) << (20 + 10 * i);
        }
        (s.present, lo)
    }

    /// Occupation des places le long de `path` : (pic, somme des occupations juste après chaque coup).
    pub fn occupancy(&self, s0: &St, path: &[usize]) -> (u8, usize) {
        let mut s = s0.clone();
        let mut peak = s.ns;
        let mut sum = 0usize;
        for &v in path {
            self.tap(&mut s, v);
            peak = peak.max(s.ns);
            self.board_all(&mut s);
            sum += s.ns as usize;
        }
        (peak, sum)
    }

    /// Recherche avec `open` places. Renvoie aussi le nombre de nœuds explorés.
    pub fn solve(&self, s0: &St, open: usize, budget: usize) -> (Solve, usize) {
        let mut search = Search { m: self, open: open.clamp(1, MAX_SLOTS), failed: FxSet::default(), nodes: 0, budget, path: Vec::with_capacity(self.n) };
        let mut s = s0.clone();
        self.board_all(&mut s);
        let res = match search.dfs(&s) {
            Some(true) => Solve::Solved(search.path.iter().map(|&v| v as usize).collect()),
            Some(false) if self.clamped || open > MAX_SLOTS => Solve::Unknown,
            Some(false) => Solve::Unsolvable,
            None => Solve::Unknown,
        };
        (res, search.nodes)
    }

    // -----------------------------------------------------------------------------------------------
    // Joueurs simulés
    // -----------------------------------------------------------------------------------------------

    /// Parties simulées : (victoires au hasard, victoires du glouton), `n` parties chacun.
    pub fn playouts(&self, s0: &St, n: usize, rng: &mut Rng) -> (usize, usize) {
        let rw = (0..n).filter(|_| self.playout(s0, rng, None)).count();
        let gw = (0..n).filter(|_| self.playout(s0, rng, Some(0.1))).count();
        (rw, gw)
    }

    /// Victoires de l'anticipateur sur `n` parties.
    pub fn lookahead_playouts(&self, s0: &St, n: usize, depth: usize, rng: &mut Rng) -> usize {
        (0..n).filter(|_| self.lookahead_playout(s0, depth, rng)).count()
    }

    /// Une partie : au hasard (`eps = None`) ou gloutonne avec une part `eps` de coups au hasard.
    fn playout(&self, s0: &St, rng: &mut Rng, eps: Option<f32>) -> bool {
        let mut s = s0.clone();
        let mut buf = [0u8; 128];
        loop {
            if self.won(&s) {
                return true;
            }
            if s.ns as usize >= self.open {
                return false;
            }
            let free = self.free_mask(&s);
            if free == 0 {
                return false;
            }
            let greedy = match eps {
                Some(e) => !rng.chance(e),
                None => false,
            };
            let mut k = 0;
            if greedy {
                // Les véhicules libres dont la couleur sera demandée le plus tôt.
                let d = self.demand(&s);
                let mut best = u16::MAX;
                for v in bits(free) {
                    let dv = d[self.color[v] as usize];
                    if dv < best {
                        best = dv;
                        k = 0;
                    }
                    if dv == best {
                        buf[k] = v as u8;
                        k += 1;
                    }
                }
            } else {
                for v in bits(free) {
                    buf[k] = v as u8;
                    k += 1;
                }
            }
            let v = buf[rng.below(k)] as usize;
            self.tap(&mut s, v);
            self.board_all(&mut s);
        }
    }

    /// Valeur heuristique d'un état pour l'anticipateur (plus grand = mieux). Une impasse détectée
    /// (voir [`Model::feasible`]) vaut le minimum.
    fn eval(&self, s: &St) -> i32 {
        if self.won(s) {
            return i32::MAX;
        }
        if self.feasible(s, self.open).is_none() {
            return i32::MIN;
        }
        s.head as i32 + 6 * (self.open as i32 - s.ns as i32)
    }

    /// Meilleure valeur atteignable en `depth` coups au plus depuis `s`.
    fn lookahead_value(&self, s: &St, depth: usize) -> i32 {
        let here = self.eval(s);
        if depth == 0 || here == i32::MAX || here == i32::MIN {
            return here;
        }
        let mut best = i32::MIN;
        for v in bits(self.free_mask(s)) {
            let mut t = s.clone();
            self.tap(&mut t, v);
            self.board_all(&mut t);
            best = best.max(self.lookahead_value(&t, depth - 1));
            if best == i32::MAX {
                break;
            }
        }
        best
    }

    /// Une partie de l'anticipateur : chaque coup libre est évalué `depth` coups plus loin ; on
    /// joue le meilleur (au hasard parmi les ex æquo).
    fn lookahead_playout(&self, s0: &St, depth: usize, rng: &mut Rng) -> bool {
        let mut s = s0.clone();
        let mut buf = [0u8; 128];
        loop {
            if self.won(&s) {
                return true;
            }
            if s.ns as usize >= self.open {
                return false;
            }
            let free = self.free_mask(&s);
            if free == 0 {
                return false;
            }
            let mut best = i32::MIN;
            let mut k = 0;
            for v in bits(free) {
                let mut t = s.clone();
                self.tap(&mut t, v);
                self.board_all(&mut t);
                let val = self.lookahead_value(&t, depth.saturating_sub(1));
                if val > best || k == 0 {
                    best = val;
                    k = 0;
                }
                if val == best {
                    buf[k] = v as u8;
                    k += 1;
                }
            }
            let v = buf[rng.below(k)] as usize;
            self.tap(&mut s, v);
            self.board_all(&mut s);
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Recherche
// ---------------------------------------------------------------------------------------------------

/// Hachage rapide (type Fx) avec un mélange final, pour la table des états perdants. Seules les
/// recherches dans la table en dépendent : le résultat du solveur est déterministe.
#[derive(Default)]
struct FxHasher(u64);

impl FxHasher {
    #[inline]
    fn add(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

impl Hasher for FxHasher {
    fn finish(&self) -> u64 {
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.add(b as u64);
        }
    }
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    fn write_u128(&mut self, i: u128) {
        self.add(i as u64);
        self.add((i >> 64) as u64);
    }
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
}

type FxSet<T> = HashSet<T, BuildHasherDefault<FxHasher>>;

struct Search<'a> {
    m: &'a Model,
    open: usize,
    failed: FxSet<(u128, u128)>,
    nodes: usize,
    budget: usize,
    path: Vec<u8>,
}

impl Search<'_> {
    /// `Some(true)` gagné (le chemin est dans `self.path`), `Some(false)` perdu, `None` budget épuisé.
    fn dfs(&mut self, s: &St) -> Option<bool> {
        let m = self.m;
        if m.won(s) {
            return Some(true);
        }
        if s.ns as usize >= self.open {
            return Some(false);
        }
        let key = m.key(s);
        if self.failed.contains(&key) {
            return Some(false);
        }
        self.nodes += 1;
        if self.nodes > self.budget {
            return None;
        }
        let Some((target, dig)) = m.feasible(s, self.open) else {
            self.failed.insert(key);
            return Some(false);
        };
        for v in self.order_moves(s, target, dig) {
            let mut t = s.clone();
            m.tap(&mut t, v as usize);
            m.board_all(&mut t);
            self.path.push(v);
            match self.dfs(&t) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => return None,
            }
            self.path.pop();
        }
        self.failed.insert(key);
        Some(false)
    }

    /// Ordre des coups : d'abord les véhicules libres de la couleur de tête (les plus petits d'abord :
    /// ils repartent plus vite), puis les bloqueurs du véhicule de tête le moins enfoui, puis les
    /// autres, par ordre de demande de leur couleur. Tous les coups libres sont essayés.
    fn order_moves(&self, s: &St, target: usize, dig: u128) -> Vec<u8> {
        let m = self.m;
        let free = m.free_mask(s);
        let x = m.color[target] as usize;
        let demand = m.demand(s);
        let mut moves: Vec<(u32, u8)> = Vec::with_capacity(free.count_ones() as usize);
        for v in bits(free) {
            let rank = if m.color[v] as usize == x {
                m.cap[v] as u32
            } else if dig & bit(v) != 0 {
                (1 << 16) + demand[m.color[v] as usize] as u32
            } else {
                (2 << 16) + demand[m.color[v] as usize] as u32
            };
            moves.push((rank, v as u8));
        }
        moves.sort_unstable();
        moves.into_iter().map(|(_, v)| v).collect()
    }
}

// ---------------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::{Dir, GarageDef, Kind, VehicleDef};

    fn v(x: i32, y: i32, dir: Dir, kind: Kind, color: u8) -> VehicleDef {
        VehicleDef { x, y, dir: dir.to_u8(), kind: kind.to_u8(), color }
    }

    /// L'ancien solveur naïf (sans mémoire ni élagage) sert d'oracle sur de petits niveaux.
    fn oracle(level: &LevelDef) -> Option<bool> {
        fn dfs(st: &GameState, nodes: &mut usize) -> Option<bool> {
            if st.is_won() {
                return Some(true);
            }
            *nodes += 1;
            if *nodes > 3_000_000 {
                return None;
            }
            if st.free_slot().is_none() {
                return Some(false);
            }
            let mut unknown = false;
            for id in st.exitable() {
                let mut s = st.clone();
                s.tap(id);
                s.board_all();
                match dfs(&s, nodes) {
                    Some(true) => return Some(true),
                    Some(false) => {}
                    None => unknown = true,
                }
            }
            if unknown {
                None
            } else {
                Some(false)
            }
        }
        let mut st = GameState::new(level);
        st.board_all();
        dfs(&st, &mut 0)
    }

    /// Vérifie la disposition seule (couleurs et file remplacées par une couleur unique).
    fn layout_ok(l: &LevelDef) -> bool {
        let mut l = l.clone();
        for vd in &mut l.vehicles {
            vd.color = 0;
        }
        for g in &mut l.garages {
            g.cars.iter_mut().for_each(|c| *c = 0);
        }
        let seats = l.vehicles.iter().map(|v| Kind::from_u8(v.kind).capacity()).sum::<u32>() + 4 * l.garages.iter().map(|g| g.cars.len() as u32).sum::<u32>();
        l.queue = vec![0; seats as usize];
        l.validate().is_ok()
    }

    /// Petit niveau aléatoire valide (pas forcément résoluble), avec parfois un garage.
    pub(crate) fn random_level(rng: &mut Rng, max_vehicles: usize) -> LevelDef {
        loop {
            let (w, h) = (rng.range(2, 4), rng.range(2, if max_vehicles > 6 { 5 } else { 4 }));
            let colors = rng.range(1, 3) as usize;
            let mut l = LevelDef { w, h, vehicles: vec![], garages: vec![], slots: rng.range(1, 3) as u8, locked: 0, queue: vec![], tier: 0, par: 0 };
            let nv = rng.range(1, max_vehicles as i32) as usize;
            for _ in 0..nv * 4 {
                if l.vehicles.len() >= nv {
                    break;
                }
                let kind = if rng.chance(0.25) {
                    Kind::Van
                } else if rng.chance(0.1) {
                    Kind::Bus
                } else {
                    Kind::Car
                };
                l.vehicles.push(v(rng.range(0, w - 1), rng.range(0, h - 1), *rng.pick(&Dir::ALL), kind, rng.below(colors) as u8));
                if !layout_ok(&l) {
                    l.vehicles.pop();
                }
            }
            if rng.chance(0.4) {
                let cars = (0..rng.range(1, 2)).map(|_| rng.below(colors) as u8).collect();
                l.garages.push(GarageDef { x: rng.range(0, w - 1), y: rng.range(0, h - 1), dir: rng.below(4) as u8, cars });
                if !layout_ok(&l) {
                    l.garages.pop();
                }
            }
            if l.vehicle_count() == 0 {
                continue;
            }
            for vd in &l.vehicles {
                l.queue.extend(std::iter::repeat(vd.color).take(Kind::from_u8(vd.kind).capacity() as usize));
            }
            for g in &l.garages {
                for &c in &g.cars {
                    l.queue.extend(std::iter::repeat(c).take(4));
                }
            }
            // File : des paquets de 2 mélangés.
            let mut chunks: Vec<Vec<u8>> = l.queue.chunks(2).map(|c| c.to_vec()).collect();
            rng.shuffle(&mut chunks);
            l.queue = chunks.concat();
            if l.validate().is_ok() {
                return l;
            }
        }
    }

    /// Le modèle compact suit exactement le moteur, coup par coup.
    #[test]
    fn compact_model_matches_engine() {
        let mut rng = Rng::new(7);
        for _ in 0..600 {
            let l = random_level(&mut rng, 7);
            let mut st = GameState::new(&l);
            st.board_all();
            let (m, mut s) = Model::from_state(&st).unwrap();
            for _ in 0..40 {
                let ex = st.exitable();
                let fm: Vec<usize> = bits(m.free_mask(&s)).collect();
                assert_eq!(ex, fm, "{}", l.to_json());
                let mut parked: Vec<_> = st.slots.iter().flatten().map(|&id| &st.vehicles[id]).collect();
                parked.sort_by_key(|v| v.parked_seq);
                let engine: Vec<(u8, u32)> = parked.iter().map(|v| (v.color, v.filled)).collect();
                let model: Vec<(u8, u32)> = (0..s.ns as usize).map(|i| (m.color[s.slot_v[i] as usize], s.slot_f[i] as u32)).collect();
                assert_eq!(engine, model, "{}", l.to_json());
                assert_eq!(st.queue_len(), m.queue.len() - s.head as usize);
                assert_eq!(st.is_won(), m.won(&s));
                if ex.is_empty() {
                    break;
                }
                let id = *rng.pick(&ex);
                match st.tap(id) {
                    TapResult::NoFreeSlot { .. } => {
                        assert!(s.ns as usize >= m.open);
                        break;
                    }
                    TapResult::Exit { .. } => {}
                    r => panic!("{r:?}"),
                }
                m.tap(&mut s, id);
                st.board_all();
                m.board_all(&mut s);
            }
        }
    }

    /// Le solveur rapide est d'accord avec le solveur naïf, et ses solutions gagnent dans le moteur.
    #[test]
    fn solver_matches_oracle() {
        let mut rng = Rng::new(11);
        let (mut solved, mut unsolvable, mut with_garage) = (0, 0, 0);
        for i in 0..1500 {
            let l = random_level(&mut rng, if i % 3 == 0 { 9 } else { 6 });
            with_garage += l.garages.iter().any(|g| !g.cars.is_empty()) as usize;
            let expect = oracle(&l).expect("budget de l'oracle");
            match solve(&l, 1_000_000) {
                Solve::Solved(p) => {
                    assert!(expect, "faux positif : {}", l.to_json());
                    assert!(replay(&l, &p), "solution invalide : {}", l.to_json());
                    solved += 1;
                }
                Solve::Unsolvable => {
                    assert!(!expect, "faux négatif : {}", l.to_json());
                    unsolvable += 1;
                }
                Solve::Unknown => panic!("budget"),
            }
        }
        assert!(solved > 200 && unsolvable > 200 && with_garage > 100, "{solved} {unsolvable} {with_garage}");
    }

    #[test]
    fn small_solvable_case() {
        // La rouge (0) est bloquée par la bleue (1) ; la file veut du rouge d'abord : il faut garer la
        // bleue en attendant, ce qui demande 2 places.
        let l = LevelDef {
            w: 3,
            h: 3,
            vehicles: vec![v(1, 1, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Left, Kind::Car, 1)],
            garages: vec![],
            slots: 2,
            locked: 0,
            queue: vec![0, 0, 0, 0, 1, 1, 1, 1],
            tier: 0,
            par: 0,
        };
        match solve(&l, 1000) {
            Solve::Solved(p) => {
                assert_eq!(p, vec![1, 0]);
                assert!(replay(&l, &p));
            }
            r => panic!("{r:?}"),
        }
        let d = difficulty(&l, 50, 1);
        assert_eq!(d.solvable, Some(true));
        assert_eq!(d.min_slots, Some(2));
        assert_eq!(d.peak_slots, 2);
        // Avec une seule place, c'est impossible.
        let one = LevelDef { slots: 1, ..l };
        assert_eq!(solve(&one, 1000), Solve::Unsolvable);
    }

    #[test]
    fn small_unsolvable_case() {
        // Trois voitures libres, deux places, mais la file entrelace les trois couleurs : il faudrait
        // trois véhicules garés en même temps.
        let l = LevelDef {
            w: 3,
            h: 1,
            vehicles: vec![v(0, 0, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Up, Kind::Car, 1), v(2, 0, Dir::Up, Kind::Car, 2)],
            garages: vec![],
            slots: 2,
            locked: 1,
            queue: vec![0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2],
            tier: 0,
            par: 0,
        };
        l.validate().unwrap();
        assert_eq!(solve(&l, 10_000), Solve::Unsolvable);
        assert_eq!(oracle(&l), Some(false));
        // Avec la place verrouillée ouverte, ça passe.
        let three = LevelDef { slots: 3, locked: 0, ..l };
        assert!(matches!(solve(&three, 10_000), Solve::Solved(_)));
    }

    #[test]
    fn garage_cases() {
        // Un garage en bas sort deux voitures vers le haut ; une voiture au-dessus bloque la sortie.
        let l = LevelDef {
            w: 1,
            h: 3,
            vehicles: vec![v(0, 0, Dir::Up, Kind::Car, 1)],
            garages: vec![GarageDef { x: 0, y: 2, dir: Dir::Up.to_u8(), cars: vec![0, 0] }],
            slots: 2,
            locked: 0,
            queue: [vec![0; 8], vec![1; 4]].concat(),
            tier: 0,
            par: 0,
        };
        l.validate().unwrap();
        match solve(&l, 1000) {
            Solve::Solved(p) => assert!(replay(&l, &p)),
            r => panic!("{r:?}"),
        }
        // Avec une seule place, la bleue doit attendre la fin des rouges du garage : impossible.
        assert_eq!(solve(&LevelDef { slots: 1, ..l.clone() }, 1000), Solve::Unsolvable);
        // Une voiture dont la voie passe sur un garage ne sortira jamais.
        let l2 = LevelDef {
            w: 3,
            h: 1,
            vehicles: vec![v(0, 0, Dir::Right, Kind::Car, 0)],
            garages: vec![GarageDef { x: 2, y: 0, dir: Dir::Up.to_u8(), cars: vec![] }],
            slots: 2,
            locked: 0,
            queue: vec![0; 4],
            tier: 0,
            par: 0,
        };
        assert_eq!(solve(&l2, 1000), Solve::Unsolvable);
        assert_eq!(oracle(&l2), Some(false));
    }

    #[test]
    fn solve_state_after_moves() {
        let l = LevelDef {
            w: 3,
            h: 3,
            vehicles: vec![v(1, 1, Dir::Up, Kind::Car, 0), v(1, 0, Dir::Left, Kind::Car, 1), v(0, 2, Dir::Down, Kind::Car, 1)],
            garages: vec![],
            slots: 3,
            locked: 0,
            queue: [vec![0; 4], vec![1; 8]].concat(),
            tier: 0,
            par: 0,
        };
        let mut st = GameState::new(&l);
        st.tap(2);
        st.board_all();
        match solve_state(&st, 1000) {
            Solve::Solved(p) => {
                for id in p {
                    assert!(matches!(st.tap(id), TapResult::Exit { .. }));
                    st.board_all();
                }
                assert!(st.is_won());
            }
            r => panic!("{r:?}"),
        }
    }
}
