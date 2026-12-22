//! Correspondence of decisions across heads (ST-207 wave 2, `02b_wave2.md` W2-C).

use std::collections::BTreeMap;

use anvil_core::Value;

use crate::compose::Inputs;
use crate::model::{Comparison, Decision, ReportLimit};

/// A decision whose change left or can no longer be followed (C4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawn {
    pub id: String,
    pub last_state: String,
    /// `change_removed` or `ambiguous`.
    pub reason: String,
    pub successors: Vec<String>,
    /// Occurrences of the current head that were candidates.
    pub candidates: Vec<String>,
}

impl Withdrawn {
    pub fn to_value(&self) -> Value {
        todo!("T-14")
    }

    /// Unknown keys are ignored: B.3 adds its own.
    pub fn from_value(_v: &Value) -> Result<Self, String> {
        todo!("T-14")
    }
}

/// The last report of the PR with a decision list (C6), with the evidence revision of each decision.
pub struct Previous<'a> {
    pub comparison: &'a Comparison,
    pub decisions: &'a [Decision],
    pub revisions: &'a BTreeMap<String, String>,
    pub withdrawn: &'a [Withdrawn],
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Carry {
    /// C2: same id, same presented text.
    pub kept: Vec<Decision>,
    /// C3: same id, generated text removed.
    pub changed: Vec<Decision>,
    pub withdrawn: Vec<Withdrawn>,
    pub limits: Vec<ReportLimit>,
}

/// Follows the decisions of `prev` to the comparison of `i` (C1 to C6).
pub fn carry(_i: &Inputs, _prev: &Previous) -> Carry {
    todo!("T-14")
}
