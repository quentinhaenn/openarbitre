//! What a rejection still owes across heads (ST-223 RG-8 to 10, 24). Pure: a lineage never clears
//! anything, only the pilot does.

use std::collections::BTreeMap;

use crate::carry::Fate;
use crate::model::Decision;
use crate::review::Entry;

/// One lineage record, written when a report withdraws `decision` and at each later report.
/// Given oldest first: predecessors are read from all of them, the blocks from the last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lineage {
    pub decision: String,
    pub successors: Vec<String>,
    /// Former block to what became of it; empty when it was not recorded.
    pub blocks: BTreeMap<String, Fate>,
}

/// Who owes a rejection.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Carrier {
    Decision(String),
    Withdrawn(String),
    /// A rejection recorded with `diff.review` (RG-24), by its decision id.
    Objection(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outstanding {
    Known(Vec<Carrier>),
    Unknown(String),
}

/// An old rejection the pilot has not re-examined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objection {
    pub id: String,
    pub summary: String,
    pub reason: Option<String>,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Settled,
    /// To a decision that already carries the pilot's rejection.
    Moved(String),
}

/// `at` is the time of the old record it answers: a later rejection opens the objection again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    pub objection: String,
    pub at: i64,
    pub outcome: Outcome,
    pub reason: String,
}

/// RG-8: `id` itself owes a rejection.
pub fn owes(_id: &str, _log: &[Entry], _lineages: &[Lineage]) -> bool {
    todo!("T-2")
}

/// RG-9: the live decisions, then the withdrawn ones, that owe. `live` is the last decision list.
pub fn carriers(_live: &[Decision], _log: &[Entry], _lineages: &[Lineage]) -> Vec<Carrier> {
    todo!("T-2")
}

/// RG-24: the open objections of the old `(record id, body)` pairs of the PR; `Err` when one does
/// not decode.
pub fn objections(
    _old: &[(String, Vec<u8>)],
    _resolved: &[Resolution],
) -> Result<Vec<Objection>, String> {
    todo!("T-2")
}

/// The resolution of an open objection, or the refusal id; `rejected` says whether a decision
/// carries a rejection at its current review revision.
pub fn resolve(
    _open: &[Objection],
    _id: &str,
    _outcome: Outcome,
    _reason: &str,
    _rejected: impl Fn(&str) -> bool,
) -> Result<Resolution, &'static str> {
    todo!("T-2")
}

/// RG-10.
pub fn outstanding(carriers: Vec<Carrier>, open: Result<Vec<Objection>, String>) -> Outstanding {
    match open {
        Err(why) => Outstanding::Unknown(why),
        Ok(open) => {
            let old = open.into_iter().map(|o| Carrier::Objection(o.id));
            Outstanding::Known(carriers.into_iter().chain(old).collect())
        }
    }
}
