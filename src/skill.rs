//! Niveau de difficulté choisi par le joueur.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skill {
    Easy,
    Normal,
    Hard,
    /// Encore plus dur que Difficile : 4 places ouvertes (3 cadenassées), anticipateur visé bas.
    Expert,
}

impl Skill {
    pub const ALL: [Skill; 4] = [Skill::Easy, Skill::Normal, Skill::Hard, Skill::Expert];
    pub const COUNT: usize = Skill::ALL.len();

    pub fn index(self) -> usize {
        match self {
            Skill::Easy => 0,
            Skill::Normal => 1,
            Skill::Hard => 2,
            Skill::Expert => 3,
        }
    }

    pub fn from_index(i: usize) -> Skill {
        match i {
            0 => Skill::Easy,
            2 => Skill::Hard,
            3 => Skill::Expert,
            _ => Skill::Normal,
        }
    }
}
