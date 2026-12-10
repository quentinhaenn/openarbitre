//! Exhaustive exploration and findings (lang 9.3): breadth-first, deterministic.
use crate::{
    ast::Law,
    model::{State, Step},
    sort::Sorts,
};
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    /// `terminal`: data for the `.spec`.
    Note,
}

/// Codes: `unreachable`, `move_collision`, `contradiction`, `invariant_broken`, `terminal`, `state_space_too_large`, `not_explored`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub code: &'static str,
    pub severity: Severity,
    pub rule: Option<String>,
    /// The list length the finding was seen at (`invariant_broken`: the first length that breaks).
    pub length: Option<usize>,
    /// `invariant_broken`: the shortest path from an initial state.
    pub path: Vec<Step>,
    /// `invariant_broken`: the unknown guard the path passes (severity Warning).
    pub guard: Option<String>,
    /// `invariant_broken`: the states along `path` (path.len() + 1); `terminal`: the terminal states.
    pub states: Vec<State>,
    /// `unreachable`: the member; `contradiction`, `move_collision`: the move.
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exploration {
    /// Variable names in `State` order: full paths, then `<rule id>.armed` per temporal rule (skeleton field, ST-132).
    pub vars: Vec<String>,
    /// States reached per explored length, lengths 0 to `bound` in order (one entry for a law with no list).
    pub reached: Vec<usize>,
    pub findings: Vec<Finding>,
}

pub fn explore(_law: &Law, _sorts: &Sorts) -> Exploration {
    todo!()
}
