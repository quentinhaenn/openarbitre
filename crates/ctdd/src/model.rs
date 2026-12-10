//! Finite state model of `\transition` and `\temporal` rules (lang 9.3, L-16, L-23).
use crate::{ast::Law, sort::Sorts};
use alloc::{string::String, vec::Vec};

/// One member index (position in the sorted members) per variable, list elements expanded in order;
/// then one armed byte (0 or 1) per `\temporal` rule, in rule order.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct State(pub Vec<u8>);

/// One step: `allow` indexes the rule's `\allow` items (forbids not counted); a firing of a temporal rule is its id with `allow` 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub rule: String,
    pub allow: usize,
    /// The list element the `\allow` applies to; `None` without a binder and for a firing.
    pub element: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Model {
    // ponytail: the coder adds the fields (variables, members, steps).
}

/// The model for lists of `len` elements; a law with no list ignores `len`.
pub fn build(_law: &Law, _sorts: &Sorts, _len: usize) -> Model {
    todo!()
}

/// Every state where each `\initial` holds for each element, temporal rules armed.
pub fn initial(_model: &Model) -> Vec<State> {
    todo!()
}

/// Successors in rule order, then element order, guards read before the step; an unknown guard gives both outcomes.
pub fn next(_model: &Model, _state: &State) -> Vec<(Step, State)> {
    todo!()
}
