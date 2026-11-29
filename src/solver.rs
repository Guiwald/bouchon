//! Solveur : dit si un niveau est résoluble (sans bonus) et donne une suite de coups gagnante.
//!
//! ÉBAUCHE — à remplacer par l'implémentation complète (branche feat/generator).

use crate::logic::{GameState, LevelDef};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Solve {
    /// Suite d'ids de véhicules à toucher (embarquement complet après chaque coup).
    Solved(Vec<usize>),
    Unsolvable,
    /// Budget de nœuds épuisé.
    Unknown,
}

/// Cherche une solution en explorant au plus `node_budget` états.
pub fn solve(level: &LevelDef, node_budget: usize) -> Solve {
    let mut st = GameState::new(level);
    st.board_all();
    let mut path = Vec::new();
    let mut nodes = 0usize;
    fn dfs(st: &GameState, path: &mut Vec<usize>, nodes: &mut usize, budget: usize) -> Option<bool> {
        if st.is_won() {
            return Some(true);
        }
        *nodes += 1;
        if *nodes > budget {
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
            path.push(id);
            match dfs(&s, path, nodes, budget) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => unknown = true,
            }
            path.pop();
        }
        if unknown { None } else { Some(false) }
    }
    match dfs(&st, &mut path, &mut nodes, node_budget) {
        Some(true) => Solve::Solved(path),
        Some(false) => Solve::Unsolvable,
        None => Solve::Unknown,
    }
}
