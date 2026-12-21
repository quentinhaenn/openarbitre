//! Recovery rules, pure: owed launches, refusal classes, `plan_reconcile` (ST-216, RG-216-3 to
//! 7, 11, 22, 23). Specs: `.ctdd/stories/ST-216/02_specs.md`.

use crate::chantier::Chantier;
use crate::session::{Lifecycle, State};

/// A transient refusal tried this many times is not retried by the system (RG-216-6, DA-6).
pub const MAX_TRIES: u32 = 10;

/// RG-216-3: the attempt a launch is owed for. `holders` = the `attempt` of every session record
/// of the work item (released included).
pub fn owed(_c: &Chantier, _holders: &[Option<u32>]) -> Option<u32> {
    todo!("ST-216 T-2")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prereq {
    Finished,
    Open,
    Abandoned,
    NotStarted,
}

/// RG-216-22: the state of a dependency's work item (`None` = no record).
pub fn prerequisite(_dep: Option<&Chantier>) -> Prereq {
    todo!("ST-216 T-2")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionCheck {
    Ok,
    Missing,
    Unexpected,
}

/// RG-216-11: `pointer` is the stored decision item id, `pointer_open` whether that item is open.
pub fn decision_check(_c: &Chantier, _pointer: &str, _pointer_open: bool) -> DecisionCheck {
    todo!("ST-216 T-2")
}

/// A session record as `resume_sessions` reads it (non-released records of the work item).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldRec {
    pub id: String,
    pub attempt: Option<u32>,
    pub lifecycle: Lifecycle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    Free,
    Live,
    Lost(String),
}

/// RG-216-23: any `Lost` wins; then a live record of the `current` attempt; else free.
pub fn resume_sessions(_records: &[HeldRec], _current: u32) -> Held {
    todo!("ST-216 T-3")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Transient,
    Terminal,
}

/// RG-216-5: closed table, any other id is terminal.
pub fn class_of(_id: &str) -> Class {
    todo!("ST-216 T-4")
}

/// RG-216-6: `min(10_000 * 2^(tries-1), 300_000)` ms, no overflow.
pub fn backoff_ms(_tries: u32) -> u64 {
    todo!("ST-216 T-4")
}

/// The `launch_refused_*` fields of a work item (RG-216-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRefusal {
    pub id: String,
    pub message: String,
    pub at: u64,
    pub attempt: u32,
    pub tries: u32,
    /// Transient only.
    pub not_before: Option<u64>,
    pub cause: String,
}

impl StoredRefusal {
    /// Served only for the current attempt with no holder; `session_lost` also needs `any_lost`.
    pub fn valid_for(&self, _current: u32, _holders: &[Option<u32>], _any_lost: bool) -> bool {
        todo!("ST-216 T-4")
    }

    /// The refusal to store: `tries` counts on from `prev` for the same attempt and id.
    pub fn next(
        _prev: Option<&StoredRefusal>,
        _id: &str,
        _message: &str,
        _attempt: u32,
        _now: u64,
        _cause: &str,
    ) -> StoredRefusal {
        todo!("ST-216 T-4")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller {
    Pilot,
    System,
}

#[derive(Debug, Clone)]
pub struct ItemFacts {
    pub key: String,
    pub name: String,
    pub owed: Option<u32>,
    /// Already valid for the current attempt.
    pub refused: Option<StoredRefusal>,
    pub decision_ok: DecisionCheck,
    pub merged: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct SessionRow {
    pub id: String,
    pub chantier_key: String,
    pub lifecycle: Lifecycle,
    /// Reserved only.
    pub lease_free: Option<bool>,
    /// Reserved only: the launch marker is written (PD-11).
    pub launching: bool,
    pub has_tool_ref: bool,
    pub found_by_name: Option<String>,
    pub observation: State,
    pub fenced: bool,
    pub copy_in_use: bool,
}

#[derive(Debug, Clone)]
pub struct Facts {
    pub now: u64,
    pub caller: Caller,
    pub read_ok: bool,
    pub items: Vec<ItemFacts>,
    pub sessions: Vec<SessionRow>,
}

/// No variant appends a W entry (RG-216-12 by construction).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    MarkLost { session: String, why: String },
    UndoReserved { session: String },
    Adopt { session: String, tool_ref: String },
    StopFenced { session: String },
    Launch { chantier: String, attempt: u32 },
    Warn { chantier: String, id: String },
    MergedOutside { chantier: String },
}

/// RG-216-7: actions in the order of the rules 1 to 5, items by key, sessions by id.
pub fn plan_reconcile(_f: &Facts) -> Vec<Action> {
    todo!("ST-216 T-4")
}
