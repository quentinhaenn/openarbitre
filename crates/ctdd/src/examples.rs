//! Boundary examples of a rule (lang 8, L-24).
use crate::ast::Rule;
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// The comparison holds.
    In,
    Out,
    /// A deadline probe.
    Probe,
}

/// `subject` is the path or call text (`discount`, `length(note)`) or the deadline keyword (`expires_in`); `value` is printed (`51%`, `1.49`, `7199999ms`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub mark: Mark,
    pub subject: String,
    pub value: String,
}

/// Ascending by value per comparison, in rule order.
pub fn of_rule(_rule: &Rule) -> Vec<Example> {
    Vec::new()
}
