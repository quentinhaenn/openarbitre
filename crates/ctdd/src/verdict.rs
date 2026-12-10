//! One verdict per rule from the spec, the hit records and the test outcomes (lang 9.2, L-11, L-24).
use crate::{diag::Diagnostic, spec::Spec};
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Call,
    Hit,
    Example,
}

/// A parsed hit line: `call|hit<TAB>id`, `example<TAB>id<TAB>index`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub line: Line,
    pub id: String,
    /// Set for `Example` lines.
    pub example: Option<usize>,
}

/// A test result; `test` is the check id as in `\checks` (`rust:pricing::tests::a`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub test: String,
    pub passed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pass,
    Fail,
    Vacuous,
    Missing,
    Drift,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub rule: String,
    pub kind: Kind,
    /// `VACUOUS` blocks only when the rule's minimum is the `Full` one (10, L-11).
    pub blocking: bool,
    /// `9 of 10`, `example 1 never read`, the failed test, ...
    pub detail: String,
}

/// Parses the hit file; a line that is not a record is skipped and reported (`record_malformed`, line number).
pub fn records(_text: &str) -> (Vec<Record>, Vec<Diagnostic>) {
    (Vec::new(), Vec::new())
}

/// One verdict per rule of `spec`, in rule order; `drift` lists the ids whose law changed since the `.spec`.
pub fn verdicts(
    _spec: &Spec,
    _records: &[Record],
    _outcomes: &[Outcome],
    _drift: &[String],
) -> Vec<Verdict> {
    Vec::new()
}
