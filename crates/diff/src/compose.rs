//! From a validated answer to report decisions (ST-207 wave 2, `02b_wave2.md` W2-B): pure over git objects, no `Ai`.

use std::collections::BTreeSet;
use std::path::Path;

use crate::account::PrContext;
use crate::carry::Carry;
use crate::declared::Sources;
use crate::interpret::{Answer, Built, Candidate};
use crate::model::{Comparison, Decision, Report, ReportLimit};
use crate::zones::Zones;

/// What every wave 2 function reads.
#[derive(Clone, Copy)]
pub struct Inputs<'a> {
    pub root: &'a Path,
    pub comparison: &'a Comparison,
    pub zones: &'a Zones,
    pub sources: &'a Sources,
    /// `owner/repo`.
    pub repo: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Composed {
    pub decisions: Vec<Decision>,
    pub limits: Vec<ReportLimit>,
}

/// What may be sent (B1); fragments of `skip` are covered by kept decisions.
pub fn candidates(_i: &Inputs, _skip: &BTreeSet<String>) -> Vec<Candidate> {
    todo!("T-11")
}

/// B2 to B7, B9, B10. `taken`: every decision id already used in this PR.
pub fn compose(_i: &Inputs, _a: &Answer, _b: &Built, _taken: &BTreeSet<String>) -> Composed {
    todo!("T-11")
}

/// An interpretation run: its id and what it gave, `Err` being `offline` or an error id.
pub struct Run<'a> {
    pub id: &'a str,
    pub outcome: Result<Composed, &'a str>,
}

/// The report of `i` (B8, B11, C3 inheritance, C4 successors, D3): profile `enriched` iff `run` is given.
pub fn report(_i: &Inputs, _p: &PrContext, _carry: Carry, _run: Option<Run>) -> Report {
    todo!("T-11")
}
