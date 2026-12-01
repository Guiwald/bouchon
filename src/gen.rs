//! Générateur procédural de niveaux, toujours valides et toujours résolubles.
//!
//! Étapes d'une tentative :
//! 1. **Disposition à rebours** ([`layout`]) : on pose les véhicules du dernier à sortir au premier.
//!    Chaque nouveau véhicule (ou garage) doit avoir sa voie de sortie libre de tout ce qui est déjà
//!    posé ; il peut en revanche se poser sur la voie d'un véhicule déjà posé, ce qui crée du
//!    blocage. Le graphe « A bloque B » est donc sans cycle : à tout moment, quel que soit le jeu du
//!    joueur, au moins un véhicule peut sortir. Un garage ne bouge jamais : sa case ne doit se
//!    trouver sur la voie de personne.
//! 2. **Couleurs** équilibrées, les voitures des garages réparties entre les couleurs.
//! 3. **Plan témoin** ([`plan`]) : on simule une partie avec le modèle du solveur et on écrit la
//!    file au fil du plan. Chaque passager écrit monte tout de suite dans un véhicule garé, ce qui
//!    rend le plan rejouable dans le vrai moteur. Le plan garde au plus `hold` véhicules garés à la
//!    fois, va parfois « déterrer » une couleur absente (il gare ses bloqueurs, puis sert d'abord la
//!    couleur déterrée) et entrelace des paquets de couleurs.
//! 4. **Vérification** : le solveur doit trouver une solution, rejouée ensuite dans `GameState`.
//! 5. **Mesure**, sur deux axes réglés séparément :
//!    - la note des joueurs simulés (au hasard et glouton, voir [`target_band`]), qui suit surtout
//!      l'enfouissement des couleurs demandées ;
//!    - le nombre minimal de places nécessaires (voir [`slot_band`]), qui suit surtout
//!      l'entrelacement de la file.
//!
//!    Pour les niveaux normaux et plus durs, on demande aussi qu'un joueur qui anticipe deux coups
//!    gagne presque toujours. Hors cibles, on corrige les réglages et on recommence (au plus
//!    [`ATTEMPTS`] tentatives, dans une limite de travail), puis on assouplit les paramètres, puis
//!    on rend un niveau de secours trivial.
//!
//! **Mécaniques** (chapitre 2 et mode infini) :
//! - **groupes** : des couleurs « groupées » ([`GenParams::grouped`]) ; quand le plan gare un véhicule
//!   d'une telle couleur, il découpe sa capacité en parts de 2 et 3, écrites comme des groupes. Le
//!   plan reste valable (chaque groupe vise le plus ancien véhicule garé de sa couleur qui a de la
//!   place, comme le moteur). On compte les pièges de remplissage le long de la solution
//!   ([`fill_traps`]) : il en faut 1 sur un niveau normal, 2 sur un pic ;
//! - **barrières** ([`GenParams::barriers`]) : posées après le plan, sans toucher ni la disposition
//!   ni la file, sur des cases que le témoin ne traverse qu'après le k-ième départ de leur couleur.
//!   On demande qu'une barrière coupe la voie d'un véhicule libre au départ ([`barred_decoys`]).
//!
//! - **banc** ([`GenParams::bench`], v0.5) : le plan écrit parfois une personne d'une couleur qui n'a
//!   aucun véhicule garé, et l'assoit sur le banc ; elle monte la première dans le prochain véhicule de
//!   sa couleur. Une tentative ne compte que si le banc fait gagner au moins une place sur le par
//!   ([`bench_counts`]) ; si aucune n'y arrive, le niveau sort sans banc.
//!
//! Les mécaniques tirent leurs hasards d'un flux à part : un niveau sans mécanique est exactement
//! celui d'avant leur arrivée.
//!
//! Tout dépend seulement de `(params, seed)` : aucun chronomètre, aucun ordre de table de hachage,
//! aucune fonction mathématique dont le résultat varie selon la plateforme. Les niveaux du mode
//! infini sont identiques en natif et en WASM (vérifié par empreinte).

use crate::logic::{BarrierDef, Dir, GarageDef, Kind, LevelDef, VehicleDef, MAX_BARRIERS, MAX_COLORS};
use crate::rng::Rng;
use crate::skill::Skill;
use crate::solver::{self, bit, bits, Model, Move, Solve, St, NONE};

#[derive(Clone, Debug, PartialEq)]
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
    /// Part de bus parmi les véhicules longs (le reste : des camionnettes), 0..1.
    pub bus_share: f32,
    /// Difficulté affichée, recopiée dans `LevelDef::tier` (0 normal, 1 difficile, 2 très difficile).
    pub tier: u8,
    /// Bande visée pour la part des parties gagnées par l'anticipateur (`lookahead_win`) ; (0, 1) :
    /// aucune contrainte. C'est la vraie mesure de difficulté en Normal et en Difficile : un joueur qui
    /// réfléchit joue au moins aussi bien que l'anticipateur.
    pub look: (f32, f32),
    /// Couleurs groupées : leurs passagers voyagent par 2 ou par 3 (0 : tout le monde seul ; au plus 2).
    pub grouped: u8,
    /// Barrières de couleur à poser (0 à 2).
    pub barriers: u8,
    /// Départs nécessaires pour lever chaque barrière (1 à 3 ; moins si le témoin ne le permet pas).
    pub barrier_k: u8,
    /// Un banc d'une place à côté de la tête de file (v0.5).
    pub bench: bool,
}

/// Mécaniques d'un niveau.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mechanics {
    /// Couleurs groupées (0, 1, ou 2 sur les pics).
    pub grouped: u8,
    /// Barrières (0 à 2) et départs nécessaires pour lever chacune.
    pub barriers: u8,
    pub barrier_k: u8,
    /// Niveau de pratique (chapitres 2 et 3) : plus lâche, avec une marge d'au moins 2 places.
    pub practice: bool,
    /// Le banc (chapitre 3, mode infini).
    pub bench: bool,
}

impl Default for GenParams {
    fn default() -> Self {
        endless_params(1, Skill::Normal)
    }
}

/// Rôle d'un niveau dans la courbe en dents de scie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Normal,
    /// Pic de difficulté (affiché « difficile »).
    Hard,
    /// Gros pic (affiché « très difficile »).
    VeryHard,
    /// Respiration, juste après un pic.
    Breather,
}

/// Courbe d'un niveau de difficulté du joueur : chaque paire va du début (progression 0) à la fin
/// (progression 1) de la rampe.
struct Curve {
    w: (f32, f32),
    h: (f32, f32),
    colors: (f32, f32),
    /// Part des cases occupées.
    density: (f32, f32),
    long: (f32, f32),
    bus_share: f32,
    max_garages: usize,
    garage_cars: (f32, f32),
    tightness: (f32, f32),
    /// Bonus de `tightness` d'un pic, d'un gros pic, et malus d'une respiration.
    boost: (f32, f32, f32),
    /// Plafond de couleurs (hors pics, puis sur les pics).
    max_colors: (usize, usize),
}

fn curve(skill: Skill) -> Curve {
    match skill {
        Skill::Easy => Curve {
            w: (4.0, 6.0),
            h: (5.0, 7.0),
            colors: (2.0, 4.0),
            density: (0.4, 0.5),
            long: (0.05, 0.2),
            bus_share: 0.25,
            max_garages: 1,
            garage_cars: (2.0, 3.0),
            tightness: (0.0, 0.2),
            boost: (0.12, 0.2, 0.1),
            max_colors: (4, 5),
        },
        Skill::Normal => Curve {
            w: (4.0, 7.0),
            h: (5.0, 9.0),
            colors: (2.3, 6.0),
            density: (0.5, 0.7),
            long: (0.1, 0.3),
            bus_share: 0.3,
            max_garages: 2,
            garage_cars: (3.0, 4.0),
            tightness: (0.45, 0.85),
            boost: (0.1, 0.15, 0.2),
            max_colors: (6, 7),
        },
        Skill::Hard => Curve {
            w: (4.0, 7.0),
            h: (6.0, 9.0),
            colors: (3.0, 6.0),
            density: (0.55, 0.75),
            long: (0.15, 0.35),
            bus_share: 0.35,
            max_garages: 2,
            garage_cars: (3.0, 4.0),
            tightness: (0.7, 0.95),
            boost: (0.05, 0.05, 0.15),
            max_colors: (6, 7),
        },
        Skill::Expert => Curve {
            w: (5.0, 7.0),
            h: (6.0, 9.0),
            colors: (3.5, 6.5),
            density: (0.6, 0.75),
            long: (0.2, 0.4),
            bus_share: 0.4,
            max_garages: 2,
            garage_cars: (3.0, 4.0),
            tightness: (0.85, 0.95),
            boost: (0.05, 0.05, 0.1),
            max_colors: (7, 7),
        },
    }
}

fn lerp((a, b): (f32, f32), k: f32) -> f32 {
    a + (b - a) * k
}

/// Paramètres pour une progression `k` ∈ [0, 1], un rôle, et un nombre de garages.
fn shape(skill: Skill, k: f32, role: Role, garages: usize) -> GenParams {
    let c = curve(skill);
    let k = unit(k);
    let peak = matches!(role, Role::Hard | Role::VeryHard);
    let w = (lerp(c.w, k) + 0.5) as i32;
    let h = (lerp(c.h, k) + 0.5) as i32;
    let mut colors = (lerp(c.colors, k) + 0.5) as usize;
    if peak && k >= 0.3 {
        colors += 1;
    }
    if role == Role::Breather {
        colors = colors.saturating_sub(1);
    }
    let colors = colors.clamp(2, if peak { c.max_colors.1 } else { c.max_colors.0 });
    let density = shape_density(skill, k, role);
    let long_ratio = lerp(c.long, k);
    let garages = garages.min(c.max_garages);
    let tightness = lerp(c.tightness, k)
        + match role {
            Role::Normal => 0.0,
            Role::Hard => c.boost.0,
            Role::VeryHard => c.boost.1,
            Role::Breather => -c.boost.2,
        };
    let tier = match role {
        Role::Hard => 1,
        Role::VeryHard => 2,
        _ => 0,
    };
    let tightness = tightness.clamp(0.0, 0.95);
    let mut p = GenParams {
        w,
        h,
        colors,
        vehicles: 0,
        long_ratio,
        garages,
        garage_cars: ((lerp(c.garage_cars, k) + 0.5) as usize).min(4),
        // Expert : une place ouverte de moins, une cadenassée de plus.
        slots: if skill == Skill::Expert { 4 } else { 5 },
        locked: if skill == Skill::Expert { 3 } else { 2 },
        tightness,
        bus_share: c.bus_share,
        tier,
        look: look_band(skill, k, role, tightness),
        grouped: 0,
        barriers: 0,
        barrier_k: 1,
        bench: false,
    };
    set_density(&mut p, density);
    p
}

/// Part des cases occupées visée pour une progression `k` et un rôle (une respiration est moins dense).
fn shape_density(skill: Skill, k: f32, role: Role) -> f32 {
    let density = lerp(curve(skill).density, unit(k));
    if role == Role::Breather {
        density - 0.1
    } else {
        density
    }
}

/// Bande visée pour la part des parties gagnées par l'anticipateur.
///
/// Facile garde l'ancienne règle : au-delà d'une `tightness` de 0,3, l'anticipateur doit gagner au
/// moins 60 % de ses parties. En Normal et en Difficile, la bande descend au fil de la rampe et selon
/// le rôle du niveau. Repère : avec la v0.1, un anticipateur gagnant 90 à 100 % de ses parties donnait
/// des niveaux jugés « très faciles » (Normal) ou « assez faciles » (Difficile) par un joueur humain.
pub fn look_band(skill: Skill, k: f32, role: Role, tightness: f32) -> (f32, f32) {
    let (start, end) = match skill {
        Skill::Easy => return if tightness >= 0.3 { (0.6, 1.0) } else { (0.0, 1.0) },
        Skill::Normal => (0.9, 0.72),
        Skill::Hard => (0.7, 0.45),
        Skill::Expert => (0.5, 0.3),
    };
    let base = lerp((start, end), unit(k));
    let c = base
        + match (skill, role) {
            (_, Role::Normal) => 0.0,
            (Skill::Expert, Role::Hard) => -0.12,
            (Skill::Expert, Role::VeryHard) => -0.18,
            (_, Role::Hard) => -0.15,
            (_, Role::VeryHard) => -0.25,
            (Skill::Hard, Role::Breather) => 0.15,
            (_, Role::Breather) => 0.1,
        };
    // Bande plus étroite en Expert, où les cibles sont basses.
    let half = if skill == Skill::Expert { 0.08 } else { 0.1 };
    ((c - half).max(0.02), (c + half).min(1.0))
}

/// Fixe le nombre de véhicules du parking pour occuper la part `density` des cases. À rappeler après avoir
/// changé la grille, les garages ou la part de véhicules longs.
pub fn set_density(p: &mut GenParams, density: f32) {
    let cells = density * (p.w * p.h) as f32 - (2 * p.garages) as f32;
    let avg_len = 1.0 + p.long_ratio * (1.0 + p.bus_share);
    p.vehicles = (cells / avg_len).max(3.0) as usize;
}

/// Rôle du n-ième niveau : un pic tous les 5 niveaux (gros pic tous les 10, à partir du 20e en
/// Difficile, du 30e sinon, jamais en Facile), une respiration juste après chaque pic.
pub fn role(n: u32, skill: Skill) -> Role {
    let big_from = match skill {
        Skill::Easy => u32::MAX,
        Skill::Normal => 30,
        Skill::Hard => 20,
        Skill::Expert => 10,
    };
    if n % 10 == 0 && n >= big_from {
        Role::VeryHard
    } else if n % 5 == 0 {
        Role::Hard
    } else if n > 5 && n % 5 == 1 {
        Role::Breather
    } else {
        Role::Normal
    }
}

/// Graine du n-ième niveau du mode infini : `generate(&endless_params(n, skill), endless_seed(n, skill))`
/// est ce niveau (dans le lib depuis la v0.6, pour que les tests rejouent les niveaux du jeu).
pub fn endless_seed(n: u32, skill: Skill) -> u64 {
    (0xB0C4_0000 + skill.index() as u64 * 0x1_0000_0000) ^ (n as u64).wrapping_mul(0x9E37_79B9)
}

/// Paramètres du n-ième niveau du mode infini (n commence à 1), pour un niveau de difficulté.
///
/// Rampe lente sur 40 niveaux, en dents de scie (voir [`role`]), avec de l'avance en Normal et en
/// Difficile. La grille plafonne à 7×9 pour
/// rester lisible sur un téléphone (6×7 en Facile) ; en Normal et Difficile, une grille 8×10 moins
/// dense apparaît un niveau sur dix à partir du 45e. Au plus 6 couleurs, 7 sur les pics (5 en Facile).
pub fn endless_params(n: u32, skill: Skill) -> GenParams {
    let n = n.max(1);
    // Le mode infini démarre plus loin sur la rampe en Normal et en Difficile : son niveau 1
    // ressemble au niveau 9 (Normal) ou 16 (Difficile) de la campagne, pas à un tutoriel.
    let k = endless_progress(n, skill);
    let garage_from = match skill {
        Skill::Easy => 12,
        Skill::Normal => 8,
        Skill::Hard => 5,
        Skill::Expert => 3,
    };
    let mech = endless_mechanics(n, skill);
    let others = (mech.grouped > 0) as u8 + (mech.barriers > 0) as u8;
    let garages = if n < garage_from || others == 2 || (mech.bench && (others > 0 || n == endless_mechanics_intro(skill).2)) {
        // Au plus 2 mécaniques par niveau (garages, groupes, barrières, banc) ; le premier banc est seul.
        0
    } else if n % 3 == 1 && k < 0.6 {
        0
    } else {
        1 + (k >= 0.5 && n % 2 == 0) as usize
    };
    let mut p = shape(skill, k, role(n, skill), garages);
    if skill != Skill::Easy && n >= 45 && n % 10 == 5 {
        p.w = 8;
        p.h = 10;
        set_density(&mut p, 0.5);
    }
    set_mechanics(&mut p, skill, mech);
    p
}

/// Forme du n-ième niveau du mode infini, sans aucune mécanique (ni garage, ni groupes, ni barrières, ni banc),
/// et la part de cases occupées qu'elle vise. Le défi du jour (v0.7, [`crate::defi`]) part de là. Les paramètres
/// sont ceux de [`endless_params`] avant les mécaniques et la grande grille des niveaux 45, 55…
pub fn endless_shape(n: u32, skill: Skill) -> (GenParams, f32) {
    let n = n.max(1);
    let (k, r) = (endless_progress(n, skill), role(n, skill));
    (shape(skill, k, r, 0), shape_density(skill, k, r))
}

/// Recopie les mécaniques dans les paramètres. En Facile, un niveau à mécanique demande que
/// l'anticipateur gagne au moins 60 % de ses parties, quelle que soit la `tightness`.
fn set_mechanics(p: &mut GenParams, skill: Skill, mech: Mechanics) {
    p.grouped = mech.grouped;
    p.barriers = mech.barriers;
    p.barrier_k = mech.barrier_k;
    p.bench = mech.bench;
    if skill == Skill::Easy && (mech.grouped > 0 || mech.barriers > 0) {
        p.look = (p.look.0.max(0.6), 1.0);
    }
}

/// Progression (0 à 1) du n-ième niveau du mode infini sur la rampe.
fn endless_progress(n: u32, skill: Skill) -> f32 {
    let head = match skill {
        Skill::Easy => 0,
        Skill::Normal => 5,
        Skill::Hard => 12,
        Skill::Expert => 20,
    };
    (n.max(1) - 1 + head).min(40) as f32 / 40.0
}

/// Seuils du mode infini : les groupes apparaissent à partir de ce niveau, puis les barrières, puis le
/// banc (v0.5).
pub fn endless_mechanics_from(skill: Skill) -> (u32, u32, u32) {
    match skill {
        Skill::Easy => (15, 25, 35),
        Skill::Expert => (1, 5, 10),
        _ => (10, 20, 30),
    }
}

/// Premier niveau du mode infini à présenter une mécanique, seule : le seuil, ou le niveau suivant si
/// le seuil est un pic.
fn endless_intro(from: u32, skill: Skill) -> u32 {
    if matches!(role(from, skill), Role::Hard | Role::VeryHard) {
        from + 1
    } else {
        from
    }
}

/// Premiers niveaux du mode infini avec des groupes, puis avec des barrières, puis avec le banc (chacun
/// seul).
pub fn endless_mechanics_intro(skill: Skill) -> (u32, u32, u32) {
    let (g, b, c) = endless_mechanics_from(skill);
    (endless_intro(g, skill), endless_intro(b, skill), endless_intro(c, skill))
}

/// Mécaniques du n-ième niveau du mode infini, choisies par `(n, skill)` seulement :
/// - groupes un niveau sur deux à partir de leur premier niveau ([`endless_mechanics_intro`]), une
///   couleur groupée, deux sur les pics ;
/// - barrières après leur premier niveau, sur les niveaux sans groupes et sur les pics (une barrière,
///   deux sur les gros pics) ; `k` vaut 1, puis 2 en fin de rampe (Expert : +1 sur les gros pics ;
///   Facile : toujours 1) ;
/// - le premier niveau de chaque mécanique la présente seule ;
/// - le banc (v0.5) un niveau sur trois après son premier niveau ; un niveau à banc garde au plus une
///   autre mécanique (les groupes plutôt que les barrières), sans garage. Les niveaux sans banc sont
///   ceux de la v0.4.2.
pub fn endless_mechanics(n: u32, skill: Skill) -> Mechanics {
    let n = n.max(1);
    let (gi, bi, ci) = endless_mechanics_intro(skill);
    let r = role(n, skill);
    let peak = matches!(r, Role::Hard | Role::VeryHard);
    let late = endless_progress(n, skill) >= 0.75;
    let barrier_k = match skill {
        Skill::Easy => 1,
        Skill::Expert => 1 + late as u8 + (r == Role::VeryHard) as u8,
        _ => 1 + late as u8,
    };
    let none = Mechanics { grouped: 0, barriers: 0, barrier_k, practice: false, bench: false };
    if n == ci {
        return Mechanics { bench: true, ..none };
    }
    let bench = n > ci && (n - ci) % 3 == 0;
    if n == bi {
        return Mechanics { barriers: 1, barrier_k: 1, ..none };
    }
    if n == gi {
        return Mechanics { grouped: 1, ..none };
    }
    let groups = n >= gi && (n - gi) % 2 == 0;
    let barriers = n > bi && (!groups || peak) && !(bench && groups);
    Mechanics {
        grouped: if groups { 1 + peak as u8 } else { 0 },
        barriers: if barriers { 1 + (r == Role::VeryHard) as u8 } else { 0 },
        bench,
        ..none
    }
}

/// Paramètres du n-ième niveau de la campagne, utilisés par `examples/genlevels.rs`. Même ordre
/// d'apparition des mécaniques dans les trois niveaux de difficulté : véhicules longs au niveau 6 (bus
/// au 13), places verrouillées au 8 (5 ouvertes et 2 verrouillées ; 4 ouvertes avant), garages au 11 (au
/// plus 4 voitures par garage). Les niveaux 1 à 3 (v0.4.1 ; avant, les tutoriels) ouvrent la campagne :
/// ceux du niveau 4, en plus petit et plus facile (voir [`opener_params`]).
pub fn campaign_params(n: u32, skill: Skill) -> GenParams {
    if n > 60 {
        return chapter3_params(n, skill);
    }
    if n > 40 {
        return chapter2_params(n, skill);
    }
    if n < 4 {
        return opener_params(n.max(1), skill);
    }
    let k = (n - 4).min(36) as f32 / 36.0;
    let garages = if n < 11 || (n > 11 && n % 3 == 0) {
        0
    } else {
        1 + (k >= 0.5 && n % 2 == 0) as usize
    };
    let mut p = shape(skill, k, role(n, skill), garages);
    if n < 8 {
        p.slots = 4;
        p.locked = 0;
    }
    if n < 6 {
        p.long_ratio = 0.0;
    }
    if n < 13 {
        p.bus_share = 0.0;
    }
    if n == 11 {
        p.garage_cars = 2;
    }
    p.garage_cars = p.garage_cars.min(4);
    let density = match role(n, skill) {
        Role::Breather => lerp(curve(skill).density, k) - 0.1,
        _ => lerp(curve(skill).density, k),
    };
    set_density(&mut p, density);
    p
}

/// Niveaux 1 à 3 de la campagne : la grille du niveau 4, avec moins de véhicules (55, 70 puis 85 %), au
/// plus 2, 3 puis 4 couleurs, et plus de marge sur les places.
fn opener_params(n: u32, skill: Skill) -> GenParams {
    let mut p = campaign_params(4, skill);
    let k = (n - 1) as usize;
    p.vehicles = ((p.vehicles as f32 * [0.55, 0.7, 0.85][k]).round() as usize).max(3);
    p.colors = p.colors.min(2 + k).max(2);
    p.tightness = (p.tightness - 0.2 + 0.05 * k as f32).max(0.0);
    if p.look.1 < 1.0 {
        p.look = ((p.look.0 + 0.25 - 0.05 * k as f32).min(0.9), (p.look.1 + 0.25).min(0.99));
    }
    p
}

/// Mécaniques du n-ième niveau du chapitre 2 (niveaux 41 à 60 de la campagne). Les niveaux 41
/// (groupes) et 46 (barrières) sont faits main ; ensuite :
///
/// | Niveaux | Contenu |
/// |---|---|
/// | 42–44 | pratique : une couleur groupée, une marge d'au moins 2 places |
/// | 45 | pic : deux couleurs groupées |
/// | 47–49 | pratique : une barrière, k = 1 |
/// | 50 | gros pic (pic en Facile) : groupes et barrière |
/// | 51–59 | jeu libre, pic au 55 : au plus 2 mécaniques (garages compris) |
/// | 60 | gros pic (pic en Facile) : les deux, k = 2 |
///
/// En Expert, une seule pratique par mécanique (42 et 47), puis des mélanges dès le 48.
pub fn chapter2_mechanics(n: u32, skill: Skill) -> Mechanics {
    let m = |grouped, barriers, barrier_k, practice| Mechanics { grouped, barriers, barrier_k, practice, bench: false };
    let expert = skill == Skill::Expert;
    match n {
        41 | 42 => m(1, 0, 1, true),
        43 | 44 => m(1, 0, 1, !expert),
        45 => m(2, 0, 1, false),
        46 | 47 => m(0, 1, 1, true),
        48 if expert => m(1, 1, 1, false),
        49 if expert => m(1, 1, 2, false),
        48 | 49 => m(0, 1, 1, true),
        50 => m(2, 1, 1 + expert as u8, false),
        51 | 53 => m(1, 0, 1, false),
        52 => m(0, 1, 1 + expert as u8, false),
        54 => m(0, 1, 2 + expert as u8, false),
        55 => m(2, 1, 1, false),
        56 => m(0, 1, 1, false),
        57 => m(1, 1, 1, false),
        58 if expert => m(1, 1, 2, false),
        58 => m(1, 0, 1, false),
        59 => m(1, 1, 2, false),
        60 => m(2, 1, 2, false),
        _ => Mechanics::default(),
    }
}

/// Paramètres du chapitre 2 (niveaux 42 à 60) : progression de 0,6 à 1,0, mêmes dents de scie,
/// mécaniques de [`chapter2_mechanics`]. Un niveau de pratique est taillé comme une respiration,
/// avec une `tightness` assez basse pour laisser 2 places de marge, et sans garage.
fn chapter2_params(n: u32, skill: Skill) -> GenParams {
    let n = n.clamp(41, 60);
    let k = 0.6 + 0.4 * (n - 41) as f32 / 19.0;
    let mech = chapter2_mechanics(n, skill);
    let r = role(n, skill);
    let shape_role = if mech.practice { Role::Breather } else { r };
    let garages = if mech.practice || (mech.grouped > 0 && mech.barriers > 0) || n % 3 == 0 {
        0
    } else {
        1 + (n % 2 == 0) as usize
    };
    let mut p = shape(skill, k, shape_role, garages);
    p.tier = match r {
        Role::Hard => 1,
        Role::VeryHard => 2,
        _ => 0,
    };
    if mech.practice {
        p.tightness = p.tightness.min(if p.slots >= 5 { 0.45 } else { 0.2 });
        p.look = (0.0, 1.0);
    }
    set_mechanics(&mut p, skill, mech);
    p.garage_cars = p.garage_cars.min(4);
    let density = match shape_role {
        Role::Breather => lerp(curve(skill).density, k) - 0.1,
        _ => lerp(curve(skill).density, k),
    };
    set_density(&mut p, density);
    p
}

/// Mécaniques du n-ième niveau du chapitre 3 (niveaux 61 à 80) : le banc partout, avec au plus une
/// autre mécanique, garages compris (spécification : `docs/idees/banc.md`, §5). Le niveau 61 est fait
/// main.
///
/// | Niveaux | Contenu |
/// |---|---|
/// | 62–64 | pratique : le banc seul, une marge d'au moins 2 places (Expert : 62 seulement) |
/// | 65, 66, 71, 76 | le banc (garages permis) |
/// | 67, 69, 72, 74, 78 | banc et une couleur groupée |
/// | 70, 75 | banc et deux couleurs groupées |
/// | 68, 73, 77 | banc et une barrière (k = 1 ; Expert, 73 et 77 : k = 2) |
/// | 79, 80 | banc et une barrière, k = 2 (Expert, 80 : k = 3) |
pub fn chapter3_mechanics(n: u32, skill: Skill) -> Mechanics {
    let m = |grouped, barriers, barrier_k, practice| Mechanics { grouped, barriers, barrier_k, practice, bench: true };
    let expert = skill == Skill::Expert;
    match n {
        61 | 62 => m(0, 0, 1, true),
        63 | 64 => m(0, 0, 1, !expert),
        67 | 69 | 72 | 74 | 78 => m(1, 0, 1, false),
        70 | 75 => m(2, 0, 1, false),
        68 => m(0, 1, 1, false),
        73 | 77 => m(0, 1, 1 + expert as u8, false),
        79 => m(0, 1, 2, false),
        80 => m(0, 1, 2 + expert as u8, false),
        61..=80 => m(0, 0, 1, false),
        _ => Mechanics::default(),
    }
}

/// Paramètres du chapitre 3 (niveaux 62 à 80) : progression de 0,7 à 1,0, mêmes dents de scie,
/// mécaniques de [`chapter3_mechanics`]. Comme au chapitre 2, un niveau de pratique est taillé comme une
/// respiration, et un niveau qui a une mécanique en plus du banc n'a pas de garage.
fn chapter3_params(n: u32, skill: Skill) -> GenParams {
    let n = n.clamp(61, 80);
    let k = 0.7 + 0.3 * (n - 61) as f32 / 19.0;
    let mech = chapter3_mechanics(n, skill);
    let r = role(n, skill);
    let shape_role = if mech.practice { Role::Breather } else { r };
    let garages = if mech.practice || mech.grouped > 0 || mech.barriers > 0 || n % 3 == 0 {
        0
    } else {
        1 + (n % 2 == 0) as usize
    };
    let mut p = shape(skill, k, shape_role, garages);
    p.tier = match r {
        Role::Hard => 1,
        Role::VeryHard => 2,
        _ => 0,
    };
    if mech.practice {
        p.tightness = p.tightness.min(if p.slots >= 5 { 0.45 } else { 0.2 });
        p.look = (0.0, 1.0);
    }
    set_mechanics(&mut p, skill, mech);
    p.garage_cars = p.garage_cars.min(4);
    let density = match shape_role {
        Role::Breather => lerp(curve(skill).density, k) - 0.1,
        _ => lerp(curve(skill).density, k),
    };
    set_density(&mut p, density);
    p
}

/// Nombre de tentatives par jeu de paramètres (avant assouplissement).
pub const ATTEMPTS: u32 = 12;
/// Budget du solveur pour accepter une tentative.
const SOLVE_BUDGET: usize = 20_000;
/// Parties simulées par joueur (au hasard, glouton) pour mesurer une tentative.
const PLAYOUTS: usize = 32;
/// Parties de l'anticipateur (plus coûteuses), seulement pour les tentatives prometteuses.
const LOOK_PLAYOUTS: usize = 8;
/// Idem quand la bande visée a un plafond (Normal, Difficile).
const LOOK_PLAYOUTS_BAND: usize = 12;
/// Budget du solveur pour chaque mesure de marge (avec moins de places).
const MARGIN_BUDGET: usize = 6_000;
/// Travail total permis pour un jeu de paramètres (nœuds du solveur, plus une estimation pour les
/// parties simulées). Au-delà, on garde la meilleure tentative : borne le pire cas, sans chronomètre.
const WORK_BUDGET: usize = 60_000;

/// Génère un niveau valide et résoluble (prouvé par le solveur et rejoué dans le moteur), proche de
/// la difficulté visée. Déterministe pour un couple `(p, seed)`.
pub fn generate(p: &GenParams, seed: u64) -> LevelDef {
    generate_info(p, seed).0
}

/// Comment s'est passée une génération (pour les tests et l'outil de campagne).
#[derive(Clone, Debug, PartialEq)]
pub struct GenInfo {
    /// 0 : paramètres demandés ; 1 et 2 : paramètres assouplis ; 3 : niveau de secours.
    pub stage: u8,
    /// Tentatives utilisées à la dernière étape.
    pub attempts: u32,
    /// Écart aux cibles de difficulté (0 = toutes atteintes).
    pub penalty: f32,
}

/// Comme [`generate`], avec le compte rendu de la génération.
pub fn generate_info(p: &GenParams, seed: u64) -> (LevelDef, GenInfo) {
    let base = sanitize(p);
    for stage in 0..3u64 {
        let ps = relax(&base, stage);
        if let Some((mut level, attempts, penalty)) = generate_with(&ps, mix(seed, stage)) {
            level.par = compute_par(&level, PAR_BUDGET);
            // Un banc qui ne fait gagner aucune place ne sert à rien : le niveau sort sans banc.
            if level.bench && solved_without_bench(&level, level.par as usize, PAR_BUDGET, &mut 0) {
                level.bench = false;
                level.par = compute_par(&level, PAR_BUDGET);
            }
            return (level, GenInfo { stage: stage as u8, attempts, penalty });
        }
    }
    let mut level = fallback(&base);
    level.par = compute_par(&level, PAR_BUDGET);
    (level, GenInfo { stage: 3, attempts: 0, penalty: f32::INFINITY })
}

/// « Par » d'un niveau : le plus petit nombre de places occupées en même temps qui suffit pour
/// gagner, d'après le solveur (borne haute quand le budget ne permet pas de conclure).
pub fn compute_par(level: &LevelDef, budget: usize) -> u8 {
    let Some((m, s)) = Model::from_level(level) else { return level.slots };
    let Solve::Solved(path) = m.solve(&s, m.open, budget).0 else { return level.slots };
    par_from(&m, &s, &path, budget, &mut 0) as u8
}

/// Par à partir d'une solution : on essaie avec de moins en moins de places, à partir du pic de la
/// solution. Ajoute les nœuds explorés à `work`.
fn par_from(m: &Model, s: &St, path: &[Move], budget: usize, work: &mut usize) -> usize {
    let mut best = (m.occupancy(s, path).0 as usize).clamp(1, m.open);
    while best > 1 {
        let (r, nodes) = m.solve(s, best - 1, budget);
        *work += nodes;
        match r {
            Solve::Solved(p) => best = (m.occupancy(s, &p).0 as usize).clamp(1, best - 1),
            _ => break,
        }
    }
    best
}

/// Le niveau, sans son banc, se gagne-t-il avec `slots` places ? Un budget épuisé compte comme non.
fn solved_without_bench(level: &LevelDef, slots: usize, budget: usize, work: &mut usize) -> bool {
    let Some((m, s)) = Model::from_level(&LevelDef { bench: false, ..level.clone() }) else { return false };
    let (r, nodes) = m.solve(&s, slots.max(1), budget);
    *work += nodes;
    matches!(r, Solve::Solved(_))
}

/// Le banc compte-t-il ? Vrai si, sans banc, le niveau ne se gagne pas avec le par du niveau avec banc
/// (calculés avec `budget` nœuds par recherche ; un budget épuisé compte comme un échec).
pub fn bench_counts(level: &LevelDef, budget: usize) -> bool {
    level.bench && !solved_without_bench(level, compute_par(level, budget) as usize, budget, &mut 0)
}

/// Pars d'un niveau avec et sans son banc : le second va jusqu'à [`solver::MAX_SLOTS`] places (`None` :
/// pas de solution trouvée, même avec toutes ces places).
pub fn bench_pars(level: &LevelDef, budget: usize) -> (u8, Option<u8>) {
    let with = compute_par(level, budget);
    let wide = LevelDef { bench: false, slots: solver::MAX_SLOTS as u8, locked: 0, ..level.clone() };
    let without = match Model::from_level(&wide).map(|(m, s)| (m.solve(&s, m.open, budget).0, m, s)) {
        Some((Solve::Solved(p), m, s)) => Some(par_from(&m, &s, &p, budget, &mut 0) as u8),
        _ => None,
    };
    (with, without)
}

/// Budget du solveur pour le par d'un niveau du mode infini.
const PAR_BUDGET: usize = 6_000;

/// Bande de note visée pour une `tightness` donnée (voir [`solver::Difficulty::score`]).
pub fn target_band(tightness: f32) -> (f32, f32) {
    let c = 0.05 + 0.8 * unit(tightness);
    // Très serré : le glouton peut ne jamais gagner, la note monte alors à 1 sans être hors cible.
    (c - 0.12, if tightness >= 0.7 { 1.0 } else { c + 0.12 })
}

/// Bande visée pour le nombre minimal de places nécessaires (`min_slots`), sur `open` places
/// ouvertes : marge de 3 ou 4 places pour un niveau très facile, 2 ou 3 en début de jeu, 1 ou 2 au
/// milieu (pic d'occupation de 3 ou 4 sur 5), 0 ou 1 pour un pic de difficulté.
pub fn slot_band(tightness: f32, open: usize) -> (usize, usize) {
    if open <= 2 {
        return (1, open.max(1));
    }
    let lo = (1.5 + unit(tightness) * (open - 2) as f32) as usize;
    (lo.clamp(1, open), (lo + 1).min(open))
}

/// Réglages courants pendant les tentatives, corrigés après chaque mesure.
struct Ctl {
    /// Réglage de l'enfouissement (déterrages, blocages) : suit la note des joueurs simulés.
    t: f32,
    step: f32,
    /// Véhicules ouverts à la fois dans le plan : suit le nombre minimal de places.
    hold: usize,
    /// Travail déjà dépensé (voir [`WORK_BUDGET`]).
    work: usize,
}

/// Meilleure tentative pour ces paramètres, ou `None` si aucune n'a été prouvée résoluble.
fn generate_with(p: &GenParams, seed: u64) -> Option<(LevelDef, u32, f32)> {
    let open = p.slots as usize;
    let (_, shi) = slot_band(p.tightness, open);
    let mut ctl = Ctl { t: p.tightness, step: 0.18, hold: shi, work: 0 };
    let mut best: Option<(f32, LevelDef)> = None;
    let mut used = 0;
    for a in 0..ATTEMPTS {
        if ctl.work > WORK_BUDGET && best.is_some() {
            break;
        }
        used = a + 1;
        let sub = mix(seed, 100 + a as u64);
        let knobs = Knobs::new(ctl.t, p.tightness, ctl.hold, p.bench);
        let Some(level) = build(p, &knobs, sub) else { continue };
        let Some(penalty) = evaluate(&level, p, best.as_ref().map(|b| b.0), sub, &mut ctl) else {
            continue;
        };
        if best.as_ref().is_none_or(|b| penalty < b.0) {
            let done = penalty <= 0.0;
            best = Some((penalty, level));
            if done {
                break;
            }
        }
    }
    best.map(|(penalty, level)| (level, used, penalty))
}

/// Vérifie et mesure une tentative ; corrige au passage les réglages. Renvoie la pénalité
/// (0 = dans toutes les cibles) ou `None` si la tentative est rejetée.
fn evaluate(level: &LevelDef, p: &GenParams, best: Option<f32>, seed: u64, ctl: &mut Ctl) -> Option<f32> {
    if level.validate().is_err() {
        return None;
    }
    let (m, s) = Model::from_level(level)?;
    let (res, nodes) = m.solve(&s, m.open, SOLVE_BUDGET);
    ctl.work += nodes + 2 * PLAYOUTS * m.n / 8;
    let Solve::Solved(path) = res else {
        // Trop dur à prouver : on desserre.
        ctl.t = (ctl.t - ctl.step).max(0.0);
        ctl.hold = ctl.hold.saturating_sub(1).max(1);
        return None;
    };
    if !solver::replay(level, &path) {
        return None;
    }
    // 1. Joueurs simulés : la note doit tomber dans la bande visée.
    let (lo, hi) = target_band(p.tightness);
    let mut rng = Rng::new(seed ^ 0xA5A5_5A5A_DEAD_BEEF);
    let (rw, gw) = m.playouts(&s, PLAYOUTS, &mut rng);
    let n = PLAYOUTS as f32;
    let sc = solver::score(rw as f32 / n, gw as f32 / n);
    let mut penalty = if sc < lo {
        ctl.t = (ctl.t + ctl.step).min(1.0);
        ctl.step *= 0.8;
        lo - sc
    } else if sc > hi {
        ctl.t = (ctl.t - ctl.step).max(0.0);
        ctl.step *= 0.8;
        sc - hi
    } else {
        0.0
    };
    // 2. Pression sur les places : le nombre minimal de places nécessaires doit tomber dans sa bande.
    let (slo, shi) = slot_band(p.tightness, m.open);
    let (peak, _) = m.occupancy(&s, &path);
    let mut solves = |open: usize| {
        let (r, nodes) = m.solve(&s, open, MARGIN_BUDGET);
        ctl.work += nodes;
        matches!(r, Solve::Solved(_))
    };
    let too_loose = slo >= 2 && solves(slo - 1);
    let too_tight = !too_loose && peak as usize > shi && !solves(shi);
    if too_loose {
        ctl.hold = (ctl.hold + 1).min(m.open);
        penalty += 0.15;
    } else if too_tight {
        ctl.hold = ctl.hold.saturating_sub(1).max(1);
        penalty += 0.15;
    }
    // Les mécaniques doivent compter : des pièges de remplissage le long de la solution (groupes), une
    // barrière qui barre un véhicule libre au départ (barrières).
    let grouped = grouped_mask(level);
    if grouped != 0 {
        let traps = traps_along(&m, &s, &path, grouped);
        ctl.work += 8 * path.len();
        let need = if p.tier > 0 { 2 } else { 1 };
        if traps < need {
            penalty += 0.1 * (need - traps) as f32;
        }
    }
    if !level.barriers.is_empty() && decoys(&m, &s) == 0 {
        penalty += 0.1;
    }
    // Le banc doit faire gagner au moins une place sur le par : sans lui, le niveau ne se gagne pas avec
    // le par du niveau avec banc.
    if level.bench {
        let par = par_from(&m, &s, &path, MARGIN_BUDGET, &mut ctl.work);
        if solved_without_bench(level, par, MARGIN_BUDGET, &mut ctl.work) {
            penalty += 1.0;
        }
    }
    // 3. L'anticipateur doit gagner une part de ses parties dans la bande visée (mesurée seulement si
    //    la tentative peut devenir la meilleure). Trop facile : on serre ; trop dur : la pénalité suffit.
    let (llo, lhi) = p.look;
    if llo > 0.0 || lhi < 1.0 {
        if penalty < 0.1 && best.is_none_or(|b| penalty < b) {
            // Plus de parties quand la bande a aussi un plafond (Normal, Difficile) : la mesure est fine.
            let n = if lhi < 1.0 { LOOK_PLAYOUTS_BAND } else { LOOK_PLAYOUTS };
            let lw = m.lookahead_playouts(&s, n, solver::LOOKAHEAD_DEPTH, &mut rng) as f32 / n as f32;
            ctl.work += n * m.n * 8;
            if lw < llo {
                penalty += 0.5 * (llo - lw);
            } else if lw > lhi {
                penalty += 0.5 * (lw - lhi);
                ctl.t = (ctl.t + ctl.step).min(1.0);
                ctl.hold = (ctl.hold + 1).min(m.open);
            }
        } else {
            penalty += 0.05;
        }
    }
    Some(penalty)
}

// ---------------------------------------------------------------------------------------------------
// Boutons de réglage
// ---------------------------------------------------------------------------------------------------

/// Boutons internes du générateur.
#[derive(Clone, Debug)]
struct Knobs {
    /// Véhicules « ouverts » en même temps dans le plan témoin : la file entrelace leurs couleurs,
    /// ce qui oblige le joueur à les garder garés ensemble. Les déterrages restent dans cette limite.
    hold: usize,
    /// Probabilité d'aller déterrer une couleur absente.
    p_dig: f32,
    /// Probabilité de servir tout de suite (et en entier) un véhicule qu'on vient de garer.
    p_emit: f32,
    /// Probabilité de couper un véhicule en plusieurs paquets (sinon il est servi d'un bloc).
    p_split: f32,
    /// Taille maximale d'un paquet coupé.
    chunk_max: usize,
    /// Poids donné, lors de la pose, aux positions qui bloquent des véhicules déjà posés.
    block_bias: u32,
    /// Probabilité, à chaque pas du plan, d'asseoir quelqu'un sur le banc (0 sans banc).
    p_bench: f32,
}

impl Knobs {
    /// `t_dig` règle l'enfouissement, `t_queue` le découpage de la file, `hold` l'entrelacement ;
    /// `bench` : le niveau a un banc.
    fn new(t_dig: f32, t_queue: f32, hold: usize, bench: bool) -> Knobs {
        let (td, tq) = (unit(t_dig), unit(t_queue));
        Knobs {
            hold: hold.max(1),
            p_dig: 0.1 + 0.8 * td,
            p_emit: 0.8 - 0.7 * tq,
            p_split: 0.3 + 0.6 * tq,
            chunk_max: (6.0 - 3.0 * tq) as usize,
            block_bias: 1 + (6.0 * td) as u32,
            p_bench: if bench { 0.15 + 0.25 * tq } else { 0.0 },
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Construction d'une tentative
// ---------------------------------------------------------------------------------------------------

fn build(p: &GenParams, k: &Knobs, seed: u64) -> Option<LevelDef> {
    let mut rng = Rng::new(seed);
    let (mut vehicles, mut garages) = layout(p, k, &mut rng);
    let total = vehicles.len() + garages.iter().map(|g| g.cars.len()).sum::<usize>();
    if total == 0 {
        return None;
    }
    let colors = p.colors.clamp(1, total);
    // Couleurs équilibrées. Les voitures des garages d'abord, en tournant sur les couleurs, pour ne
    // pas cacher toute une couleur au fond d'un garage.
    let mut left = vec![total / colors; colors];
    for c in left.iter_mut().take(total % colors) {
        *c += 1;
    }
    rng.shuffle(&mut left);
    let mut order: Vec<usize> = (0..colors).collect();
    rng.shuffle(&mut order);
    let mut turn = 0;
    for g in &mut garages {
        for car in &mut g.cars {
            let mut c = order[turn % colors];
            while left[c] == 0 {
                turn += 1;
                c = order[turn % colors];
            }
            left[c] -= 1;
            *car = c as u8;
            turn += 1;
        }
    }
    let mut rest: Vec<u8> = Vec::with_capacity(vehicles.len());
    for (c, &n) in left.iter().enumerate() {
        rest.extend(std::iter::repeat(c as u8).take(n));
    }
    rng.shuffle(&mut rest);
    for (v, c) in vehicles.iter_mut().zip(rest) {
        v.color = c;
    }
    let mut level = LevelDef { w: p.w, h: p.h, vehicles, garages, slots: p.slots, locked: p.locked, queue: vec![], tier: p.tier, par: 0, groups: vec![], barriers: vec![], bench: p.bench };
    // Les mécaniques tirent leurs hasards d'un flux à part : sans elles, rien ne change.
    let mut mrng = Rng::new(mix(seed, 0x6D65_6361));
    let grouped = if p.grouped > 0 { choose_grouped(&mut level, p.grouped as usize, colors, &mut mrng)? } else { 0 };
    let w = plan(&level, k, grouped, &mut rng, &mut mrng)?;
    level.queue = w.queue;
    level.groups = w.groups;
    if p.barriers > 0 {
        level.barriers = place_barriers(&level, &w.moves, p.barriers, p.barrier_k, &mut mrng)?;
    }
    Some(level)
}

/// Types de véhicules d'une couleur (bit 0 voiture, 1 camionnette, 2 bus), garages compris.
fn kinds_of(level: &LevelDef, c: u8) -> u8 {
    let mut k = 0u8;
    for v in level.vehicles.iter().filter(|v| v.color == c) {
        k |= 1 << v.kind;
    }
    if level.garages.iter().any(|g| g.cars.contains(&c)) {
        k |= 1;
    }
    k
}

/// Choisit `want` couleurs groupées, parmi celles qui ont au moins deux véhicules de capacités
/// différentes (sinon aucun piège n'est possible). Au besoin, échange la couleur de deux véhicules du
/// parking, ce qui garde le nombre de véhicules de chaque couleur. Renvoie le masque des couleurs.
fn choose_grouped(level: &mut LevelDef, want: usize, colors: usize, rng: &mut Rng) -> Option<u16> {
    let mut mask = 0u16;
    for _ in 0..want {
        let cands: Vec<u8> = (0..colors as u8).filter(|&c| mask & (1 << c) == 0 && kinds_of(level, c).count_ones() >= 2).collect();
        if !cands.is_empty() {
            mask |= 1 << *rng.pick(&cands);
            continue;
        }
        // Échange : un véhicule w de la couleur c contre un véhicule u d'un autre type.
        let mut order: Vec<u8> = (0..colors as u8).filter(|&c| mask & (1 << c) == 0).collect();
        rng.shuffle(&mut order);
        let mut done = false;
        'colors: for c in order {
            let own: Vec<usize> = (0..level.vehicles.len()).filter(|&i| level.vehicles[i].color == c).collect();
            for &wi in &own {
                let mut rest = 0u8;
                for &o in own.iter().filter(|&&o| o != wi) {
                    rest |= 1 << level.vehicles[o].kind;
                }
                if level.garages.iter().any(|g| g.cars.contains(&c)) {
                    rest |= 1;
                }
                if rest == 0 {
                    continue;
                }
                let us: Vec<usize> = (0..level.vehicles.len())
                    .filter(|&u| {
                        let d = level.vehicles[u].color;
                        d != c && mask & (1 << d) == 0 && (rest | 1 << level.vehicles[u].kind).count_ones() >= 2
                    })
                    .collect();
                if !us.is_empty() {
                    let u = *rng.pick(&us);
                    let d = level.vehicles[u].color;
                    level.vehicles[u].color = c;
                    level.vehicles[wi].color = d;
                    mask |= 1 << c;
                    done = true;
                    break 'colors;
                }
            }
        }
        if !done {
            return None;
        }
    }
    Some(mask)
}

/// Couleurs groupées d'un niveau (masque) : celles qui ont un groupe de plus d'une personne.
pub fn grouped_mask(level: &LevelDef) -> u16 {
    let mut mask = 0u16;
    let mut i = 0;
    for g in level.group_sizes() {
        if g > 1 {
            mask |= 1 << (level.queue[i] & 15);
        }
        i += g as usize;
    }
    mask
}

/// Découpe la capacité d'un véhicule d'une couleur groupée en parts de 2 et 3, à dépiler par la fin.
/// Les véhicules longs prennent presque toujours des 3 en tête : sans 3, aucun siège ne se perd
/// (toutes les capacités sont paires) et il n'y a pas de piège.
fn split(cap: u8, rng: &mut Rng) -> Vec<u8> {
    let mut parts = match cap {
        4 => vec![2, 2],
        6 if rng.chance(0.85) => vec![3, 3],
        10 if rng.chance(0.9) => {
            let orders = [[3, 3, 2, 2], [3, 2, 3, 2], [3, 2, 2, 3]];
            rng.pick(&orders).to_vec()
        }
        c => vec![2; c as usize / 2],
    };
    parts.reverse();
    parts
}



/// Disposition à rebours. Renvoie les véhicules (couleur 0) et les garages (voitures de couleur 0).
fn layout(p: &GenParams, k: &Knobs, rng: &mut Rng) -> (Vec<VehicleDef>, Vec<GarageDef>) {
    let (w, h) = (p.w, p.h);
    let nc = (w * h) as usize;
    let inb = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h;
    // Masques précalculés : voie de sortie depuis chaque case et chaque direction, et cases
    // occupées par chaque gabarit (0 si le véhicule dépasse de la grille).
    let mut lane_m = vec![0u128; nc * 4];
    let mut cells_m = vec![[0u128; 3]; nc * 4];
    for c in 0..nc {
        let (x, y) = ((c as i32) % w, (c as i32) / w);
        for d in 0..4u8 {
            let (dx, dy) = Dir::from_u8(d).delta();
            let (mut lx, mut ly) = (x + dx, y + dy);
            while inb(lx, ly) {
                lane_m[c * 4 + d as usize] |= bit((ly * w + lx) as usize);
                lx += dx;
                ly += dy;
            }
            for kind in 0..3 {
                let mut m = 0u128;
                let mut ok = true;
                for i in 0..=kind as i32 {
                    let (cx, cy) = (x - dx * i, y - dy * i);
                    if inb(cx, cy) {
                        m |= bit((cy * w + cx) as usize);
                    } else {
                        ok = false;
                    }
                }
                cells_m[c * 4 + d as usize][kind] = if ok { m } else { 0 };
            }
        }
    }
    // Entités à poser, du dernier à sortir au premier : 0 voiture, 1 camionnette, 2 bus, 3 garage.
    let mut ents: Vec<u8> = Vec::with_capacity(p.vehicles + p.garages);
    for _ in 0..p.vehicles {
        ents.push(if rng.chance(p.long_ratio) {
            if rng.chance(p.bus_share) {
                2
            } else {
                1
            }
        } else {
            0
        });
    }
    ents.extend(std::iter::repeat(3).take(p.garages));
    rng.shuffle(&mut ents);

    let mut occ = 0u128; // cases prises (véhicules, garages et cases de sortie des garages)
    let mut lanes = 0u128; // union des voies déjà posées (une case de garage n'a pas le droit d'y être)
    let mut cover = vec![0u32; nc]; // nombre de voies déjà posées qui passent sur chaque case
    let mut vehicles = Vec::new();
    let mut garages = Vec::new();
    let mut cand: Vec<(u32, usize, u8)> = Vec::with_capacity(nc * 4);
    for e in ents {
        let tries: &[u8] = match e {
            3 => &[3],
            2 => &[2, 1, 0],
            1 => &[1, 0],
            _ => &[0],
        };
        for &kind in tries {
            cand.clear();
            let mut total = 0u32;
            for c in 0..nc {
                for d in 0..4u8 {
                    let i = c * 4 + d as usize;
                    let (weight_cells, ok) = if kind == 3 {
                        let (dx, dy) = Dir::from_u8(d).delta();
                        let (fx, fy) = ((c as i32) % w + dx, (c as i32) / w + dy);
                        if !inb(fx, fy) {
                            continue;
                        }
                        let f = (fy * w + fx) as usize;
                        let gm = bit(c) | bit(f);
                        (bit(f), gm & occ == 0 && bit(c) & lanes == 0 && lane_m[f * 4 + d as usize] & occ == 0)
                    } else {
                        let cm = cells_m[i][kind as usize];
                        (cm, cm != 0 && cm & occ == 0 && lane_m[i] & occ == 0)
                    };
                    if !ok {
                        continue;
                    }
                    let blocking: u32 = bits(weight_cells).map(|x| cover[x]).sum();
                    let weight = 4 + k.block_bias * blocking.min(6);
                    total += weight;
                    cand.push((weight, c, d));
                }
            }
            if cand.is_empty() {
                continue;
            }
            let mut r = rng.below(total as usize) as u32;
            let Some(&(_, c, d)) = cand.iter().find(|&&(wt, _, _)| {
                if r < wt {
                    true
                } else {
                    r -= wt;
                    false
                }
            }) else {
                break;
            };
            let (x, y) = ((c as i32) % w, (c as i32) / w);
            let i = c * 4 + d as usize;
            if kind == 3 {
                let (dx, dy) = Dir::from_u8(d).delta();
                let f = ((y + dy) * w + x + dx) as usize;
                let lane = lane_m[f * 4 + d as usize];
                occ |= bit(c) | bit(f);
                lanes |= lane;
                bits(lane).for_each(|x| cover[x] += 1);
                garages.push(GarageDef { x, y, dir: d, cars: vec![0; p.garage_cars] });
            } else {
                occ |= cells_m[i][kind as usize];
                lanes |= lane_m[i];
                bits(lane_m[i]).for_each(|x| cover[x] += 1);
                vehicles.push(VehicleDef { x, y, dir: d, kind, color: 0 });
            }
            break;
        }
    }
    (vehicles, garages)
}

/// Plan témoin : la file écrite (passagers et tailles des groupes) et les coups joués.
struct Witness {
    queue: Vec<u8>,
    groups: Vec<u8>,
    moves: Vec<Move>,
}

/// Plan témoin : simule une partie et écrit la file au fur et à mesure. Chaque passager écrit monte
/// aussitôt dans le plus ancien véhicule garé de sa couleur ; rejouer les mêmes coups dans le moteur
/// (qui embarque dès que possible) donne donc les mêmes montées, en avance ou à l'heure, et le plan
/// ne demande jamais plus de `hold` places.
///
/// Le plan garde jusqu'à `hold` véhicules garés ; quand c'est plein, il écrit des paquets de
/// couleurs prises parmi eux (entrelacés) jusqu'à ce que l'un parte. Parfois, il va d'abord
/// déterrer une couleur absente du haut du parking : il gare ses bloqueurs, puis la sert en premier.
///
/// Pour une couleur de `grouped`, un véhicule garé reçoit des parts de 2 et 3 ([`split`]), écrites
/// comme des groupes : chacun vise le plus ancien véhicule garé de sa couleur qui a de la place, à
/// qui il reste une somme de parts, donc au moins sa taille ; le moteur fait le même choix.
///
/// Avec un banc, le plan écrit parfois une personne d'une couleur qui n'a aucun véhicule garé
/// ([`seat`]) : elle ne peut que s'asseoir. Elle monte la première dans le prochain véhicule de sa
/// couleur, comme dans le moteur (priorité du banc).
fn plan(level: &LevelDef, k: &Knobs, grouped: u16, rng: &mut Rng, mrng: &mut Rng) -> Option<Witness> {
    let (m, mut s) = Model::from_level(level)?;
    let hold = k.hold.clamp(1, m.open.max(1));
    let mut w = Witness { queue: Vec::new(), groups: Vec::new(), moves: Vec::new() };
    let mut parts: Vec<Vec<u8>> = vec![Vec::new(); m.n];
    let mut target: Option<usize> = None;
    for _ in 0..4 * m.n + 16 {
        if s.present == 0 {
            break;
        }
        if k.p_bench > 0.0 && s.bench == NONE && mrng.chance(k.p_bench) {
            seat(&m, &mut s, &mut w, grouped, mrng);
        }
        if s.ns as usize >= hold {
            round(&m, &mut s, &mut w, &mut parts, grouped, k, rng);
            continue;
        }
        let free = m.free_mask(&s);
        if free == 0 {
            return None; // impossible avec une disposition à rebours
        }
        let v = match target {
            Some(t) if free & bit(t) != 0 => t,
            Some(t) => match m.closure(&s, t, usize::MAX) {
                Some((_, mask)) if free & mask != 0 => pick_bit(free & mask, rng),
                _ => {
                    target = None;
                    continue;
                }
            },
            None => {
                if rng.chance(k.p_dig) {
                    if let Some(t) = pick_target(&m, &s, hold, free, rng) {
                        target = Some(t);
                        continue;
                    }
                }
                pick_bit(free, rng)
            }
        };
        let was_target = target == Some(v);
        m.tap(&mut s, v);
        w.moves.push(Move::Tap(v));
        if s.bench == m.color[v] {
            // La personne assise monte la première.
            let ok = m.board_color(&mut s, m.color[v]);
            debug_assert!(ok);
            s.bench = NONE;
        }
        if grouped & (1 << m.color[v]) != 0 {
            parts[v] = split(m.cap[v], mrng);
        }
        if was_target {
            // La couleur déterrée passe en tête de file, avant celles de ses bloqueurs.
            target = None;
            let r = first_room(&m, &s, m.color[v]);
            let n = chunk(k, r, rng);
            emit(&m, &mut s, &mut w, &mut parts, grouped, m.color[v], n);
        } else if target.is_none() && rng.chance(k.p_emit) {
            let r = first_room(&m, &s, m.color[v]);
            emit(&m, &mut s, &mut w, &mut parts, grouped, m.color[v], r);
        }
    }
    if s.present != 0 || s.bench != NONE {
        return None;
    }
    while s.ns > 0 {
        round(&m, &mut s, &mut w, &mut parts, grouped, k, rng);
    }
    if w.groups.iter().all(|&g| g == 1) {
        w.groups.clear();
    }
    Some(w)
}

/// Banc : écrit une personne d'une couleur qui n'est pas groupée, a encore des véhicules et n'en a
/// aucun de garé (elle ne pourra que s'asseoir), et l'assoit. Les couleurs sans véhicule libre sont
/// préférées : c'est là que le banc aide.
fn seat(m: &Model, s: &mut St, w: &mut Witness, grouped: u16, rng: &mut Rng) {
    let free = m.free_mask(s);
    let mut cands: Vec<(u8, usize)> = Vec::new();
    for c in 0..16u8 {
        let mask = m.color_mask[c as usize];
        if grouped & (1 << c) != 0 || s.present & mask == 0 || m.has_room(s, c, 1) {
            continue;
        }
        cands.push((c, if free & mask == 0 { 3 } else { 1 }));
    }
    let total: usize = cands.iter().map(|c| c.1).sum();
    if total == 0 {
        return;
    }
    let mut r = rng.below(total);
    let Some(&(c, _)) = cands.iter().find(|&&(_, wt)| {
        if r < wt {
            true
        } else {
            r -= wt;
            false
        }
    }) else {
        return;
    };
    w.queue.push(c);
    w.groups.push(1);
    w.moves.push(Move::Sit);
    s.bench = c;
}

/// Taille d'un paquet pour un véhicule à qui il reste `r` places.
fn chunk(k: &Knobs, r: usize, rng: &mut Rng) -> usize {
    if r > 1 && rng.chance(k.p_split) {
        rng.range(1, k.chunk_max.clamp(1, r) as i32) as usize
    } else {
        r
    }
}

/// Écrit des paquets de couleurs garées jusqu'au départ d'un véhicule.
fn round(m: &Model, s: &mut St, w: &mut Witness, parts: &mut [Vec<u8>], grouped: u16, k: &Knobs, rng: &mut Rng) {
    let start = s.ns;
    while s.ns == start && s.ns > 0 {
        let i = rng.below(s.ns as usize);
        let c = m.color[s.slot_v[i] as usize];
        let r = first_room(m, s, c);
        let n = chunk(k, r, rng);
        emit(m, s, w, parts, grouped, c, n);
    }
}

/// Choisit un véhicule à déterrer : d'une couleur qui n'est ni libre ni garée, le moins enfoui de sa
/// couleur, avec des bloqueurs qui tiennent dans les places du plan. Les plus enfouis sont préférés.
fn pick_target(m: &Model, s: &St, hold: usize, free: u128, rng: &mut Rng) -> Option<usize> {
    let room = hold.checked_sub(s.ns as usize + 1)?;
    if room == 0 {
        return None;
    }
    let mut avail = 0u16;
    for v in bits(free) {
        avail |= 1 << m.color[v];
    }
    for i in 0..s.ns as usize {
        avail |= 1 << m.color[s.slot_v[i] as usize];
    }
    let mut cands: Vec<(usize, usize)> = Vec::new();
    for c in 0..16 {
        if avail & (1 << c) != 0 || s.present & m.color_mask[c] == 0 {
            continue;
        }
        let mut best: Option<(usize, usize)> = None;
        for v in bits(s.present & m.color_mask[c]) {
            if let Some((size, _)) = m.closure(s, v, room) {
                if best.is_none_or(|b| size < b.0) {
                    best = Some((size, v));
                }
            }
        }
        if let Some((size, v)) = best {
            cands.push((v, size));
        }
    }
    let total: usize = cands.iter().map(|c| 1 + c.1).sum();
    if total == 0 {
        return None;
    }
    let mut r = rng.below(total);
    for (v, size) in cands {
        if r < 1 + size {
            return Some(v);
        }
        r -= 1 + size;
    }
    None
}

fn pick_bit(mask: u128, rng: &mut Rng) -> usize {
    let k = rng.below(mask.count_ones() as usize);
    bits(mask).nth(k).unwrap_or(0)
}

/// Écrit `n` passagers de couleur `c` (ils montent aussitôt). Pour une couleur groupée : les parts
/// suivantes du plus ancien véhicule garé de cette couleur, jusqu'à `n` passagers au moins.
fn emit(m: &Model, s: &mut St, w: &mut Witness, parts: &mut [Vec<u8>], grouped: u16, c: u8, n: usize) {
    if grouped & (1 << c) == 0 {
        for _ in 0..n {
            let ok = m.board_color(s, c);
            debug_assert!(ok);
            w.queue.push(c);
            w.groups.push(1);
        }
        return;
    }
    let mut done = 0;
    while done < n {
        let Some(i) = (0..s.ns as usize).find(|&i| m.color[s.slot_v[i] as usize] == c) else { break };
        let Some(g) = parts[s.slot_v[i] as usize].pop() else { break };
        let ok = m.board_group(s, c, g);
        debug_assert!(ok);
        w.queue.extend(std::iter::repeat(c).take(g as usize));
        w.groups.push(g);
        done += g as usize;
    }
}

/// Pose `count` barrières après le plan, sans toucher ni la disposition ni la file. On rejoue le
/// témoin (`moves`) dans le modèle : t(C, k) est le coup après lequel a lieu le k-ième départ de C, e(v)
/// le rang de sortie de v. Une case vide reçoit une barrière (C, k) si elle coupe au moins une voie,
/// si tous les véhicules dont la voie la traverse sortent après t(C, k), si t(C, k) tombe dans les deux
/// premiers tiers du témoin, et si ce n'est ni un garage ni sa case de sortie : le témoin reste
/// valable. On préfère un leurre (la voie d'un véhicule libre au départ, d'une couleur demandée avant
/// t(C, k)), puis une couleur C différente de celles des véhicules barrés, puis une barrière qui reste
/// fermée longtemps et coupe plusieurs voies ; la première barrière doit
/// être un tel leurre, sinon la tentative est rejetée. Si `k` ne se place nulle part, on essaie
/// `k - 1`.
fn place_barriers(level: &LevelDef, moves: &[Move], count: u8, want_k: u8, rng: &mut Rng) -> Option<Vec<BarrierDef>> {
    let (m, s0) = Model::from_level(level)?;
    let len = moves.len();
    let mut s = s0.clone();
    let mut exit = vec![usize::MAX; m.n];
    let mut departs: Vec<Vec<usize>> = vec![Vec::new(); 16];
    let mut head_after = Vec::with_capacity(len);
    for (i, &mv) in moves.iter().enumerate() {
        match mv {
            Move::Tap(v) => {
                if m.free_mask(&s) & bit(v) == 0 {
                    return None;
                }
                exit[v] = i;
            }
            Move::Sit => {
                if !m.can_sit(&s) {
                    return None;
                }
            }
        }
        m.play(&mut s, mv);
        m.board_all(&mut s);
        for c in 0..16u8 {
            if m.color_mask[c as usize] != 0 {
                let d = m.departed(&s, c) as usize;
                while departs[c as usize].len() < d {
                    departs[c as usize].push(i);
                }
            }
        }
        head_after.push(s.head as usize);
    }
    if !m.won(&s) {
        return None;
    }
    let mut first_pos = [usize::MAX; 16];
    for (i, &c) in m.queue.iter().enumerate().rev() {
        first_pos[c as usize] = i;
    }
    let w = level.w;
    let cbit = |x: i32, y: i32| if x >= 0 && y >= 0 && x < w && y < level.h { bit((y * w + x) as usize) } else { 0 };
    let mut banned = s0.occ;
    for g in &level.garages {
        let f = g.front();
        banned |= cbit(g.x, g.y) | cbit(f.0, f.1);
    }
    let mut out: Vec<BarrierDef> = Vec::new();
    for _ in 0..count.min(MAX_BARRIERS as u8) {
        let mut best: Option<(u32, usize, u8, u8)> = None;
        for k in (1..=want_k.clamp(1, 3)).rev() {
            for cell in 0..(w * level.h) as usize {
                if banned & bit(cell) != 0 {
                    continue;
                }
                let lanes: Vec<usize> = (0..m.n).filter(|&v| m.lane[v] & bit(cell) != 0).collect();
                let Some(e_min) = lanes.iter().map(|&v| exit[v]).min() else { continue };
                let barred: u16 = lanes.iter().fold(0, |a, &v| a | 1 << m.color[v]);
                for c in 0..16u8 {
                    let Some(&t) = departs[c as usize].get(k as usize - 1) else { continue };
                    if e_min <= t || 3 * t > 2 * len {
                        continue;
                    }
                    let decoy = lanes.iter().any(|&v| s0.lot & bit(v) != 0 && m.lane[v] & s0.occ == 0 && first_pos[m.color[v] as usize] < head_after[t]);
                    // Puis : une barrière qui reste fermée longtemps et qui coupe plusieurs voies.
                    let late = (6 * t / len.max(1)) as u32;
                    let score = 32 * decoy as u32 + 8 * (barred & (1 << c) == 0) as u32 + 2 * late + 2 * lanes.len().min(3) as u32 + rng.below(2) as u32;
                    if best.is_none_or(|b| score > b.0) {
                        best = Some((score, cell, c, k));
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        let (score, cell, color, k) = best?;
        if out.is_empty() && score < 32 {
            return None; // la première barrière doit barrer un véhicule libre au départ
        }
        banned |= bit(cell);
        out.push(BarrierDef { x: cell as i32 % w, y: cell as i32 / w, color, k });
    }
    Some(out)
}

/// Pièges de remplissage le long de `path` : états où un véhicule libre d'une couleur groupée, autre
/// que le coup joué, mène à un siège perdu dans les embarquements qui suivent.
fn traps_along(m: &Model, s0: &St, path: &[Move], grouped: u16) -> usize {
    let mut s = s0.clone();
    let mut traps = 0;
    for &mv in path {
        let free = if (s.ns as usize) < m.open { m.free_mask(&s) } else { 0 };
        let trap = bits(free).any(|u| {
            Some(u) != mv.vehicle() && grouped & (1 << m.color[u]) != 0 && {
                let mut t = s.clone();
                m.tap(&mut t, u);
                m.board_all(&mut t);
                m.lost(&t)
            }
        });
        traps += trap as usize;
        m.play(&mut s, mv);
        m.board_all(&mut s);
    }
    traps
}

/// Véhicules libres au départ (aucun véhicule ni garage sur leur voie) mais barrés par une barrière.
fn decoys(m: &Model, s0: &St) -> usize {
    bits(s0.lot).filter(|&v| m.lane[v] & s0.bar != 0 && m.lane[v] & s0.occ & !s0.bar == 0).count()
}

/// Pièges de remplissage le long d'une solution du niveau (voir le module) ; 0 si le solveur n'en
/// trouve pas avec `budget` nœuds.
pub fn fill_traps(level: &LevelDef, budget: usize) -> usize {
    let grouped = grouped_mask(level);
    let Some((m, s)) = Model::from_level(level) else { return 0 };
    match (grouped, m.solve(&s, m.open, budget).0) {
        (0, _) => 0,
        (_, Solve::Solved(path)) => traps_along(&m, &s, &path, grouped),
        _ => 0,
    }
}

/// Véhicules « libres mais barrés » au départ : rien sur leur voie qu'une barrière fermée.
pub fn barred_decoys(level: &LevelDef) -> usize {
    Model::from_level(level).map_or(0, |(m, s)| decoys(&m, &s))
}

/// Le même niveau, tout le monde voyageant seul (pour mesurer l'effet des groupes).
pub fn without_groups(level: &LevelDef) -> LevelDef {
    LevelDef { groups: vec![], ..level.clone() }
}

/// Le même niveau sans barrière (pour mesurer l'effet des barrières).
pub fn without_barriers(level: &LevelDef) -> LevelDef {
    LevelDef { barriers: vec![], ..level.clone() }
}

/// Places restantes dans le premier véhicule garé de couleur `c`.
fn first_room(m: &Model, s: &St, c: u8) -> usize {
    (0..s.ns as usize).find(|&i| m.color[s.slot_v[i] as usize] == c).map_or(0, |i| (m.cap[s.slot_v[i] as usize] - s.slot_f[i]) as usize)
}

// ---------------------------------------------------------------------------------------------------
// Paramètres : bornes, assouplissement, secours
// ---------------------------------------------------------------------------------------------------

fn unit(x: f32) -> f32 {
    if x.is_nan() {
        0.0
    } else {
        x.clamp(0.0, 1.0)
    }
}

/// Ramène les paramètres dans les limites du jeu et du modèle compact (128 cases, 120 véhicules).
fn sanitize(p: &GenParams) -> GenParams {
    let w = p.w.clamp(2, 10);
    let mut h = p.h.clamp(2, 12);
    while w * h > 128 {
        h -= 1;
    }
    let garages = p.garages.min(4);
    let garage_cars = if garages > 0 { p.garage_cars.clamp(1, 6) } else { p.garage_cars.min(6) };
    let mut vehicles = p.vehicles.min(120 - garages * garage_cars).min((w * h) as usize);
    if vehicles == 0 && garages == 0 {
        vehicles = 1;
    }
    let slots = p.slots.clamp(1, solver::MAX_SLOTS as u8);
    GenParams {
        w,
        h,
        colors: p.colors.clamp(1, MAX_COLORS),
        vehicles,
        long_ratio: unit(p.long_ratio),
        garages,
        garage_cars,
        slots,
        locked: p.locked.min(solver::MAX_SLOTS as u8 - slots),
        tightness: unit(p.tightness),
        bus_share: unit(p.bus_share),
        tier: p.tier.min(2),
        look: {
            let lo = unit(p.look.0);
            (lo, unit(p.look.1).max(lo))
        },
        grouped: p.grouped.min(2).min(p.colors.clamp(1, MAX_COLORS) as u8),
        barriers: p.barriers.min(MAX_BARRIERS as u8),
        barrier_k: p.barrier_k.clamp(1, 3),
        bench: p.bench,
    }
}

/// Assouplit les paramètres après des échecs répétés (étape 0 : inchangés).
fn relax(p: &GenParams, stage: u64) -> GenParams {
    let mut q = p.clone();
    if stage >= 1 {
        q.vehicles = (p.vehicles * 3 / 4).max(1);
        q.tightness = p.tightness * 0.6;
        q.look = (0.0, 1.0);
    }
    if stage >= 2 {
        q.vehicles = (p.vehicles / 2).max(1);
        q.colors = p.colors.saturating_sub(1).max(1);
        q.garages = 0;
        q.long_ratio = p.long_ratio * 0.5;
        q.tightness = 0.0;
        q.grouped = 0;
        q.barriers = 0;
    }
    q
}

/// Niveau de secours, trivialement résoluble : une rangée de voitures libres et une file dans
/// l'ordre de la rangée.
fn fallback(p: &GenParams) -> LevelDef {
    let n = (p.vehicles.max(1) as i32).min(p.w) as usize;
    let colors = p.colors.clamp(1, n);
    let vehicles: Vec<VehicleDef> = (0..n).map(|i| VehicleDef { x: i as i32, y: 0, dir: Dir::Up.to_u8(), kind: Kind::Car.to_u8(), color: (i % colors) as u8 }).collect();
    let queue = vehicles.iter().flat_map(|v| std::iter::repeat(v.color).take(Kind::Car.capacity() as usize)).collect();
    LevelDef { w: p.w, h: p.h, vehicles, garages: vec![], slots: p.slots, locked: p.locked, queue, tier: p.tier, par: 0, groups: vec![], barriers: vec![], bench: false }
}

/// Mélange deux graines (arithmétique 64 bits, identique sur toutes les plateformes).
fn mix(a: u64, b: u64) -> u64 {
    Rng::new(a ^ b.wrapping_mul(0xD1B5_4A32_D192_ED03)).next_u64()
}

// ---------------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn check(level: &LevelDef) {
        level.validate().unwrap_or_else(|e| panic!("{e:?} : {}", level.to_json()));
        match solver::solve(level, 200_000) {
            Solve::Solved(p) => assert!(solver::replay(level, &p)),
            r => panic!("{r:?} : {}", level.to_json()),
        }
        // Le par est atteignable : le niveau se gagne avec seulement `par` places.
        if level.par > 0 {
            assert!(level.par <= level.slots);
            let tight = LevelDef { slots: level.par, ..level.clone() };
            assert!(matches!(solver::solve(&tight, 200_000), Solve::Solved(_)), "par {} : {}", level.par, level.to_json());
        }
    }

    #[test]
    fn deterministic() {
        for skill in Skill::ALL {
            for n in [1, 7, 23] {
                let p = endless_params(n, skill);
                let a = generate(&p, 1234);
                assert_eq!(a, generate(&p, 1234));
                assert_ne!(a, generate(&p, 1235));
            }
        }
    }

    /// Le plan témoin prouve qu'on gagne avec `hold` places : le solveur doit le confirmer, et sa
    /// solution doit gagner dans le vrai moteur.
    #[test]
    fn witness_is_a_proof() {
        for seed in 0..60u64 {
            let p = sanitize(&endless_params(1 + seed as u32 % 40, Skill::Hard));
            let k = Knobs::new((seed % 7) as f32 / 6.0, (seed % 5) as f32 / 4.0, 1 + seed as usize % p.slots as usize, false);
            let mut rng = Rng::new(seed);
            let (vehicles, garages) = layout(&p, &k, &mut rng);
            let mut level = LevelDef { w: p.w, h: p.h, vehicles, garages, slots: k.hold as u8, locked: 0, queue: vec![], tier: 0, par: 0, groups: vec![], barriers: vec![], bench: false };
            // Couleurs au hasard : la disposition à rebours suffit à garantir le plan.
            let colors = p.colors;
            level.vehicles.iter_mut().for_each(|v| v.color = rng.below(colors) as u8);
            level.garages.iter_mut().for_each(|g| g.cars.iter_mut().for_each(|c| *c = rng.below(colors) as u8));
            let w = plan(&level, &k, 0, &mut rng, &mut Rng::new(seed)).expect("plan");
            level.queue = w.queue;
            check(&level);
        }
    }

    /// Même chose avec des couleurs groupées et des barrières posées après le plan : le témoin reste
    /// une preuve, le solveur le confirme, et sa solution gagne dans le moteur.
    #[test]
    fn witness_with_mechanics_is_a_proof() {
        let (mut grouped, mut barred, mut traps, mut decoys, mut sat) = (0, 0, 0, 0, 0);
        for seed in 0..80u64 {
            let p = sanitize(&endless_params(10 + seed as u32 % 30, Skill::Hard));
            // Une graine sur deux avec un banc : le témoin assoit alors des passagers.
            let bench = seed % 2 == 1;
            let k = Knobs::new((seed % 7) as f32 / 6.0, (seed % 5) as f32 / 4.0, 1 + seed as usize % p.slots as usize, bench);
            let mut rng = Rng::new(seed);
            let (vehicles, garages) = layout(&p, &k, &mut rng);
            let mut level = LevelDef { w: p.w, h: p.h, vehicles, garages, slots: k.hold as u8, bench, ..Default::default() };
            let colors = p.colors;
            level.vehicles.iter_mut().for_each(|v| v.color = rng.below(colors) as u8);
            level.garages.iter_mut().for_each(|g| g.cars.iter_mut().for_each(|c| *c = rng.below(colors) as u8));
            let mut mrng = Rng::new(seed ^ 99);
            let Some(mask) = choose_grouped(&mut level, 1 + seed as usize % 2, colors, &mut mrng) else { continue };
            let w = plan(&level, &k, mask, &mut rng, &mut mrng).expect("plan");
            level.queue = w.queue.clone();
            level.groups = w.groups.clone();
            assert!(solver::replay(&level, &w.moves), "témoin : {}", level.to_json());
            if let Some(b) = place_barriers(&level, &w.moves, 1 + (seed % 3 == 0) as u8, 1 + (seed % 2) as u8, &mut mrng) {
                level.barriers = b;
            }
            check(&level);
            assert_eq!(grouped_mask(&level), mask, "{}", level.to_json());
            assert!(level.groups.iter().all(|&g| g == 2 || g == 3 || g == 1));
            sat += w.moves.contains(&Move::Sit) as usize;
            grouped += 1;
            barred += !level.barriers.is_empty() as usize;
            traps += (fill_traps(&level, 200_000) > 0) as usize;
            decoys += (barred_decoys(&level) > 0) as usize;
        }
        assert!(grouped > 60 && barred > 40 && traps > 20 && decoys > 10 && sat > 15, "{grouped} {barred} {traps} {decoys} {sat}");
    }

    /// Empreinte des niveaux infinis sans banc (graines `n × 7919`, niveaux 1 à 60, quatre difficultés),
    /// prise en v0.5 après vérification niveau par niveau contre la v0.4.2 : le banc n'a rien changé aux
    /// niveaux qui n'en ont pas.
    const ENDLESS_WITHOUT_BENCH: u64 = 0x0E10_D649_584E_F139;

    /// Les niveaux du mode infini que le jeu sert (graine `endless_seed`, comme `main.rs`), du 1 au 100
    /// dans chaque difficulté : jamais le niveau de secours, valides, prouvés par le solveur et rejoués
    /// gagnants dans le moteur. Le 100 dépasse la fin de la rampe et l'arrivée de chaque mécanique. En
    /// debug, un niveau sur cinq.
    #[test]
    fn game_endless_levels_are_proven_and_replayed() {
        let step = if cfg!(debug_assertions) { 5 } else { 1 };
        for skill in Skill::ALL {
            for n in (1..=100).step_by(step) {
                let (level, info) = generate_info(&endless_params(n, skill), endless_seed(n, skill));
                assert!(info.stage < 3, "{skill:?} {n} : niveau de secours");
                level.validate().unwrap_or_else(|e| panic!("{skill:?} {n} : {e:?}"));
                match solver::solve(&level, 300_000) {
                    Solve::Solved(p) => assert!(solver::replay(&level, &p), "{skill:?} {n}"),
                    r => panic!("{skill:?} {n} : {r:?} : {}", level.to_json()),
                }
            }
        }
    }

    /// Mode infini, niveaux 1 à 60 dans les quatre difficultés (graines de test) : valides, résolubles,
    /// lisibles, et assez rapides (vérifié en mode release seulement). Un niveau à banc garde son banc et
    /// le banc y fait gagner une place ; les niveaux sans banc sont ceux de la v0.4.2.
    #[test]
    fn endless_levels_valid_solvable_and_fast() {
        let mut print = 0xCBF2_9CE4_8422_2325u64;
        let mut benches = 0;
        for skill in Skill::ALL {
            let mut worst = (0u128, 0u32);
            let mut total = 0u128;
            for n in 1..=60 {
                let p = endless_params(n, skill);
                // En release, le minimum de trois mesures écarte le bruit d'une machine chargée.
                let runs = if cfg!(debug_assertions) { 1 } else { 3 };
                let mut dt = u128::MAX;
                let mut level = None;
                for _ in 0..runs {
                    let t0 = std::time::Instant::now();
                    level = Some(generate(&p, n as u64 * 7919));
                    dt = dt.min(t0.elapsed().as_micros());
                }
                let level = level.unwrap();
                total += dt;
                if dt > worst.0 {
                    worst = (dt, n);
                }
                check(&level);
                let big = level.w * level.h > 63;
                assert!(level.w <= 8 && level.h <= 10 && level.color_count() <= 7, "{n} {skill:?}");
                assert!(!big || (n >= 45 && n % 10 == 5), "{n} {skill:?} {}x{}", level.w, level.h);
                assert!(level.garages.iter().all(|g| g.cars.len() <= 4));
                // Les mécaniques prévues sont là, au plus 2 par niveau (garages compris).
                let groups = grouped_mask(&level).count_ones() as u8;
                assert_eq!(groups, p.grouped, "{n} {skill:?}");
                assert_eq!(level.barriers.len(), p.barriers as usize, "{n} {skill:?}");
                assert!(level.barriers.iter().all(|b| b.k <= p.barrier_k) && (p.barriers == 0 || barred_decoys(&level) > 0), "{n} {skill:?}");
                let mechanics = (!level.garages.is_empty()) as u8 + (groups > 0) as u8 + (!level.barriers.is_empty()) as u8 + level.bench as u8;
                assert!(mechanics <= 2, "{n} {skill:?}");
                if p.bench {
                    assert!(level.bench && bench_counts(&level, 200_000), "{n} {skill:?} : banc inutile {}", level.to_json());
                    benches += 1;
                } else {
                    assert!(!level.bench);
                    let j = level.to_json().replace(r#","bench":false}"#, "}");
                    for b in j.bytes() {
                        print = (print ^ b as u64).wrapping_mul(0x0100_0000_01B3);
                    }
                }
            }
            println!("{skill:?} : niveaux 1..=60 en {} ms, pire {} ms (niveau {})", total / 1000, worst.0 / 1000, worst.1);
            if cfg!(not(debug_assertions)) {
                assert!(worst.0 < 300_000, "{skill:?} : niveau {} trop lent : {} ms", worst.1, worst.0 / 1000);
            }
        }
        assert_eq!(benches, 46);
        assert_eq!(print, ENDLESS_WITHOUT_BENCH, "0x{print:016X}");
    }

    /// Le calendrier des mécaniques du mode infini : groupes un niveau sur deux à partir du seuil,
    /// barrières ensuite, puis le banc un niveau sur trois ; le premier niveau de chacune la présente
    /// seule, hors d'un pic ; au plus 2 mécaniques par niveau, garages compris.
    #[test]
    fn endless_mechanics_schedule() {
        for skill in Skill::ALL {
            let (gf, bf, cf) = endless_mechanics_from(skill);
            let (gi, bi, ci) = endless_mechanics_intro(skill);
            assert!(gi >= gf && gi <= gf + 1 && bi >= bf && bi <= bf + 1 && ci >= cf && ci <= cf + 1);
            for n in 1..=80 {
                let m = endless_mechanics(n, skill);
                let bench = n == ci || (n > ci && (n - ci) % 3 == 0);
                assert_eq!(m.bench, bench, "{n} {skill:?}");
                assert_eq!(m.grouped > 0, n >= gi && (n - gi) % 2 == 0 && n != bi && n != ci, "{n} {skill:?}");
                let peak = matches!(role(n, skill), Role::Hard | Role::VeryHard);
                assert_eq!(m.barriers > 0, n >= bi && n != ci && (n == bi || m.grouped == 0 || peak && !bench), "{n} {skill:?}");
                assert!(m.grouped <= 2 && m.barriers <= 2 && (1..=3).contains(&m.barrier_k));
                assert!(skill == Skill::Expert || m.barrier_k <= 2);
                if n == gi || n == bi || n == ci {
                    assert_eq!((m.grouped > 0) as u8 + (m.barriers > 0) as u8 + m.bench as u8, 1, "{n} {skill:?}");
                    assert!(m.grouped <= 1 && m.barriers <= 1);
                    assert!(!peak);
                }
                let p = endless_params(n, skill);
                assert_eq!(p.bench, bench);
                let count = (p.garages > 0) as u8 + (p.grouped > 0) as u8 + (p.barriers > 0) as u8 + p.bench as u8;
                assert!(count <= 2 && (n != ci || count == 1), "{n} {skill:?}");
            }
        }
    }

    #[test]
    fn campaign_params_follow_the_introduction_order() {
        for skill in Skill::ALL {
            for n in 4..=40 {
                let p = campaign_params(n, skill);
                let later = if skill == Skill::Expert { (4, 3) } else { (5, 2) };
                assert_eq!((p.slots, p.locked), if n < 8 { (4, 0) } else { later });
                assert!(n >= 6 || p.long_ratio == 0.0);
                assert!(n >= 11 || p.garages == 0);
                assert!(p.garage_cars <= 4 && p.w <= 7 && p.h <= 9 && p.colors <= 7);
                assert_eq!(p.tier > 0, n % 5 == 0, "{n} {skill:?}");
            }
        }
    }

    #[test]
    fn degenerate_params_still_give_valid_levels() {
        let base = endless_params(10, Skill::Normal);
        let cases = vec![
            GenParams { slots: 0, ..base.clone() },
            GenParams { slots: 1, locked: 0, ..base.clone() },
            GenParams { colors: 0, ..base.clone() },
            GenParams { colors: 50, ..base.clone() },
            GenParams { w: 1, h: 1, ..base.clone() },
            GenParams { w: 0, h: -3, vehicles: 0, garages: 0, ..base.clone() },
            GenParams { w: 3, h: 3, vehicles: 200, garages: 9, garage_cars: 40, ..base.clone() },
            GenParams { w: 20, h: 20, vehicles: 300, ..base.clone() },
            GenParams { tightness: f32::NAN, long_ratio: 7.0, bus_share: -1.0, ..base.clone() },
            GenParams { vehicles: 0, garages: 2, garage_cars: 3, ..base.clone() },
            GenParams { slots: 200, locked: 200, ..base.clone() },
        ];
        for (i, p) in cases.iter().enumerate() {
            check(&generate(p, i as u64));
        }
    }

    #[test]
    fn fallback_is_solvable() {
        let tiny = GenParams { w: 2, h: 2, vehicles: 9, colors: 5, slots: 1, ..endless_params(3, Skill::Easy) };
        for p in [endless_params(1, Skill::Easy), endless_params(40, Skill::Hard), tiny] {
            check(&fallback(&sanitize(&p)));
        }
    }
}

#[cfg(test)]
mod calibrate {
    use super::*;

    /// Rapport de calibrage (hors suite normale) :
    /// `cargo test --release --lib calibrate -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn report_endless() {
        for skill in Skill::ALL {
            println!("{skill:?}\n  n  grille coul veh gar  t    tier | rand  glou  anti  pic moy min nœuds   ms");
            for n in 1..=60 {
                let p = endless_params(n, skill);
                let t0 = std::time::Instant::now();
                let l = generate(&p, n as u64 * 7919);
                let ms = t0.elapsed().as_micros() as f32 / 1000.0;
                let d = solver::difficulty(&l, 200, 1);
                println!(
                    "{n:3}  {}x{:<2}  {}   {:2}  {}   {:.2}  {}  | {:.2}  {:.2}  {:.2}  {}  {:.1}  {:?} {:6} {:5.1}",
                    l.w, l.h, l.color_count(), l.vehicle_count(), l.garages.len(), p.tightness, l.tier,
                    d.random_win, d.greedy_win, d.lookahead_win, d.peak_slots, d.mean_slots, d.min_slots, d.solver_nodes, ms
                );
            }
        }
    }

    /// Sonde : que donne la construction brute (sans sélection) quand on la pousse au maximum ?
    /// Répartition de l'anticipateur et du glouton par quintile de taux de victoire, et de `min_slots`
    /// (indice 8 : budget épuisé). `cargo test --release --lib probe_hardness -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn probe_hardness() {
        for skill in [Skill::Normal, Skill::Hard] {
            for (open, locked) in [(5u8, 2u8), (4, 3)] {
                for t in [0.75f32, 0.95] {
                    let mut p = shape(skill, 1.0, Role::Normal, 1);
                    p.slots = open;
                    p.locked = locked;
                    p.tightness = t;
                    let hold = slot_band(t, open as usize).1;
                    let mut look = [0usize; 5];
                    let mut greedy = [0usize; 5];
                    let mut mins = [0usize; 9];
                    let (mut built, mut solved) = (0, 0);
                    for seed in 0..120u64 {
                        let Some(level) = build(&p, &Knobs::new(t, t, hold, false), seed * 7 + 3) else { continue };
                        built += 1;
                        let Some((m, st)) = Model::from_level(&level) else { continue };
                        let (res, _) = m.solve(&st, m.open, 200_000);
                        if !matches!(res, Solve::Solved(_)) {
                            continue;
                        }
                        solved += 1;
                        let d = solver::difficulty(&level, 40, seed);
                        look[((d.lookahead_win * 4.999) as usize).min(4)] += 1;
                        greedy[((d.greedy_win * 4.999) as usize).min(4)] += 1;
                        mins[d.min_slots.map(|x| x as usize).unwrap_or(8).min(8)] += 1;
                    }
                    println!(
                        "{skill:?} {}x{} coul {} veh {} | ouvertes {open} hold {hold} t {t:.2} | construits {built} résolus {solved} | anticipateur par quintile {look:?} | glouton {greedy:?} | min_slots {mins:?}",
                        p.w, p.h, p.colors, p.vehicles
                    );
                }
            }
        }
    }

    /// Mesures du mode infini (graines du jeu, 200 parties par joueur) : glouton et anticipateur par
    /// tranche de niveaux, et, sur les niveaux à banc, l'anticipateur sans le banc.
    /// `cargo test --release --lib report_endless_bench -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn report_endless_bench() {
        for skill in Skill::ALL {
            let ranges = [(1u32, 10u32), (11, 20), (21, 40), (41, 60)];
            let mut line = format!("{skill:?}");
            let (mut nb, mut with, mut without, mut gain) = (0, 0.0, 0.0, 0);
            for (a, b) in ranges {
                let (mut g, mut l) = (0.0, 0.0);
                for n in a..=b {
                    let seed = (0xB0C4_0000 + skill.index() as u64 * 0x1_0000_0000) ^ (n as u64).wrapping_mul(0x9E37_79B9);
                    let lv = generate(&endless_params(n, skill), seed);
                    let d = solver::difficulty(&lv, 200, 1);
                    g += d.greedy_win;
                    l += d.lookahead_win;
                    if lv.bench {
                        nb += 1;
                        with += d.lookahead_win;
                        without += solver::difficulty(&LevelDef { bench: false, ..lv.clone() }, 200, 1).lookahead_win;
                        let (w, wo) = bench_pars(&lv, 100_000);
                        gain += wo.map_or(3, |x| x as i32 - w as i32);
                    }
                }
                let k = (b - a + 1) as f32;
                line += &format!(" | {a}-{b} : {:.2} / {:.2}", g / k, l / k);
            }
            let k = nb.max(1) as f32;
            println!("{line} || banc ({nb} niveaux) : anticipateur {:.2} avec, {:.2} sans ; places de par gagnées en moyenne {:.2}", with / k, without / k, gain as f32 / k);
        }
    }

    /// Sonde du banc : sur des paramètres du chapitre 3, combien de niveaux gardent leur banc, ce qu'il
    /// fait gagner sur le par, et ce qu'il change pour l'anticipateur.
    /// `cargo test --release --lib probe_bench -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn probe_bench() {
        for skill in Skill::ALL {
            for n in [62u32, 65, 67, 70, 73, 76, 80] {
                let p = campaign_params(n, skill);
                let (mut kept, mut gains, mut ms, mut look, mut look0, mut count) = (0, 0i32, 0u128, 0.0, 0.0, 0);
                let mut stages = [0; 4];
                for seed in 0..12u64 {
                    let t0 = std::time::Instant::now();
                    let (l, info) = generate_info(&p, seed * 104_729 + n as u64);
                    ms += t0.elapsed().as_micros();
                    stages[info.stage as usize] += 1;
                    count += 1;
                    if !l.bench {
                        continue;
                    }
                    kept += 1;
                    let (w, wo) = bench_pars(&l, 100_000);
                    gains += wo.map_or(3, |x| x as i32 - w as i32);
                    look += solver::difficulty(&l, 40, seed).lookahead_win;
                    look0 += solver::difficulty(&LevelDef { bench: false, slots: l.slots + 1, ..l.clone() }, 40, seed).lookahead_win;
                }
                let k = kept.max(1) as f32;
                println!(
                    "{skill:?} {n} t {:.2} look {:.2}-{:.2} | banc gardé {kept}/{count} gain moyen {:.2} | anticip. {:.2} (sans banc, +1 place : {:.2}) | {:.0} ms/niveau | étapes {stages:?}",
                    p.tightness, p.look.0, p.look.1, gains as f32 / k, look / k, look0 / k, ms as f32 / count as f32 / 1000.0
                );
            }
        }
    }

    /// Temps et réussite sur beaucoup de graines :
    /// `cargo test --release --lib timing_sweep -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn timing_sweep() {
        for skill in Skill::ALL {
            let mut worst = (0u128, 0u32, 0u64);
            let mut sum = 0u128;
            let mut count = 0u128;
            let mut stages = [0usize; 4];
            let mut perfect = 0usize;
            for n in 1..=60u32 {
                for seed in 0..25u64 {
                    // Le minimum de trois mesures écarte le bruit d'une machine chargée.
                    let p = endless_params(n, skill);
                    let mut dt = u128::MAX;
                    let mut info = None;
                    for _ in 0..3 {
                        let t0 = std::time::Instant::now();
                        info = Some(generate_info(&p, seed * 1_000_003 + n as u64).1);
                        dt = dt.min(t0.elapsed().as_micros());
                    }
                    let info = info.unwrap();
                    sum += dt;
                    count += 1;
                    if dt > worst.0 {
                        worst = (dt, n, seed);
                    }
                    stages[info.stage as usize] += 1;
                    if info.penalty <= 0.0 {
                        perfect += 1;
                    }
                }
            }
            println!(
                "{skill:?} : moyenne {:.1} ms, pire {:.1} ms (n={}, graine {}), étapes {:?}, cibles atteintes {}/{}",
                sum as f32 / count as f32 / 1000.0,
                worst.0 as f32 / 1000.0,
                worst.1,
                worst.2,
                stages,
                perfect,
                count
            );
        }
    }
}

