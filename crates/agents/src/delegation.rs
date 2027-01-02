//! A delegated work item runs its cycle by itself (ST-252 RG-252-8): what follows a run that
//! ended without handing the phase over. Pure: no store, no clock, no session read.

use crate::provider::RunEnd;

/// Rounds of a phase the system may reopen under a delegation (RG-252-3).
pub const MAX_ROUNDS: u32 = 3;
/// Continuations the machine may queue for one session (RG-252-8).
pub const MAX_CONTINUED: u32 = 2;

/// The class of an ended run that handed nothing over (RG-253-11): why it ended, read from
/// the facts the wiring can read. Only `Reasoning` and `Red` count as a failed pass towards
/// the next tier; `Unknown` never escalates and never holds by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// The provider or the network failed (end `Failed`).
    Transport,
    /// The provider's quota ended the run (end `Quota`).
    Quota,
    /// A call the mandate needed was refused (a denied Anvil action or file write).
    Permission,
    /// The run's own limit cut it (end `Budget`): continues bounded, never a failed pass.
    Budget,
    /// The hand-over was refused for a sealed test.
    Red,
    /// It finished without the work (end `Finished`).
    Reasoning,
    /// What the report cannot tell.
    Unknown,
}

impl Class {
    /// The word of the class, as kept in the session record (RG-253-12).
    pub fn as_str(self) -> &'static str {
        match self {
            Class::Transport => "transport",
            Class::Quota => "quota",
            Class::Permission => "permission",
            Class::Budget => "budget",
            Class::Red => "red",
            Class::Reasoning => "reasoning",
            Class::Unknown => "unknown",
        }
    }

    /// The class of a stored word; an absent or unknown word reads `Unknown` (RG-253-12).
    pub fn parse(s: &str) -> Class {
        [
            Class::Transport,
            Class::Quota,
            Class::Permission,
            Class::Budget,
            Class::Red,
            Class::Reasoning,
        ]
        .into_iter()
        .find(|c| c.as_str() == s)
        .unwrap_or(Class::Unknown)
    }
}

/// Whether a denied-call warning names a call the mandate needed (RG-253-11): an Anvil action
/// (`mcp__anvil__`, `mcp_anvil.`) or a file write (`write_file`, `edit`). A denied shell or
/// grep call changes nothing: a good run carries several. The tool name is read as a word, so
/// `credited` never reads as `edit`.
pub fn needed_denial(text: &str) -> bool {
    let rest = text.strip_prefix("Tool call denied: ").unwrap_or(text);
    let name = rest.split(" (").next().unwrap_or(rest).trim();
    let leaf = name.rsplit('.').next().unwrap_or(name);
    name.starts_with("mcp__anvil__")
        || name.starts_with("mcp_anvil.")
        || matches!(leaf, "write_file" | "edit")
}

/// The class of an ended run that handed nothing over (RG-253-11), first row that holds:
/// a needed denial reads `Permission` before everything else, but not an end `Budget`: a run
/// cut by its own limit was working past the denial and reads `Budget`; a hand-over refused for a
/// sealed test (`not_compiling`, `not_run`, `test_not_green`) reads `Red` before the end
/// words; then the end words; `Interrupted`, `Undetermined` and `Working` read `Unknown`.
pub fn classify(end: RunEnd, denied: &[String], hand_over_refused: Option<&str>) -> Class {
    if end != RunEnd::Budget && denied.iter().any(|d| needed_denial(d)) {
        return Class::Permission;
    }
    if matches!(
        hand_over_refused,
        Some("not_compiling" | "not_run" | "test_not_green")
    ) {
        return Class::Red;
    }
    match end {
        RunEnd::Failed => Class::Transport,
        RunEnd::Quota => Class::Quota,
        RunEnd::Budget => Class::Budget,
        RunEnd::Finished => Class::Reasoning,
        _ => Class::Unknown,
    }
}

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
/// quota row and before the runs row; RG-253-12 reads the permission and quota rows from the
/// run's class (a quota end reads `quota` whatever the kept class, but a `permission` class
/// outranks it) and RG-253-13 adds the question row after the budget row and before the runs
/// row; RG-254-22 adds the machine row after the budget row and before the question row, the
/// verdict passed in as a fact the way `budget_spent` is (the `machine` parameter, appended
/// last so the existing call sites read unchanged but for the new argument).
// The rows are independent facts passed in one by one; the sealed tests call the function
// positionally, so the arguments stay flat (RG-254-22).
#[allow(clippy::too_many_arguments)]
pub fn after_run(
    end: RunEnd,
    continued: Continued,
    stopped_by_pilot: bool,
    push_pending: bool,
    budget_spent: bool,
    question_waiting: bool,
    class: Class,
    machine: Option<crate::room::Reason>,
) -> After {
    if end == RunEnd::Working || push_pending {
        return After::Nothing;
    }
    if stopped_by_pilot {
        return After::Hold("stopped");
    }
    if class == Class::Permission {
        return After::Hold("permission");
    }
    if end == RunEnd::Quota || class == Class::Quota {
        return After::Hold("quota");
    }
    if budget_spent {
        return After::Hold("budget");
    }
    // RG-254-22: the machine row, after the budget and before the question
    if machine.is_some() {
        return After::Hold("machine");
    }
    if question_waiting {
        return After::Hold("question");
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
