//! The one merge verdict and its overrides (ST-223 RG-19, 21). Pure: the wiring reads the facts.

use crate::lineage::Outstanding;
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
pub enum Outcome {
    /// No result at this head.
    NotRun,
    /// Why: failed, drifted, vacuous or missing.
    Failed(String),
    Passed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub outcome: Outcome,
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
    /// The decisions, and how many requests are open.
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
pub fn merge_verdict(_f: &Facts) -> Vec<Row> {
    todo!("T-4")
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
pub fn override_allowed(_rows: &[Row], _codes: &[String]) -> bool {
    todo!("T-4")
}

/// `rows` with the refusals `o` names turned into warnings; unchanged when it is bound to anything
/// else than `now`.
pub fn lift(_rows: Vec<Row>, _o: Option<&Override>, _now: &Bound) -> Vec<Row> {
    todo!("T-4")
}
