//! The one merge verdict and its overrides (ST-223 RG-19, 21). Pure: the wiring reads the facts.

use crate::lineage::{Carrier, Outstanding};
use crate::review::State;

/// `Err` says why the fact cannot be read: refused, no override.
pub type Read<T> = Result<T, String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cycle {
    NoWorkItem,
    Item {
        /// Texts of the refusals of the cycle gate.
        refusals: Vec<String>,
        /// A mandatory check has no source.
        checks_absent: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ran {
    /// No result at this head.
    NotRun,
    /// Why: failed, drifted, vacuous or missing.
    Failed(String),
    Passed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub outcome: Ran,
}

/// The report against the required profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Analysis {
    Complete,
    Partial(String),
    Unavailable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reviewed {
    pub id: String,
    pub importance: String,
    pub state: State,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub cycle: Read<Cycle>,
    /// What differs from the report the pilot saw, in words.
    pub outdated: Read<Vec<String>>,
    pub rejections: Outstanding,
    /// Names of the violated, then of the weakened invariants.
    pub invariants: Read<(Vec<String>, Vec<String>)>,
    /// Empty: Anvil knows no check (`absent`).
    pub laws: Read<Vec<Check>>,
    pub tests: Read<Vec<Check>>,
    pub analysis: Read<Analysis>,
    /// The decisions, and how many questions on lines are open: one on a decision is in its state.
    pub review: Read<(Vec<Reviewed>, usize)>,
    /// Lines or facts nobody explains: in a Full zone, then elsewhere.
    pub residuals: Read<(u32, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Ok,
    Warning,
    Refused,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    pub code: String,
    pub text: String,
    pub level: Level,
    pub override_allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub dimension: &'static str,
    pub reasons: Vec<Reason>,
}

impl Row {
    /// The worst of its reasons, `Ok` without any.
    pub fn state(&self) -> Level {
        let levels = self.reasons.iter().map(|r| r.level);
        levels.max().unwrap_or(Level::Ok)
    }
}

/// RG-19: one row per dimension, in the order of the matrix.
pub fn merge_verdict(f: &Facts) -> Vec<Row> {
    let unanalysed = matches!(f.analysis, Ok(Analysis::Unavailable(_)));
    let not_analysed = |dimension, text: &str| Row {
        dimension,
        reasons: vec![warning("not_analysed", text)],
    };
    vec![
        read("cycle", "the state of the work item", &f.cycle, cycle),
        read(
            "freshness",
            "whether the report is current",
            &f.outdated,
            |all| {
                let out = |why: &String| refused("report_out_of_date", why.clone());
                all.iter().map(out).collect()
            },
        ),
        Row {
            dimension: "rejections",
            reasons: rejections(&f.rejections),
        },
        read("invariants", "the invariants", &f.invariants, invariants),
        read("laws", "the laws", &f.laws, |all| {
            checks("law", all, overridable)
        }),
        read("tests", "the tests", &f.tests, |all| {
            checks("test", all, warning)
        }),
        read("analysis", "the analysis", &f.analysis, analysis),
        if unanalysed {
            not_analysed("review", "There is no analysis, so no decision to review.")
        } else {
            read("review", "the review", &f.review, review)
        },
        if unanalysed {
            not_analysed(
                "residuals",
                "There is no analysis, so unexplained changes are not counted.",
            )
        } else {
            read(
                "residuals",
                "the unexplained changes",
                &f.residuals,
                residuals,
            )
        },
    ]
}

/// A refusal no override lifts.
fn refused(code: &str, text: impl Into<String>) -> Reason {
    Reason {
        code: code.into(),
        text: text.into(),
        level: Level::Refused,
        override_allowed: false,
    }
}

fn overridable(code: &str, text: impl Into<String>) -> Reason {
    Reason {
        override_allowed: true,
        ..refused(code, text)
    }
}

fn warning(code: &str, text: impl Into<String>) -> Reason {
    Reason {
        level: Level::Warning,
        ..refused(code, text)
    }
}

/// The row of a fact that may not be readable.
fn read<T>(
    dimension: &'static str,
    what: &str,
    fact: &Read<T>,
    reasons: impl FnOnce(&T) -> Vec<Reason>,
) -> Row {
    let unreadable = |why: &String| {
        let code = format!("{dimension}_unreadable");
        vec![refused(&code, format!("Could not read {what}: {why}."))]
    };
    Row {
        dimension,
        reasons: fact.as_ref().map_or_else(unreadable, reasons),
    }
}

fn cycle(cycle: &Cycle) -> Vec<Reason> {
    let Cycle::Item {
        refusals,
        checks_absent,
    } = cycle
    else {
        return vec![warning(
            "no_work_item",
            "No work item names this pull request as its review: no cycle was checked.",
        )];
    };
    let refusal = |why: &String| refused("cycle_refused", why.clone());
    let absent =
        checks_absent.then(|| warning("checks_absent", "A mandatory check has no source."));
    refusals.iter().map(refusal).chain(absent).collect()
}

fn rejections(rejections: &Outstanding) -> Vec<Reason> {
    let carriers = match rejections {
        Outstanding::Known(carriers) => carriers,
        Outstanding::Unknown(why) => {
            let text = format!("Could not tell which rejections are still open: {why}.");
            return vec![refused("rejections_unknown", text)];
        }
    };
    let reason = |carrier: &Carrier| match carrier {
        Carrier::Decision(id) => refused(
            "rejection_outstanding",
            format!("Decision {id} carries a rejection you have not cleared."),
        ),
        Carrier::Withdrawn(id) => refused(
            "rejection_outstanding",
            format!(
                "Decision {id} is no longer in the report, \
                 but its rejection stands until you acknowledge it."
            ),
        ),
        Carrier::Objection(id) => refused(
            "objection_open",
            format!("Your earlier rejection {id} has not been examined again."),
        ),
    };
    carriers.iter().map(reason).collect()
}

fn invariants((violated, weakened): &(Vec<String>, Vec<String>)) -> Vec<Reason> {
    let violated = violated.iter().map(|name| {
        let text = format!("The invariant {name} is violated.");
        overridable("invariant_violated", text)
    });
    let weakened = weakened.iter().map(|name| {
        let text = format!("The invariant {name} is weakened.");
        warning("invariant_weakened", text)
    });
    violated.chain(weakened).collect()
}

/// Laws and tests; they differ by how much a check without result weighs.
fn checks(noun: &str, all: &[Check], not_run: fn(&str, String) -> Reason) -> Vec<Reason> {
    if all.is_empty() {
        let text = format!("Anvil knows no {noun} for this change.");
        return vec![warning(&format!("{noun}s_absent"), text)];
    }
    let reason = |Check { name, outcome }: &Check| match outcome {
        Ran::NotRun => {
            let text = format!("The {noun} {name} has no result at this head.");
            Some(not_run(&format!("{noun}_not_run"), text))
        }
        Ran::Failed(why) => {
            let text = format!("The {noun} {name} does not pass: {why}.");
            Some(overridable(&format!("{noun}_failed"), text))
        }
        Ran::Passed => None,
    };
    all.iter().filter_map(reason).collect()
}

fn analysis(analysis: &Analysis) -> Vec<Reason> {
    match analysis {
        Analysis::Complete => vec![],
        Analysis::Partial(why) => {
            let text = format!("The analysis is incomplete: {why}.");
            vec![overridable("analysis_partial", text)]
        }
        Analysis::Unavailable(why) => {
            let text = format!("There is no analysis of this change: {why}.");
            vec![overridable("analysis_unavailable", text)]
        }
    }
}

/// A rejected decision is left to the rejections row.
fn review((decisions, open): &(Vec<Reviewed>, usize)) -> Vec<Reason> {
    let reason = |d: &Reviewed| {
        let id = &d.id;
        match d.state {
            State::Stale => Some(overridable(
                "decision_stale",
                format!("Decision {id} changed since your verdict."),
            )),
            State::ClarificationRequested => Some(overridable(
                "clarification_open",
                format!("Decision {id} is waiting for a clarification."),
            )),
            State::ToReview if d.importance == "high" => Some(overridable(
                "high_not_accepted",
                format!("Decision {id} is of high importance and is not accepted."),
            )),
            State::ToReview => Some(warning(
                "to_review",
                format!("Decision {id} has not been reviewed."),
            )),
            State::Accepted | State::Rejected => None,
        }
    };
    let waiting = (*open != 0).then(|| {
        let text = format!("Requests still waiting for an answer: {open}.");
        overridable("request_open", text)
    });
    decisions.iter().filter_map(reason).chain(waiting).collect()
}

fn residuals(&(full, elsewhere): &(u32, u32)) -> Vec<Reason> {
    let full = (full != 0).then(|| {
        let text = format!("Unexplained lines or facts in a fully reviewed zone: {full}.");
        overridable("unexplained_full_zone", text)
    });
    let elsewhere = (elsewhere != 0).then(|| {
        let text = format!("Unexplained lines or facts elsewhere: {elsewhere}.");
        warning("unexplained", text)
    });
    full.into_iter().chain(elsewhere).collect()
}

pub fn merges(rows: &[Row]) -> bool {
    rows.iter().all(|r| r.state() != Level::Refused)
}

/// What an override is bound to (RG-21, D-8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub head: String,
    pub report: String,
    pub version: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Override {
    pub bound: Bound,
    pub codes: Vec<String>,
    pub reason: String,
}

/// Every code names a refusal of `rows` that allows it, and there is at least one.
pub fn override_allowed(rows: &[Row], codes: &[String]) -> bool {
    let allows = |code: &String| {
        let mut named = rows
            .iter()
            .flat_map(|r| &r.reasons)
            .filter(|r| r.level == Level::Refused && r.code == *code)
            .peekable();
        named.peek().is_some() && named.all(|r| r.override_allowed)
    };
    !codes.is_empty() && codes.iter().all(allows)
}

/// `rows` with the refusals `o` names turned into warnings; unchanged when it is bound to anything
/// else than `now`.
pub fn lift(mut rows: Vec<Row>, o: Option<&Override>, now: &Bound) -> Vec<Row> {
    let Some(o) = o.filter(|o| o.bound == *now) else {
        return rows;
    };
    for r in rows.iter_mut().flat_map(|r| &mut r.reasons) {
        if r.level == Level::Refused && r.override_allowed && o.codes.contains(&r.code) {
            r.level = Level::Warning;
            r.override_allowed = false;
        }
    }
    rows
}
