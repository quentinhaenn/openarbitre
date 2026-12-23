//! What a rejection still owes across heads (ST-223 RG-8 to 10, 24). Pure: a lineage never clears
//! anything, only the pilot does.

use std::collections::{BTreeMap, BTreeSet};

use crate::carry::Fate;
use crate::compose::blocks_of;
use crate::model::Decision;
use crate::review::{Entry, Verdict};
use crate::verdict;

/// One lineage record, written when a report withdraws `decision` and at each later report.
/// Predecessors are read from all of them, the blocks from the latest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lineage {
    pub decision: String,
    pub at: i64,
    /// Its review revision when it was withdrawn.
    pub review_revision: String,
    pub successors: Vec<String>,
    /// Former block to what became of it; empty: not recorded, or no block cited.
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
pub enum Resolved {
    Settled,
    /// To a decision that already carries the pilot's rejection.
    Moved(String),
}

/// `at` is the time of the old record it answers: a later rejection opens the objection again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    pub objection: String,
    pub at: i64,
    pub outcome: Resolved,
    pub reason: String,
}

/// RG-8: `id` itself owes a rejection.
pub fn owes(id: &str, log: &[Entry], lineages: &[Lineage]) -> bool {
    owed_since(id, log, lineages).is_some()
}

/// When the rejection `id` owes was given: its own, else the latest it succeeded to.
fn owed_since(id: &str, log: &[Entry], lineages: &[Lineage]) -> Option<i64> {
    use Verdict::{Accepted, Acknowledged, Rejected};
    let last = |id: &str, kinds: &[Verdict]| {
        let mut on = log.iter().rev().filter(|e| e.decision == id);
        on.find(|e| kinds.contains(&e.verdict))
            .map(|e| (e.verdict == Rejected).then_some(e.at))
    };
    let predecessors = |id: &str| {
        let named = |l: &&Lineage| l.successors.iter().any(|s| s == id);
        let of = lineages.iter().filter(named);
        of.map(|l| l.decision.as_str()).collect::<Vec<_>>()
    };
    if let Some(own) = last(id, &[Accepted, Rejected, Acknowledged]) {
        return own;
    }
    let (mut seen, mut todo) = (BTreeSet::new(), predecessors(id));
    let mut since = None;
    while let Some(p) = todo.pop() {
        if !seen.insert(p) {
            continue;
        }
        match last(p, &[Accepted, Rejected]) {
            Some(rejected) => since = since.max(rejected),
            None => todo.extend(predecessors(p)),
        }
    }
    since
}

/// RG-9: the live decisions that owe, then the withdrawn ones whose rejection no successor took
/// over, then who owes a refused content (RG-26). `live` is the last decision list, `revisions`
/// the review revision of each, `contents` the content of each block of the report.
pub fn carriers(
    live: &[Decision],
    revisions: &BTreeMap<String, String>,
    contents: &BTreeMap<String, String>,
    log: &[Entry],
    lineages: &[Lineage],
) -> Vec<Carrier> {
    let is_live = |id: &str| live.iter().any(|d| d.id == id);
    // C-3: an acceptance of what `by` is now, given once it was named after the rejection.
    let accepted_for = |id: &str, by: &str| {
        let rejected = owed_since(id, log, lineages);
        let naming = lineages
            .iter()
            .filter(|l| l.decision == id && l.successors.iter().any(|s| s == by));
        let named = naming.map(|l| l.at).filter(|at| Some(*at) > rejected).min();
        log.iter().any(|e| {
            e.decision == by
                && e.verdict == Verdict::Accepted
                && revisions.get(by) == Some(&e.review_revision)
                && named.is_some_and(|n| e.at > n)
        })
    };
    let taken_over = |id: &str| {
        let Some(l) = latest(id, lineages) else {
            return false;
        };
        let successors: Vec<_> = live
            .iter()
            .filter(|d| l.successors.contains(&d.id))
            .filter(|d| owes(&d.id, log, lineages) || accepted_for(id, &d.id))
            .collect();
        let cited = |place: &String| {
            let mut by = successors.iter();
            by.any(|d| blocks_of(d).contains(place.as_str()))
        };
        !successors.is_empty()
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
    let mut out: Vec<Carrier> = owing
        .map(|d| Carrier::Decision(d.id.clone()))
        .chain(withdrawn.map(|id| Carrier::Withdrawn(id.clone())))
        .collect();
    for c in refused(live, contents, log, lineages) {
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// RG-26: who owes the refused contents present in the report.
fn refused(
    live: &[Decision],
    contents: &BTreeMap<String, String>,
    log: &[Entry],
    lineages: &[Lineage],
) -> Vec<Carrier> {
    let acts = [Verdict::Accepted, Verdict::Rejected, Verdict::Acknowledged];
    let mut latest = BTreeMap::new();
    for e in log.iter().filter(|e| acts.contains(&e.verdict)) {
        latest.extend(e.contents.iter().map(|c| (c, e)));
    }
    let mut out = Vec::new();
    for content in contents.values().collect::<BTreeSet<_>>() {
        let Some(e) = latest
            .get(content)
            .filter(|e| e.verdict == Verdict::Rejected)
        else {
            continue;
        };
        let cites = |d: &&Decision| {
            let mut blocks = blocks_of(d).into_iter();
            blocks.any(|b| contents.get(b) == Some(content))
        };
        let citing: Vec<&Decision> = live.iter().filter(cites).collect();
        if citing.iter().any(|d| owes(&d.id, log, lineages)) {
            continue;
        }
        if citing.is_empty() {
            out.push(Carrier::Withdrawn(e.decision.clone()));
        }
        out.extend(citing.iter().map(|d| Carrier::Decision(d.id.clone())));
    }
    out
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
    outcome: Resolved,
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
    if matches!(&outcome, Resolved::Moved(d) if !rejected(d)) {
        return Err("objection_target_invalid");
    }
    Ok(Resolution {
        objection: objection.id.clone(),
        at: objection.at,
        outcome,
        reason: reason.into(),
    })
}

/// The review revision an acknowledgement of the withdrawn `id` names: its lineage's, else its
/// last verdict's, else a fixed word, so that no carrier is out of reach.
pub fn last_revision(id: &str, log: &[Entry], lineages: &[Lineage]) -> String {
    let verdict = log.iter().rev().find(|e| e.decision == id);
    let known = [
        latest(id, lineages).map(|l| &l.review_revision),
        verdict.map(|e| &e.review_revision),
    ];
    let found = known.into_iter().flatten().find(|r| !r.is_empty());
    found.map_or_else(|| "unrecorded".into(), String::clone)
}

fn latest<'a>(id: &str, lineages: &'a [Lineage]) -> Option<&'a Lineage> {
    let of = lineages.iter().filter(|l| l.decision == id);
    of.max_by_key(|l| l.at)
}

/// RG-10. `Err`: a log, lineage or old review record of the PR cannot be read.
pub fn outstanding(
    carriers: Result<Vec<Carrier>, String>,
    open: Result<Vec<Objection>, String>,
) -> Outstanding {
    match carriers.and_then(|c| Ok((c, open?))) {
        Err(why) => Outstanding::Unknown(why),
        Ok((carriers, open)) => {
            let old = open.into_iter().map(|o| Carrier::Objection(o.id));
            Outstanding::Known(carriers.into_iter().chain(old).collect())
        }
    }
}
