//! Niveaux de la campagne (embarqués dans le binaire).
//!
//! ÉBAUCHE — à remplacer par la vraie campagne (branche feat/generator).

use crate::gen::{endless_params, generate};
use crate::logic::LevelDef;
use crate::skill::Skill;

/// Les niveaux de la campagne, dans l'ordre.
pub fn campaign(skill: Skill) -> Vec<LevelDef> {
    (1..=5).map(|n| generate(&endless_params(n, skill), n as u64)).collect()
}
