//! Verdicts on decisions: review revision, state, what changed (ST-223 RG-1 to 4). Pure.

use std::collections::{BTreeMap, BTreeSet};

use anvil_core::Value;

use crate::account::digest;
use crate::carry::Fate;
use crate::compose::by_model;
use crate::lineage::{
    self, Carrier, Lineage, Objection, Outstanding, Resolution, Resolved, objections,
};
use crate::merge::Override;
use crate::model::{Decision, Rationale, Stmt, parse_fragment_id};
use crate::request::{self, Answer, Request, Target};
use crate::revision::{quote, s};
use crate::stored::Stored;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Accepted,
    Rejected,
    ClarificationRequested,
    Acknowledged,
}

/// What the rules read of one log record; logs are given oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub decision: String,
    pub verdict: Verdict,
    pub review_revision: String,
    /// Same clock as `Lineage::at`.
    pub at: i64,
    /// Contents of the blocks it was given on (ST-223 RG-26).
    pub contents: BTreeSet<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    ToReview,
    Accepted,
    Rejected,
    ClarificationRequested,
    /// The last verdict was given on another content.
    Stale,
}

/// The fields the pilot is shown (RG-1). A quote is its text alone, `claims` what the model says of
/// each source: ids, revisions and places change at each head.
pub fn presented(d: &Decision) -> BTreeMap<String, Value> {
    let stmt = |x: &Stmt| {
        let mut m = BTreeMap::from([("text".into(), s(&x.text)), ("basis".into(), s(&x.basis))]);
        m.extend(quote(x).map(|q| ("quote".into(), s(q))));
        Value::Object(m)
    };
    let claims = d.evidence.iter().filter(|e| by_model(e));
    let claims = claims.map(|e| Value::List(vec![s(&e.role), s(&e.claim)]));
    let rationale = match &d.rationale {
        Rationale::Stmt(x) => stmt(x),
        Rationale::Unknown => s("unknown"),
    };
    [
        ("after", stmt(&d.after)),
        ("alternatives", Value::List(d.alternatives.clone())),
        ("before", stmt(&d.before)),
        ("category", s(&d.category)),
        ("claims", Value::List(claims.collect())),
        ("importance", s(&d.importance)),
        (
            "questions",
            Value::List(d.questions.iter().map(|q| s(q)).collect()),
        ),
        ("rationale", rationale),
        ("risks", Value::List(d.risks.iter().map(stmt).collect())),
    ]
    .map(|(k, v)| (k.to_string(), v))
    .into()
}

/// RG-1. `evidence` is the evidence revision; when it cannot be computed the caller gives a text
/// proper to the report, so that no verdict outlives it.
pub fn review_revision(d: &Decision, evidence: &str) -> String {
    digest(Value::List(vec![s(evidence), Value::Object(presented(d))]))
}

/// What is stored with a verdict: `presented`, and each of `revision::parts` as `evidence.<name>`.
pub fn snapshot(d: &Decision, parts: Vec<(&'static str, Value)>) -> BTreeMap<String, Value> {
    let mut out = presented(d);
    out.extend(parts.into_iter().map(|(k, v)| (format!("evidence.{k}"), v)));
    out
}

/// RG-2: the state of `decision`, whose review revision is `now`. `answered`: its latest request
/// at this revision has an answer that applies (`request::answered`).
pub fn state(decision: &str, now: &str, log: &[Entry], answered: bool) -> State {
    let on = || log.iter().rev().filter(|e| e.decision == decision);
    let Some(last) = on().next() else {
        return State::ToReview;
    };
    // C-5: an acknowledgement leaves a question open, only an acceptance or an answer closes it
    let closing = [Verdict::Accepted, Verdict::ClarificationRequested];
    let asked = || {
        let e = on().find(|e| e.review_revision == now && closing.contains(&e.verdict));
        e.is_some_and(|e| e.verdict != Verdict::Accepted)
    };
    match last.verdict {
        Verdict::Acknowledged if !answered && asked() => State::ClarificationRequested,
        Verdict::Acknowledged => State::ToReview,
        _ if last.review_revision != now => State::Stale,
        Verdict::Accepted => State::Accepted,
        Verdict::Rejected => State::Rejected,
        Verdict::ClarificationRequested if !answered => State::ClarificationRequested,
        Verdict::ClarificationRequested => State::ToReview,
    }
}

/// A snapshot field that differs; `None` where one side does not have it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub field: String,
    pub was: Option<Value>,
    pub now: Option<Value>,
}

/// RG-3 and 4: the fields that hold, then those that differ, by name.
pub fn compare(
    was: &BTreeMap<String, Value>,
    now: &BTreeMap<String, Value>,
) -> (Vec<String>, Vec<Changed>) {
    let (mut held, mut changed) = (Vec::new(), Vec::new());
    for field in was.keys().chain(now.keys()).collect::<BTreeSet<_>>() {
        let (a, b) = (was.get(field), now.get(field));
        if a == b {
            held.push(field.clone());
        } else {
            changed.push(Changed {
                field: field.clone(),
                was: a.cloned(),
                now: b.cloned(),
            });
        }
    }
    (held, changed)
}

/// One verdict together with its reason and the evidence presented at the time.
pub struct Logged {
    pub entry: Entry,
    pub reason: Option<String>,
    pub snapshot: BTreeMap<String, Value>,
}

/// A pull request's review history, ordered oldest first by the reader.
#[derive(Default)]
pub struct Facts {
    pub pr: String,
    pub current: Option<(String, Stored)>,
    /// The last report with a decision list, when the current one has none.
    pub decided: Option<(String, Stored)>,
    pub log: Vec<Logged>,
    pub lineages: Vec<Lineage>,
    pub requests: Vec<Request>,
    pub answers: Vec<Answer>,
    pub resolutions: Vec<Resolution>,
    /// The overrides, by time.
    pub overrides: Vec<(i64, Override)>,
    /// The `diff.review` records, id and body.
    pub old: Vec<(String, Vec<u8>)>,
    /// Content of the block each question on lines was asked on, by report and block.
    pub asked: BTreeMap<(String, String), String>,
    /// Why one record of the pull request cannot be read.
    pub unreadable: Option<String>,
    pub version: i64,
    /// The latest `at` of the records.
    pub latest: i64,
}

fn path_of(occurrence: &str) -> &str {
    occurrence.rsplit_once('#').map_or(occurrence, |x| x.0)
}

/// Block follow-up for a question (ST-249). Missing evidence keeps the question open.
pub fn question_fate(
    report: &str,
    block: &str,
    current: Option<(&str, &BTreeMap<String, String>)>,
    previous_content: Option<&str>,
) -> Fate {
    let Some((id, now)) = current else {
        return Fate::Unmapped;
    };
    if id == report && now.contains_key(block) {
        return Fate::Followed(vec![block.into()]);
    }
    let Some(was) = previous_content else {
        return Fate::Unmapped;
    };
    if now.values().any(|c| c == was) {
        Fate::Followed(vec![])
    } else if now.keys().any(|o| path_of(o) == path_of(block)) {
        // ponytail: any block in the same file keeps the question open; follow lines if it nags.
        Fate::Unmapped
    } else {
        Fate::Gone
    }
}

/// A carried rejection on a refused content outlives acceptance (RG-26).
pub fn carried_state(state: State, owes: bool) -> State {
    if state == State::Accepted && owes {
        State::Stale
    } else {
        state
    }
}

/// An acknowledgement clears its own rejections, and what it cites when not analysed.
pub fn verdict_contents<'a>(
    decision: &str,
    verdict: Verdict,
    analysed: bool,
    log: impl IntoIterator<Item = &'a Entry>,
    cited: impl IntoIterator<Item = &'a String>,
) -> BTreeSet<&'a String> {
    let mut contents = BTreeSet::new();
    if verdict == Verdict::Acknowledged {
        let own = log
            .into_iter()
            .filter(|e| e.decision == decision && e.verdict == Verdict::Rejected);
        contents.extend(own.flat_map(|e| &e.contents));
    }
    if verdict != Verdict::Acknowledged || !analysed {
        contents.extend(cited);
    }
    contents
}

/// The rejections still owed, or why they are unknown (RG-10).
pub fn outstanding(f: &Facts) -> Outstanding {
    let carriers = f
        .unreadable
        .clone()
        .map_or_else(|| Ok(f.carriers(&f.revisions(), &f.entries())), Err);
    lineage::outstanding(carriers, objections(&f.old, &f.resolutions))
}

impl Facts {
    /// Files touched by a question in the current review.
    pub fn files<'a>(&'a self, target: &'a Target) -> BTreeSet<&'a str> {
        match target {
            Target::Decision { decision, .. } => self
                .live()
                .iter()
                .filter(|d| &d.id == decision)
                .flat_map(|d| &d.fragments)
                .filter_map(|f| parse_fragment_id(f))
                .map(|x| path_of(x.0))
                .collect(),
            Target::Lines { block, .. } => [path_of(block)].into(),
        }
    }

    /// When the first of the refusals `ids` was made.
    pub fn first_refusal(&self, ids: &BTreeSet<String>) -> Option<u64> {
        let logged = self.log.iter().map(|x| &x.entry);
        let logged = logged
            .filter(|e| e.verdict == Verdict::Rejected && ids.contains(&e.decision))
            .map(|e| e.at);
        let old = objections(&self.old, &self.resolutions).unwrap_or_default();
        let old = old.iter().filter(|o| ids.contains(&o.id)).map(|o| o.at);
        logged
            .chain(old)
            .min()
            .and_then(|at| u64::try_from(at).ok())
    }

    /// The report whose decisions carry: the current one, else the last with a list.
    pub fn base(&self) -> Option<&(String, Stored)> {
        let current = self.current.as_ref();
        current
            .filter(|c| c.1.report.decisions.is_some())
            .or(self.decided.as_ref())
    }

    pub fn analysed(&self) -> bool {
        let current = self.current.as_ref();
        current.is_some_and(|c| c.1.report.decisions.is_some())
    }

    pub fn live(&self) -> &[Decision] {
        let decisions = self.base().and_then(|b| b.1.report.decisions.as_deref());
        decisions.unwrap_or_default()
    }

    pub fn revisions(&self) -> BTreeMap<String, String> {
        let Some((_, base)) = self.base() else {
            return BTreeMap::new();
        };
        let of = |d: &Decision| (d.id.clone(), base.review_revision(d));
        self.live().iter().map(of).collect()
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.log.iter().map(|x| x.entry.clone()).collect()
    }

    fn carriers(&self, revisions: &BTreeMap<String, String>, entries: &[Entry]) -> Vec<Carrier> {
        let contents = self.base().and_then(|b| b.1.contents.as_ref());
        lineage::carriers(
            self.live(),
            revisions,
            contents.unwrap_or(&BTreeMap::new()),
            entries,
            &self.lineages,
        )
    }

    pub fn revision_of(&self, id: &str) -> String {
        let live = self.revisions().remove(id);
        live.unwrap_or_else(|| lineage::last_revision(id, &self.entries(), &self.lineages))
    }

    pub fn latest_on(&self, id: &str) -> Option<&Logged> {
        self.log.iter().rev().find(|x| x.entry.decision == id)
    }

    /// The current report as `allowed_actions` needs it.
    pub fn now(&self) -> Option<request::Now> {
        let (_, current) = self.current.as_ref()?;
        let analysed = self.analysed();
        let revisions = self.revisions();
        let entries = self.entries();
        let carriers = self.carriers(&revisions, &entries);
        let state_of = |id: &str, revision: &str| {
            let answered = request::answered(id, revision, &self.requests, &self.answers);
            let state = state(id, revision, &entries, answered);
            let owes = carriers.contains(&Carrier::Decision(id.into()));
            carried_state(state, owes)
        };
        let decisions = revisions.into_iter().filter(|_| analysed);
        let decisions = decisions.map(|(id, r)| {
            let state = state_of(&id, &r);
            (id, (r, state))
        });
        let owed = carriers.iter().filter_map(|c| match c {
            Carrier::Withdrawn(id) => Some(id),
            Carrier::Decision(id) if !analysed => Some(id),
            _ => None,
        });
        Some(request::Now {
            head: current.report.head.clone(),
            analysed,
            decisions: decisions.collect(),
            owed: owed.map(|id| (id.clone(), self.revision_of(id))).collect(),
            blocks: current.report.block_states.clone(),
        })
    }

    fn fate(&self, report: &str, block: &str) -> Fate {
        let current = self
            .current
            .as_ref()
            .filter(|_| self.analysed())
            .and_then(|(id, stored)| stored.contents.as_ref().map(|map| (id.as_str(), map)));
        let old = self.asked.get(&(report.into(), block.into()));
        question_fate(report, block, current, old.map(String::as_str))
    }

    pub fn applies(&self, target: &Target) -> bool {
        let fates = match target {
            Target::Lines { report, block, .. } => {
                BTreeMap::from([(block.clone(), self.fate(report, block))])
            }
            Target::Decision { .. } => BTreeMap::new(),
        };
        request::applies(target, &self.revisions(), &fates)
    }

    /// The time of the next record: two records never tie.
    pub fn at(&self, clock: u64) -> i64 {
        let clock = i64::try_from(clock).unwrap_or(i64::MAX);
        clock.max(self.latest.saturating_add(1))
    }

    /// Contents to keep with a new verdict on the displayed decision.
    pub fn contents_for<'a>(&'a self, decision: &str, verdict: Verdict) -> BTreeSet<&'a String> {
        let shown = self.live().iter().find(|d| d.id == decision);
        let held = self.base().and_then(|b| b.1.contents.as_ref());
        let cited = shown.into_iter().flat_map(|d| &d.fragments);
        let cited = cited.filter_map(|f| held?.get(parse_fragment_id(f)?.0));
        verdict_contents(
            decision,
            verdict,
            self.analysed(),
            self.log.iter().map(|x| &x.entry),
            cited,
        )
    }

    /// Moving an objection requires a rejection on the current revision, not only a carrier.
    pub fn resolve(
        &self,
        open: &[Objection],
        id: &str,
        outcome: Resolved,
        reason: &str,
    ) -> Result<Resolution, &'static str> {
        let revisions = self.revisions();
        let entries = self.entries();
        let carriers = self.carriers(&revisions, &entries);
        let rejected = |d: &str| {
            let carries = carriers
                .iter()
                .any(|c| matches!(c, Carrier::Decision(x) | Carrier::Withdrawn(x) if x == d));
            let acts = [Verdict::Accepted, Verdict::Rejected, Verdict::Acknowledged];
            let mut on = entries.iter().rev().filter(|e| e.decision == d);
            let last = on.find(|e| acts.contains(&e.verdict));
            carries
                && last.is_some_and(|e| {
                    e.verdict == Verdict::Rejected && e.review_revision == self.revision_of(d)
                })
        };
        lineage::resolve(open, id, outcome, reason, rejected)
    }
}

#[cfg(test)]
mod policy_tests {
    use super::*;
    use crate::carry::Fate;

    #[test]
    fn block_in_same_file_keeps_question_open_when_content_changed() {
        let map = BTreeMap::from([("dir#x.rs#2".into(), "new".into())]);
        let now = Some(("new-report", &map));
        let fate = |block, old| question_fate("old-report", block, now, old);
        assert_eq!(fate("dir#x.rs#1", Some("old")), Fate::Unmapped);
        assert_eq!(fate("dir#y.rs#1", Some("old")), Fate::Gone);
        assert_eq!(fate("dir#y.rs#1", Some("new")), Fate::Followed(vec![]));
        assert_eq!(fate("dir#y.rs#1", None), Fate::Unmapped);
        assert_eq!(
            question_fate("new-report", "dir#x.rs#2", now, None),
            Fate::Followed(vec!["dir#x.rs#2".into()])
        );
        assert_eq!(
            question_fate("new-report", "dir#x.rs#2", None, Some("old")),
            Fate::Unmapped
        );
    }

    #[test]
    fn only_a_carried_acceptance_becomes_stale() {
        assert_eq!(carried_state(State::Accepted, true), State::Stale);
        assert_eq!(carried_state(State::Accepted, false), State::Accepted);
        assert_eq!(carried_state(State::Rejected, true), State::Rejected);
    }

    #[test]
    fn acknowledgement_clears_own_rejections_and_unanalysed_citations_only() {
        let entry = |id: &str, verdict, block: &str| Entry {
            decision: id.into(),
            verdict,
            review_revision: "r1".into(),
            at: 1,
            contents: BTreeSet::from([block.into()]),
        };
        let log = [
            entry("d", Verdict::Rejected, "own"),
            entry("d", Verdict::Accepted, "other"),
            entry("x", Verdict::Rejected, "unrelated"),
        ];
        let cited = [String::from("new")];
        let actual = |v, analysed| {
            verdict_contents("d", v, analysed, &log, &cited)
                .into_iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
        };
        assert_eq!(actual(Verdict::Acknowledged, true), ["own"]);
        assert_eq!(actual(Verdict::Acknowledged, false), ["new", "own"]);
        assert_eq!(actual(Verdict::Accepted, false), ["new"]);
    }
}
