//! Niveaux de la campagne (embarqués dans le binaire).
//!
//! ÉBAUCHE — à remplacer par la vraie campagne (branche feat/generator).

use crate::gen::{endless_params, generate};
use crate::logic::LevelDef;

/// Les niveaux de la campagne, dans l'ordre.
pub fn campaign() -> Vec<LevelDef> {
    (1..=5).map(|n| generate(&endless_params(n), n as u64)).collect()
}
