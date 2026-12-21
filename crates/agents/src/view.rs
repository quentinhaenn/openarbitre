//! The blocking view of a work item, pure (ST-217, RG-217-1..25). Contract: `docs/contract/ST-217.md`.
//! Specs: `.ctdd/stories/ST-217/02_specs.md`. Skeleton: bodies are `todo!()` until phase 7.

use std::collections::BTreeSet;

use crate::chantier::Chantier;
use crate::reconcile::Prereq;

/// The closed list of conditions, in priority order (RG-217-6). `waiting_external` is last: a
/// normal wait never leads over another condition.
pub const CONDITIONS: [&str; 20] = [
    "ended",
    "merged_outside",
    "rejection_outstanding",
    "rejection_unknown",
    "pr_patch_changed",
    "waiting_pilot",
    "session_lost",
    "launch_refused",
    "launch_pending",
    "no_live_session",
    "observation_unavailable",
    "limit_until",
    "request_open",
    "delivery_failed",
    "prerequisite_open",
    "prerequisite_abandoned",
    "prerequisite_not_started",
    "law_changed_since_plan",
    "working",
    "waiting_external",
];

/// The review's state as the wiring read it (RG-217-15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrState {
    #[default]
    NoReview,
    Open,
    Merged,
    Unreadable,
}

/// A session record's lifecycle; `Released` records are kept (RG-217-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Life {
    Reserved,
    Running,
    Ended,
    Lost,
    Released,
}

/// A session record of the work item's project scope, any attempt (RG-217-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordFact {
    pub id: String,
    pub attempt: Option<u32>,
    pub life: Life,
    pub started_at: Option<u64>,
    pub lost_since: Option<u64>,
    pub observation_since: Option<u64>,
    pub has_ref: bool,
    pub adopted: bool,
}

/// The stored refusal, already valid for the current attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalFact {
    pub id: String,
    pub transient: bool,
    pub at: u64,
    pub not_before: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitFact {
    pub until: u64,
    pub since: Option<u64>,
}

/// A fact that holds an optional start time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Since {
    pub since: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejections {
    Absent,
    Unknown {
        since: Option<u64>,
    },
    Known {
        ids: Vec<String>,
        since: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrereqFact {
    pub story: String,
    pub kind: Prereq,
}

/// Every fact the view reads. No `Default`: `later_absent` is the one constructor (AD-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts<'a> {
    pub now: u64,
    pub name: &'a str,
    pub rec: &'a Chantier,
    pub records: &'a [RecordFact],
    pub refusal: Option<RefusalFact>,
    pub pr: PrState,
    pub patch_changed: Option<Since>,
    pub rejections: Rejections,
    pub limit: Option<LimitFact>,
    pub request_open: Option<Since>,
    pub delivery_failed: Option<Since>,
    pub prerequisites: Vec<PrereqFact>,
    pub law_changed_since_plan: bool,
    /// A persisted wait on an external event (future, not built): absent today.
    pub wait: Option<Since>,
    pub question_open: bool,
    pub digest: &'a str,
}

impl<'a> Facts<'a> {
    /// Every fact a later story supplies at its absent value (RG-217-6).
    pub fn later_absent(
        name: &'a str,
        rec: &'a Chantier,
        records: &'a [RecordFact],
        now: u64,
        digest: &'a str,
    ) -> Self {
        Self {
            now,
            name,
            rec,
            records,
            refusal: None,
            pr: PrState::NoReview,
            patch_changed: None,
            rejections: Rejections::Absent,
            limit: None,
            request_open: None,
            delivery_failed: None,
            prerequisites: Vec::new(),
            law_changed_since_plan: false,
            wait: None,
            question_open: false,
            digest,
        }
    }
}

/// The leading condition (RG-217-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocking {
    pub condition: &'static str,
    pub owner: String,
    pub since: Option<u64>,
    pub until: Option<u64>,
    pub detail: Vec<&'static str>,
}

/// The last history entry (RG-217-2); `rev` is `history.len()`. All values observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastTransition {
    pub rev: u64,
    pub kind: String,
    pub phase: String,
    pub by: String,
    pub at: u64,
}

/// What a call must carry that only the engine knows (RG-217-3): eight optional members.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Expects {
    pub chantier: Option<String>,
    pub id: Option<String>,
    pub phase: Option<String>,
    pub rev: Option<u64>,
    pub digest: Option<String>,
    pub confirm: Option<bool>,
    pub extend_cap: Option<String>,
    pub answer: Option<String>,
}

/// One offered gesture (RG-217-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerbRow {
    pub action: String,
    pub label: String,
    pub name: &'static str,
    pub option: String,
    pub enabled: bool,
    pub reason: &'static str,
    pub takes_note: bool,
    pub confirm: bool,
    pub expects: Expects,
}

/// `other_actions` is added by PR B.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub blocking: Option<Blocking>,
    pub last_transition: Option<LastTransition>,
    pub attempt: u32,
    pub actions: Vec<VerbRow>,
}

pub fn view(_f: &Facts) -> View {
    todo!("ST-217 T-3")
}

/// Every raised condition, order of `CONDITIONS`, no skipping, no leading.
pub fn raised(_f: &Facts) -> Vec<&'static str> {
    todo!("ST-217 T-2")
}

// The helpers below are used once the bodies above exist (T-2..T-4): drop the allows then.

#[allow(dead_code)]
struct Raised {
    since: Option<u64>,
    owner: String,
    until: Option<u64>,
}

#[allow(dead_code)]
fn cond(_i: usize, _f: &Facts) -> Option<Raised> {
    todo!("ST-217 T-2")
}

#[allow(dead_code)]
fn holder<'a>(_f: &'a Facts) -> Option<&'a RecordFact> {
    todo!("ST-217 T-2")
}

#[allow(dead_code)]
fn skipped(_f: &Facts, _raised: &[&'static str]) -> bool {
    todo!("ST-217 T-3")
}

#[allow(dead_code)]
fn cited(_rec: &Chantier) -> BTreeSet<String> {
    todo!("ST-217 T-3")
}

#[allow(dead_code)]
fn last_transition(_rec: &Chantier) -> Option<LastTransition> {
    todo!("ST-217 T-3")
}

#[allow(dead_code)]
fn w_actions(_f: &Facts) -> Vec<VerbRow> {
    todo!("ST-217 T-4")
}
