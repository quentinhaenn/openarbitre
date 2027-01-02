//! Recovery rules, pure: owed launches, refusal classes, `plan_reconcile` (ST-216, RG-216-3 to
//! 7, 11, 22, 23). Specs: `.ctdd/stories/ST-216/02_specs.md`.

use crate::chantier::{Chantier, End};
use crate::session::{Lifecycle, State};

/// A transient refusal tried this many times is not retried by the system (RG-216-6, DA-6).
pub const MAX_TRIES: u32 = 10;

/// RG-216-3: the attempt a launch is owed for. `holders` = the `attempt` of every session record
/// of the work item (released included).
pub fn owed(c: &Chantier, holders: &[Option<u32>]) -> Option<u32> {
    c.live().ok()?;
    let in_progress = c.phases[c.current()?].state == crate::chantier::State::InProgress;
    (in_progress && !holders.contains(&Some(c.attempt()))).then(|| c.attempt())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prereq {
    Finished,
    Open,
    Abandoned,
    NotStarted,
}

/// RG-216-22: the state of a dependency's work item (`None` = no record).
pub fn prerequisite(dep: Option<&Chantier>) -> Prereq {
    match dep.map(|c| c.end) {
        None => Prereq::NotStarted,
        Some(End::None) => Prereq::Open,
        Some(End::Abandoned) => Prereq::Abandoned,
        Some(_) => Prereq::Finished,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionCheck {
    Ok,
    Missing,
    Unexpected,
}

impl DecisionCheck {
    /// The warning id, `None` when fine.
    pub fn id(self) -> Option<&'static str> {
        match self {
            DecisionCheck::Ok => None,
            DecisionCheck::Missing => Some("decision_missing"),
            DecisionCheck::Unexpected => Some("decision_unexpected"),
        }
    }
}

/// RG-216-11: `pointer` is the stored decision item id, `pointer_open` whether that item is open.
pub fn decision_check(c: &Chantier, pointer: &str, pointer_open: bool) -> DecisionCheck {
    use crate::chantier::State as P;
    let open = !pointer.is_empty() && pointer_open;
    match c
        .current()
        .filter(|_| c.live().is_ok())
        .map(|i| c.phases[i].state)
    {
        Some(P::ToValidate) if !open => DecisionCheck::Missing,
        Some(P::ToValidate) | None => DecisionCheck::Ok,
        Some(_) if open => DecisionCheck::Unexpected,
        Some(_) => DecisionCheck::Ok,
    }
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
pub fn resume_sessions(records: &[HeldRec], current: u32) -> Held {
    if let Some(r) = records.iter().find(|r| r.lifecycle == Lifecycle::Lost) {
        return Held::Lost(r.id.clone());
    }
    let live = |r: &&HeldRec| r.lifecycle.live() && r.attempt == Some(current);
    if records.iter().any(|r| live(&r)) {
        Held::Live
    } else {
        Held::Free
    }
}

/// RG-216-25: the shared dry run of `resume`: `item` is `None` for a pseudo work item, `records`
/// are its non-released records. Reasons: `no_work_item`, `work_item_final`, `session_live`,
/// `session_lost`, `phase_not_resumable`. The phase part is `Chantier::decide_in("resume")`.
pub fn resume_guard(item: Option<&Chantier>, records: &[HeldRec]) -> Result<(), &'static str> {
    let c = item.ok_or("no_work_item")?;
    c.live().map_err(|_| "work_item_final")?;
    let held = resume_sessions(records, c.attempt());
    if matches!(held, Held::Lost(_)) {
        return Err("session_lost");
    }
    let idle = held == Held::Free;
    c.decide_in("resume", "", idle, None, 0)
        .map(drop)
        .map_err(|_| {
            let busy = c
                .current()
                .is_some_and(|i| c.phases[i].state == crate::chantier::State::InProgress);
            if busy {
                "session_live"
            } else {
                "phase_not_resumable"
            }
        })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Transient,
    Terminal,
}

/// RG-216-5: closed table, any other id is terminal; RG-254-21 (da A6): `machine_full` is
/// transient — room frees up between ticks — so the report row reads right and the owed launch
/// is retried (it is never stored against the item).
pub fn class_of(id: &str) -> Class {
    const TRANSIENT: [&str; 7] = [
        "session_cap_reached",
        "quota_economy",
        "copy_failed",
        "launch_failed",
        "launcher_cannot_launch",
        "launch_refused",
        crate::room::MACHINE_FULL,
    ];
    if TRANSIENT.contains(&id) {
        Class::Transient
    } else {
        Class::Terminal
    }
}

/// RG-216-6: `min(10_000 * 2^(tries-1), 300_000)` ms, no overflow.
pub fn backoff_ms(tries: u32) -> u64 {
    (10_000u64 << tries.saturating_sub(1).min(5)).min(300_000)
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
    /// The dependency a `story_blocked` refusal waits for, else empty (RG-217-37 A2).
    pub after: String,
}

impl StoredRefusal {
    /// The same refusal naming the dependency it waits for.
    pub fn with_after(self, after: &str) -> StoredRefusal {
        StoredRefusal {
            after: after.into(),
            ..self
        }
    }

    /// Served only for the current attempt with no holder; `session_lost` also needs `any_lost`.
    pub fn valid_for(&self, current: u32, holders: &[Option<u32>], any_lost: bool) -> bool {
        self.attempt == current
            && !holders.contains(&Some(current))
            && (self.id != "session_lost" || any_lost)
    }

    /// The refusal to store: `tries` counts on from `prev` for the same attempt and id.
    pub fn next(
        prev: Option<&StoredRefusal>,
        id: &str,
        message: &str,
        attempt: u32,
        now: u64,
        cause: &str,
    ) -> StoredRefusal {
        let tries = prev
            .filter(|p| p.attempt == attempt && p.id == id)
            .map_or(1, |p| p.tries.saturating_add(1));
        StoredRefusal {
            id: id.into(),
            message: message.into(),
            at: now,
            attempt,
            tries,
            not_before: (class_of(id) == Class::Transient).then(|| now + backoff_ms(tries)),
            cause: cause.into(),
            after: String::new(),
        }
    }
}

/// What the per-record session verbs read (RG-217-37 A1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionVerbFacts {
    pub lifecycle: Lifecycle,
    pub has_ref: bool,
    /// Set when the tool list was not read in time (RG-216-17); only a `Running` record keeps it.
    pub observation_since: Option<u64>,
}

/// `(action, Ok when enabled | Err(reason))`.
pub type Verb = (&'static str, Result<(), &'static str>);

/// RG-216-25, one guard for `session.list` and the view: `stop`, `declare_lost`,
/// `declare_ended`, in that order. Reasons: `not_running`, `observation_available`, `not_lost`.
pub fn session_verbs(f: &SessionVerbFacts) -> [Verb; 3] {
    let running = f.lifecycle == Lifecycle::Running;
    let gate = |ok: bool, why| if ok { Ok(()) } else { Err(why) };
    let ended = f.lifecycle == Lifecycle::Lost || (running && !f.has_ref);
    [
        ("stop", gate(running && f.has_ref, "not_running")),
        (
            "declare_lost",
            gate(running, "not_running")
                .and(gate(f.observation_since.is_some(), "observation_available")),
        ),
        ("declare_ended", gate(ended, "not_lost")),
    ]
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
    /// When the current attempt's launch became owed (RG-254-23, `room::owed_since`); absent
    /// sorts last in the wait order.
    pub owed_since: Option<u64>,
    /// Already valid for the current attempt.
    pub refused: Option<StoredRefusal>,
    pub decision_ok: DecisionCheck,
    pub merged: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct SessionRow {
    pub id: String,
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

/// RG-216-7: actions in the order of the rules 1 to 5, items by key, sessions by id; RG-254-23:
/// the owed launches are tried longest-waiting first, whatever the item name (`room::by_wait`).
pub fn plan_reconcile(f: &Facts) -> Vec<Action> {
    let mut sessions: Vec<&SessionRow> = f.sessions.iter().collect();
    sessions.sort_by(|a, b| a.id.cmp(&b.id));
    let mut items: Vec<&ItemFacts> = f.items.iter().collect();
    items.sort_by(|a, b| a.key.cmp(&b.key));
    let mut out = Vec::new();
    for s in &sessions {
        if s.lifecycle == Lifecycle::Reserved && s.lease_free == Some(true) {
            let session = s.id.clone();
            out.push(if s.launching {
                Action::MarkLost {
                    session,
                    why: "launcher_died".into(),
                }
            } else {
                Action::UndoReserved { session }
            });
        }
    }
    for s in &sessions {
        let adoptable = s.lifecycle == Lifecycle::Lost
            || (s.lifecycle == Lifecycle::Running && !s.has_tool_ref);
        if let (true, true, Some(tool_ref)) = (f.read_ok, adoptable, &s.found_by_name) {
            out.push(Action::Adopt {
                session: s.id.clone(),
                tool_ref: tool_ref.clone(),
            });
        }
    }
    for s in &sessions {
        let stop = s.lifecycle == Lifecycle::Running && s.fenced && s.has_tool_ref;
        if stop && s.observation == State::Inactive && !s.copy_in_use {
            out.push(Action::StopFenced {
                session: s.id.clone(),
            });
        }
    }
    // RG-254-23: the owed launches in wait order (longest-waiting first, ties by key; the
    // stub of `room::by_wait` is the name order, so nothing changes yet).
    let mut launch_order: Vec<&ItemFacts> =
        items.iter().filter(|i| i.owed.is_some()).copied().collect();
    launch_order
        .sort_by(|a, b| crate::room::by_wait((&a.key, a.owed_since), (&b.key, b.owed_since)));
    for i in launch_order {
        let Some(attempt) = i.owed else { continue };
        let go = f.caller == Caller::Pilot
            || i.refused.as_ref().is_none_or(|r| {
                class_of(&r.id) == Class::Transient
                    && r.tries < MAX_TRIES
                    && f.now >= r.not_before.unwrap_or(0)
            });
        if go {
            out.push(Action::Launch {
                chantier: i.key.clone(),
                attempt,
            });
        }
    }
    for i in &items {
        if let Some(id) = i.decision_ok.id() {
            out.push(Action::Warn {
                chantier: i.key.clone(),
                id: id.into(),
            });
        }
    }
    for i in items.iter().filter(|i| i.merged == Some(true)) {
        out.push(Action::MergedOutside {
            chantier: i.key.clone(),
        });
    }
    out
}
