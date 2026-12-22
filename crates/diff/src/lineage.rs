//! What a rejection still owes across heads (ST-223 RG-8 to 10, 24). Pure: a lineage never clears
//! anything, only the pilot does.

use std::collections::{BTreeMap, BTreeSet};

use crate::carry::Fate;
use crate::compose::blocks_of;
use crate::model::Decision;
use crate::review::{Entry, Verdict};
use crate::verdict;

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
pub fn owes(id: &str, log: &[Entry], lineages: &[Lineage]) -> bool {
    let last = |id: &str, kinds: &[Verdict]| {
        let mut on = log.iter().rev().filter(|e| e.decision == id);
        on.find(|e| kinds.contains(&e.verdict)).map(|e| e.verdict)
    };
    let preds = |id: &str| {
        let naming = lineages
            .iter()
            .filter(|l| l.successors.iter().any(|s| s == id));
        naming.map(|l| l.decision.as_str()).collect::<Vec<_>>()
    };
    use Verdict::{Accepted, Acknowledged, Rejected};
    if let Some(v) = last(id, &[Accepted, Rejected, Acknowledged]) {
        return v == Rejected;
    }
    let (mut seen, mut todo) = (BTreeSet::new(), preds(id));
    while let Some(p) = todo.pop() {
        if !seen.insert(p) {
            continue;
        }
        match last(p, &[Accepted, Rejected]) {
            Some(Rejected) => return true,
            Some(_) => {}
            None => todo.extend(preds(p)),
        }
    }
    false
}

/// RG-9: the live decisions, then the withdrawn ones, that owe. `live` is the last decision list.
pub fn carriers(live: &[Decision], log: &[Entry], lineages: &[Lineage]) -> Vec<Carrier> {
    let is_live = |id: &str| live.iter().any(|d| d.id == id);
    let taken_over = |id: &str| {
        let Some(l) = lineages.iter().rev().find(|l| l.decision == id) else {
            return false;
        };
        let cited = |place: &String| {
            live.iter()
                .any(|d| l.successors.contains(&d.id) && blocks_of(d).contains(place.as_str()))
        };
        !l.successors.is_empty()
            && !l.blocks.is_empty()
            && l.blocks.values().all(|f| match f {
                Fate::Followed(places) => places.iter().all(cited),
                Fate::Gone => true,
                Fate::Unmapped => false,
            })
    };
    let known: BTreeSet<&String> = lineages
        .iter()
        .flat_map(|l| l.successors.iter().chain([&l.decision]))
        .chain(log.iter().map(|e| &e.decision))
        .collect();
    let owing = live.iter().filter(|d| owes(&d.id, log, lineages));
    let withdrawn = known
        .into_iter()
        .filter(|id| !is_live(id) && owes(id, log, lineages) && !taken_over(id));
    owing
        .map(|d| Carrier::Decision(d.id.clone()))
        .chain(withdrawn.map(|id| Carrier::Withdrawn(id.clone())))
        .collect()
}

/// RG-24: the open objections of the old `(record id, body)` pairs of the PR; `Err` when one does
/// not decode.
pub fn objections(
    old: &[(String, Vec<u8>)],
    resolved: &[Resolution],
) -> Result<Vec<Objection>, String> {
    let mut open = Vec::new();
    for (id, body) in old {
        let r = verdict::Review::from_body(id, body)
            .ok_or_else(|| format!("the recorded review {id} cannot be read"))?;
        let answered = resolved
            .iter()
            .any(|x| x.objection == r.decision && x.at == r.at);
        if r.state == verdict::State::Rejected && !answered {
            open.push(Objection {
                id: r.decision,
                summary: r.summary,
                reason: r.reason,
                at: r.at,
            });
        }
    }
    Ok(open)
}

/// The resolution of an open objection, or the refusal id; `rejected` says whether a decision
/// carries a rejection at its current review revision.
pub fn resolve(
    open: &[Objection],
    id: &str,
    outcome: Outcome,
    reason: &str,
    rejected: impl Fn(&str) -> bool,
) -> Result<Resolution, &'static str> {
    let objection = open
        .iter()
        .find(|o| o.id == id)
        .ok_or("objection_not_found")?;
    if !verdict::valid_reason(reason) {
        return Err("review_reason_invalid");
    }
    if matches!(&outcome, Outcome::Moved(d) if !rejected(d)) {
        return Err("objection_target_invalid");
    }
    Ok(Resolution {
        objection: objection.id.clone(),
        at: objection.at,
        outcome,
        reason: reason.into(),
    })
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
