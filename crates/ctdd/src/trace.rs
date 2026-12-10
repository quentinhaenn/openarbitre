//! Traceability and drift (lang 9.1, pass 5; L-25).
use crate::{
    ast::Law,
    spec::Spec,
    symbols::{Report, Symbols},
};
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone)]
pub struct LawFile {
    pub path: String,
    pub law: Law,
}

/// A story task: its line in the sheet and the ids of its `- Rules:` bullet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub line: u32,
    pub rules: Vec<String>,
}

pub struct Input<'a> {
    /// Every `laws/*.law` of the project, sorted by path.
    pub laws: &'a [LawFile],
    pub syms: &'a dyn Symbols,
    /// The committed `.spec` files (drift).
    pub committed: &'a [Spec],
    /// The `.spec` files at the story's base (planning).
    pub base: &'a [Spec],
    /// `None`: no story sheet, no planning check.
    pub tasks: Option<&'a [Task]>,
    /// `no_check` is an error once the skeleton phase is done, a warning before.
    pub phase_skeleton_done: bool,
}

/// Codes: `duplicate_id`, `no_check`, `unknown_rule_tag`, `rule_not_planned`, `unknown_rule`, `spec_drift`.
pub fn check(_input: &Input) -> Vec<Report> {
    Vec::new()
}
