//! Niveau de difficulté choisi par le joueur.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skill {
    Easy,
    Normal,
    Hard,
}

impl Skill {
    pub const ALL: [Skill; 3] = [Skill::Easy, Skill::Normal, Skill::Hard];

    pub fn index(self) -> usize {
        match self {
            Skill::Easy => 0,
            Skill::Normal => 1,
            Skill::Hard => 2,
        }
    }

    pub fn from_index(i: usize) -> Skill {
        match i {
            0 => Skill::Easy,
            2 => Skill::Hard,
            _ => Skill::Normal,
        }
    }
}
