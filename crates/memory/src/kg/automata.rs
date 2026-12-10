//! Usages as weighted path automata `(Q, Σ, δ, I, F, w, λ)` (`kg-traversal.md` 3), as data.

use alloc::vec::Vec;

use arbitre_core::Dir;

use super::tbox::{Class, Rel};

pub type State = &'static str;

/// One transition: from `from`, follow `rel` in `dir` towards a node of a class in `classes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub from: State,
    pub rel: Rel,
    pub dir: Dir,
    pub classes: Vec<Class>,
    pub cost: u32,
    pub to: State,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Automaton {
    pub initial: Vec<State>,
    /// Accepting states and their reason `λ`.
    pub accepting: Vec<(State, &'static str)>,
    pub steps: Vec<Step>,
}

impl Automaton {
    /// `λ(q)`, `None` when `q` is not accepting.
    pub fn reason(&self, q: State) -> Option<&'static str> {
        let _ = q;
        todo!()
    }
}

/// Initial states of `context`: a symbol seed, a file or repository seed, a project seed.
pub const SEED_SYMBOL: State = "seed_symbol";
pub const SEED_FILE: State = "seed_file";
pub const SEED_PROJECT: State = "seed_project";
/// Initial state of `lineage` and `neighbourhood`.
pub const START: State = "start";

/// `context` (`kg-traversal.md` 3.4). Reasons: `symbol`, `file`, `convention`, `about`, `motivated`,
/// `ancestor`, `motive`, `complement`, `conflict`, `violates`, `same_code`, `concept`, `definition`,
/// `same_concept`. Reached from a symbol seed a node is reported `symbol`, from a file seed `file`.
pub fn context() -> Automaton {
    todo!()
}

/// `lineage` (3.2): `derives_from` out (loop, `ancestor`), then `answers` out (`question`) or
/// `motivates` in (`motive`); every step costs 1.
pub fn lineage() -> Automaton {
    todo!()
}

/// `neighbourhood` (3.3): every stored relation, both directions, any class, cost 1 per step, up to
/// `hops` (0 to 3) steps; reason `hop1`, `hop2`, `hop3`. `hops = 0` accepts nothing.
pub fn neighbourhood(hops: u8) -> Automaton {
    let _ = hops;
    todo!()
}
