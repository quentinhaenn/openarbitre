//! Coverage of a decision by the declared invariants, matched by file (ST-26 RG-ST26-8, A-5).

use std::collections::BTreeSet;

use crate::extract::{Coverage, Decision};
use crate::report::Report;

/// The only inputs of `coverage` (INV-ST26-5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Covering {
    pub violated: BTreeSet<String>,
    pub covered: BTreeSet<String>,
}

impl Covering {
    /// `violated` = files of the report's violations; `covered` from `check::run_detailed`.
    pub fn from_report(report: &Report, covered: BTreeSet<String>) -> Self {
        let violated = report
            .violations
            .iter()
            .filter_map(|v| v.at.rsplitn(3, ':').nth(2))
            .map(str::to_string)
            .collect();
        Self { violated, covered }
    }
}

/// `violates` over `respects` over `uncovered`; a file in neither set (deleted included) counts for nothing.
pub fn coverage(decisions: Vec<Decision>, c: &Covering) -> Vec<Decision> {
    decisions
        .into_iter()
        .map(|d| Decision {
            coverage: if d.files.iter().any(|f| c.violated.contains(f)) {
                Coverage::Violates
            } else if d.files.iter().any(|f| c.covered.contains(f)) {
                Coverage::Respects
            } else {
                Coverage::Uncovered
            },
            ..d
        })
        .collect()
}
