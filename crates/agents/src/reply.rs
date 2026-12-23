//! What a session reads of its gesture, pure (ST-44 RG-ST44-3.1, 3.2, 3.5).

use anvil_core::StoredStatus;

use crate::exec::outcome_unknown_since_go;
use crate::key::strip_control;
use crate::pilot::{CopyState, Facts, Outcome, Unreadable};

/// `(session, tool, copy)`: the identity at deposit, or the one a reader declares.
#[derive(Debug, Clone, Copy)]
pub struct Carrier<'a> {
    pub session: &'a str,
    pub tool: &'a str,
    pub copy: &'a str,
}

/// RG-ST44-3.1: equality of the three components after control stripping.
pub fn allowed(gesture: &Carrier, reader: &Carrier) -> bool {
    let same = |a: &str, b: &str| strip_control(a) == strip_control(b);
    same(gesture.session, reader.session)
        && same(gesture.tool, reader.tool)
        && same(gesture.copy, reader.copy)
}

/// The closed word set (INV-ST44-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Waiting,
    Authorized,
    Stale,
    Executing,
    Answered,
    Done,
    SentBack,
    Withdrawn,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Authorized => "authorized",
            Self::Stale => "stale",
            Self::Executing => "executing",
            Self::Answered => "answered",
            Self::Done => "done",
            Self::SentBack => "sent_back",
            Self::Withdrawn => "withdrawn",
        }
    }
}

pub const NEXT_WAITING: &str = "the pilot has not answered; continue other work or end your turn";
pub const NEXT_AUTHORIZED: &str = "go given; run it with agents gesture run --gesture <id>";
pub const NEXT_UNKNOWN: &str = "the last run's outcome is unknown or unreadable: do not run it again; the pilot checks the live state, or withdraws the go and gives a new one";
pub const NEXT_EXECUTING: &str = "running; read again later";
pub const NEXT_LOST: &str =
    "the run's process is gone and its outcome was lost; run agents exec recover";
pub const NEXT_DONE: &str = "nothing to do";
pub const NEXT_SENT_BACK: &str =
    "the pilot sent this to you: do it, then run agents gesture resolve";
pub const NEXT_WITHDRAWN: &str = "the gesture is gone; deposit again if still needed";
pub const NEXT_REDEPOSIT: &str =
    "deposit it again from your current head (same deposit command); the pilot will give a new go";
pub const NEXT_COMMIT: &str = "commit or revert your changes to tracked files, then deposit it again from your current head; the pilot will give a new go";
pub const NEXT_RESTORE: &str = "the working copy is missing: restore it, or deposit from another copy; the pilot will give a new go";
pub const NEXT_RETARGETED: &str = "the pull request now merges into another branch: put it back, or wait for the pilot, who will give a new go";
pub const NEXT_PUSHED: &str = "the pull request has another head than the one the go was given for: wait for the pilot, who will give a new go";

fn stale_next(reason: &str) -> &'static str {
    match reason {
        "tracked_modified" => NEXT_COMMIT,
        "copy_missing" => NEXT_RESTORE,
        "target_moved" => NEXT_RETARGETED,
        "pr_head_moved" => NEXT_PUSHED,
        _ => NEXT_REDEPOSIT,
    }
}

/// What the wiring found of the copy, for an authorized gesture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyCheck {
    Skipped,
    Read(CopyState),
    Unreadable(String),
}

impl From<Result<CopyState, Unreadable>> for CopyCheck {
    fn from(r: Result<CopyState, Unreadable>) -> Self {
        r.map_or_else(|Unreadable(why)| Self::Unreadable(why), Self::Read)
    }
}

/// One reading: the state, the facts of that state, one `next` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub state: State,
    /// Stale only: `head_moved`, `gesture_changed`, `tracked_modified`, `copy_missing`,
    /// `target_moved`, `pr_head_moved`, `origin_changed`.
    pub reason: Option<String>,
    pub seen_head: Option<String>,
    /// Answered only: `(key, label)`.
    pub answer: Option<(String, String)>,
    pub note: Option<String>,
    pub started: Option<i64>,
    pub authorized_at: Option<i64>,
    pub blocked: bool,
    pub outcome: Option<Outcome>,
    pub warnings: Vec<String>,
    pub next: String,
}

/// RG-ST37-2.2: a run whose process is gone says what to do (read-only, nothing is written).
pub fn mark_lost(r: &mut Reading, lost: bool) {
    if lost && r.state == State::Executing {
        r.next = NEXT_LOST.into();
    }
}

/// The copy matters only for an authorized "to authorize" gesture (row 7).
pub fn needs_copy(f: &Facts) -> bool {
    f.ext.authorized.is_some() && f.ext.form == "authorize"
}

/// RG-ST44-3.2: the first matching row wins.
pub fn reading(f: &Facts, copy: &CopyCheck) -> Reading {
    let (item, ext) = (f.item, f.ext);
    let mut r = Reading {
        state: State::Waiting,
        reason: None,
        seen_head: None,
        answer: None,
        note: None,
        started: None,
        authorized_at: ext.authorized.as_ref().map(|a| a.at),
        blocked: !f.playable,
        outcome: ext.last_outcome.clone(),
        warnings: ext
            .unreadable
            .iter()
            .map(|n| format!("{n} unreadable"))
            .collect(),
        next: NEXT_WAITING.into(),
    };
    let live = live_reason(f, copy);
    let (state, next) = if item.stored == StoredStatus::Deleted {
        (State::Withdrawn, NEXT_WITHDRAWN.to_string())
    } else if item.stored == StoredStatus::Done {
        match &item.chosen {
            Some(key) => {
                let label = item.options.iter().find(|(k, _)| k == key);
                r.answer = Some((
                    key.clone(),
                    label.map(|(_, l)| l.clone()).unwrap_or_default(),
                ));
                (State::Answered, format!("continue with option {key}"))
            }
            None => (State::Done, NEXT_DONE.into()),
        }
    } else if item.recipient == anvil_core::Recipient::Agent {
        r.note = ext
            .sent_back
            .as_ref()
            .map(|s| s.note.clone())
            .filter(|n| !n.is_empty());
        (State::SentBack, NEXT_SENT_BACK.into())
    } else if ext.executing {
        r.started = ext.started;
        (State::Executing, NEXT_EXECUTING.into())
    } else if let Some(s) = &ext.stale {
        r.reason = Some(s.reason.clone());
        r.seen_head = Some(s.seen_head.clone()).filter(|h| !h.is_empty());
        (State::Stale, stale_next(&s.reason).into())
    } else if let Some((reason, seen)) = live {
        r.seen_head = Some(seen).filter(|h| !h.is_empty());
        r.reason = Some(reason.into());
        (State::Stale, stale_next(reason).into())
    } else if ext.authorized.is_some() {
        if let CopyCheck::Unreadable(why) = copy {
            r.warnings.push(format!("copy not checked ({why})"));
        }
        let next = if outcome_unknown_since_go(ext) {
            NEXT_UNKNOWN
        } else {
            NEXT_AUTHORIZED
        };
        (State::Authorized, next.into())
    } else {
        (State::Waiting, NEXT_WAITING.into())
    };
    r.state = state;
    r.next = next;
    r
}

/// Row 7: `(reason, seen head)` when an authorization no longer holds.
fn live_reason(f: &Facts, copy: &CopyCheck) -> Option<(&'static str, String)> {
    let a = f.ext.authorized.as_ref()?;
    if f.ext.form != "authorize" {
        return None;
    }
    if a.fingerprint != f.ext.fingerprint {
        return Some(("gesture_changed", String::new()));
    }
    match copy {
        CopyCheck::Read(state) => state.stale(),
        _ => None,
    }
}
