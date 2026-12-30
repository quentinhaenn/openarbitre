//! A delegated work item runs its cycle by itself (ST-252 RG-252-8): what follows a run that
//! ended without handing the phase over. Pure: no store, no clock, no session read.

use crate::provider::RunEnd;

/// Rounds of a phase the system may reopen under a delegation (RG-252-3).
pub const MAX_ROUNDS: u32 = 3;
/// Continuations the machine may queue for one session (RG-252-8).
pub const MAX_CONTINUED: u32 = 2;

/// What the machine does after a run ended without handing the phase over (RG-252-8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    Nothing,
    Continue,
    Hold(&'static str),
}

/// The continuations already queued for a session (RG-252-8).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Continued {
    pub sent: u32,
    /// The last continuation failed or is unconfirmed.
    pub last_lost: bool,
}

/// The row of RG-252-8 that holds, first that holds; RG-253-5 adds the budget row after the
/// quota row and before the runs row. Stub: the coder reads `budget_spent`; the row is
/// ignored whatever its value.
pub fn after_run(
    end: RunEnd,
    continued: Continued,
    stopped_by_pilot: bool,
    waiting: bool,
    budget_spent: bool,
) -> After {
    let _ = budget_spent;
    if end == RunEnd::Working || waiting {
        return After::Nothing;
    }
    if stopped_by_pilot {
        return After::Hold("stopped");
    }
    if end == RunEnd::Quota {
        return After::Hold("quota");
    }
    if continued.sent >= MAX_CONTINUED || (continued.sent > 0 && continued.last_lost) {
        return After::Hold("runs");
    }
    After::Continue
}

/// The key of a continuation push: the session and its number of runs (RG-252-8).
pub fn continue_key(session: &str, run: u32) -> String {
    format!("continue:{session}:{run}")
}

/// The run a continuation key was queued for, `None` for another key (RG-252-8).
pub fn continue_run(key: &str) -> Option<u32> {
    key.strip_prefix("continue:")?
        .rsplit_once(':')?
        .1
        .parse()
        .ok()
}
