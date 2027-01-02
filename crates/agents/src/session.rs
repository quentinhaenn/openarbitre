//! Session rules, pure (ST-38a). Specs: `.ctdd/stories/ST-38a/02_specs.md`.

use crate::chantier::Chantier;
use crate::launcher::{Capability, Observation, ReadError};

/// Defaults of the settings (RG-ST38a-1.3, 2.1, 2.2, 2.5).
pub const N_SESSIONS: usize = 4;
pub const A_SESSION_MS: u64 = 30_000;
pub const P_SESSION_SECS: u64 = 10;
pub const T_READ_SECS: u64 = 8;
/// An unavailable observation is shown after this long without a good read (RG-216-17).
pub const D_OBSERVE_SECS: u64 = 300;
/// A listing may lag a fresh launch: `NotFound` is final only after this long (RG-216-30).
pub const D_LISTING_GRACE_SECS: u64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Active,
    WaitingPermission,
    Inactive,
    Stopped,
    NotFound,
    Unknown,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Active => "active",
            State::WaitingPermission => "waiting_permission",
            State::Inactive => "inactive",
            State::Stopped => "stopped",
            State::NotFound => "not_found",
            State::Unknown => "unknown",
        }
    }

    pub fn parse(s: &str) -> Option<State> {
        [
            State::Active,
            State::WaitingPermission,
            State::Inactive,
            State::Stopped,
            State::NotFound,
            State::Unknown,
        ]
        .into_iter()
        .find(|x| x.as_str() == s)
    }

    /// Whether the session is estimated to take memory (RG-254-21).
    // Stub: every live session.
    pub fn takes_memory(self) -> bool {
        !matches!(self, State::Inactive | State::Stopped | State::NotFound)
    }

    /// Counts toward the cap: anything not stopped or not found (`unknown` included).
    pub fn live(self) -> bool {
        !matches!(self, State::Stopped | State::NotFound)
    }
}

/// One observation of a session; `observed_at` is our reading time in ms (RG-ST38a-2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub state: State,
    pub observed_at: u64,
}

/// The report's state while fresh (age up to `a_session_ms` included), else `unknown`.
pub fn state_of(report: Option<&Report>, now: u64, a_session_ms: u64) -> State {
    match report {
        Some(r) if now.saturating_sub(r.observed_at) <= a_session_ms => r.state,
        _ => State::Unknown,
    }
}

/// State shown now from the stored last observation and the time of the last good read
/// (`read_at`). An ended session (stopped, not found) stays so; the others age (RG-ST38a-2.1).
pub fn state_now(
    stored: Option<State>,
    read_at: Option<u64>,
    now: u64,
    a_session_ms: u64,
) -> State {
    match stored {
        Some(s @ (State::Stopped | State::NotFound)) => s,
        _ => {
            let report = stored
                .zip(read_at)
                .map(|(state, observed_at)| Report { state, observed_at });
            state_of(report.as_ref(), now, a_session_ms)
        }
    }
}

/// State of one raw tool entry; `true` when the vocabulary is not known (rule "state vocabulary").
/// `stored` is the session's stored state (RG-254-26, da A5): stopped by Anvil and observed
/// idle reads stopped — never inactive again —, observed working reads working (a hand resume
/// that works again reads live), an unknown word reads stopped (never reactivate on an
/// unreadable word); absent from the listing reads as today (the caller skips).
pub fn map_observation(
    status: Option<&str>,
    state: Option<&str>,
    waiting_for: Option<&str>,
    stored: Option<State>,
) -> (State, bool) {
    let unknown = (State::Unknown, true);
    let mapped = if matches!(state, Some("stopped" | "failed")) {
        (State::Stopped, false)
    } else {
        match waiting_for {
            Some("permission prompt") => (State::WaitingPermission, false),
            Some(_) => unknown,
            None => match status {
                Some("busy") => (State::Active, false),
                Some("idle") => (State::Inactive, false),
                Some("waiting") | None => match state {
                    Some("blocked" | "done") => (State::Inactive, false),
                    _ => unknown,
                },
                Some(_) => unknown,
            },
        }
    };
    // RG-254-26: a session stopped by Anvil stays stopped — only a working observation reads
    // live again; anything else (idle, a permission prompt, an unreadable word) reads stopped.
    let working = matches!(mapped.0, State::Active | State::WaitingPermission);
    if stored == Some(State::Stopped) && !working {
        (State::Stopped, mapped.1)
    } else {
        mapped
    }
}

/// An alert of the poll (RG-ST38a-2.2, 2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alert {
    WaitingPermission,
    NotFound,
    /// The launch's role has no declaration (ST-38b RG-ST38b-1.4).
    RoleUndeclared,
    /// The model in use is not the role's (ST-38b RG-ST38b-1.5).
    ModelGap,
    /// A pushed reply waited `D_PUSH` (ST-38b RG-ST38b-3.6).
    ReplyUndelivered,
    /// A pushed reply failed `K_TRIES` times.
    ReplyFailed,
    /// The conversation ended on a usage-limit rejection (ST-43 RG-ST43-3.2); the stored text
    /// adds the lift time.
    LimitHit,
    /// The turn ended with nothing handed back (ST-194).
    EndedWithoutReturn,
    /// The ended session waits for the pilot's answer to its decision request (RG-253-13).
    QuestionWait,
}

impl Alert {
    pub fn as_str(self) -> &'static str {
        match self {
            Alert::WaitingPermission => "waiting for permission",
            Alert::NotFound => "session introuvable",
            Alert::RoleUndeclared => "role undeclared",
            Alert::ModelGap => "model gap",
            Alert::ReplyUndelivered => "reply not delivered",
            Alert::ReplyFailed => "reply failed",
            Alert::LimitHit => "limit hit",
            Alert::EndedWithoutReturn => "ended without returning",
            Alert::QuestionWait => "question waiting",
        }
    }
}

/// One alert per entry into the wait for the pilot's answer; leaving it re-arms (RG-253-13,
/// the once-only pattern of `alert_transition`). `(was, now)` gives the flag to store on the
/// session record and the alert to raise, if any.
pub fn question_wait(was: bool, now: bool) -> (bool, Option<Alert>) {
    (now, (!was && now).then_some(Alert::QuestionWait))
}

/// One alert per entry into a state; leaving it re-arms (`prev` = last observed state).
pub fn alert_transition(prev: Option<State>, new: State) -> Option<Alert> {
    match new {
        State::WaitingPermission if prev != Some(new) => Some(Alert::WaitingPermission),
        State::NotFound if prev != Some(new) => Some(Alert::NotFound),
        _ => None,
    }
}

/// ST-194: an idle session ended its turn with nothing returned (no submit, gesture or report);
/// a confined role or an orchestrator never raises it.
pub fn ended_without_return(
    state: State,
    confined: bool,
    orchestrator: bool,
    returned: bool,
) -> bool {
    state == State::Inactive && !confined && !orchestrator && !returned
}

/// A refusal of a start: stable error id and message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub id: &'static str,
    pub message: String,
}

fn refused(id: &'static str, message: &str) -> Refused {
    Refused {
        id,
        message: message.into(),
    }
}

/// Steps 1 and 2 of RG-ST38a-1.1 plus the downgrade guard of RG-ST38a-1.5.
pub fn check_start(
    caps: &[Capability],
    sandbox: bool,
    caller_sandboxed: bool,
) -> Result<(), Refused> {
    let has = |c| caps.contains(&c);
    if !has(Capability::Launch) {
        return Err(refused(
            "launcher_cannot_launch",
            "this tool cannot start sessions",
        ));
    }
    if sandbox && !has(Capability::Restrict) {
        return Err(refused(
            "sandbox_unsupported",
            "this tool cannot restrict a session",
        ));
    }
    if caller_sandboxed && !sandbox {
        return Err(refused(
            "sandbox_downgrade",
            "a sandboxed session cannot start one without sandbox",
        ));
    }
    Ok(())
}

/// Step 3 of RG-ST38a-1.1: `live` sessions of the chantier against `n_sessions`.
pub fn check_cap(live: usize, n_sessions: usize) -> Result<(), Refused> {
    if live >= n_sessions {
        return Err(refused(
            "session_cap_reached",
            &format!("{live} live sessions in this chantier, the limit is {n_sessions}"),
        ));
    }
    Ok(())
}

/// What a deposit's identity claim comes to (RG-ST38a-1.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Identity {
    Verified,
    Mismatch,
    /// `ANVIL_SESSION` names no started session.
    Unstarted,
}

/// `stored` = digest of the started session named by the claim (`None` if none is);
/// `claimed` = digest of the token presented.
pub fn identify(stored: Option<&str>, claimed: Option<&str>) -> Identity {
    match (stored, claimed) {
        (None, _) => Identity::Unstarted,
        (Some(s), Some(c)) if s == c => Identity::Verified,
        _ => Identity::Mismatch,
    }
}

/// A rule that can only be reported, with its reason (RG-ST38a-3.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watched {
    pub rule: &'static str,
    pub reason: &'static str,
}

/// The one line a launch message gains for a launcher with `Capability::Memory` (ST-42 RG-ST42-4.2):
/// that the memory tools exist, nothing of their content.
pub const MEMORY_LINE: &str = "Anvil shares what this project knows through the `anvil kg` tools (search, read, context-for, node add, link); `anvil kg context-for` gives what is known around a file. As you work, record findings, decisions and conventions with `anvil kg node add`, linked to the files they concern.";

/// The launch message: the pilot's prompt, then the memory line when the launcher offers it. No
/// prompt, no message: the session is not given a task by this line alone.
pub fn launch_message(prompt: &str, memory: bool) -> Option<String> {
    match (prompt.is_empty(), memory) {
        (true, _) => None,
        (false, true) => Some(format!("{prompt}\n\n{MEMORY_LINE}")),
        (false, false) => Some(prompt.to_string()),
    }
}

/// Every rule whose capability the tool lacks, then "state vocabulary" while a value is unknown.
pub fn watched_rules(caps: &[Capability], vocabulary_unknown: bool, linked: bool) -> Vec<Watched> {
    let table = [
        (
            Capability::SendReply,
            "push of a reply",
            "the tool cannot be woken with a message: the read route (agents reply) is the only one",
        ),
        (
            Capability::Resume,
            "resume with link",
            "not offered by this tool yet",
        ),
        (
            Capability::ReplyToBusy,
            "reply to a busy session",
            "delivered when the session is idle or stopped, never while it works",
        ),
        (
            Capability::FreshReport,
            "freshness of the tool's own report",
            "the tool reports no timestamp: age is our reading time",
        ),
        (
            Capability::ModelEffective,
            "model in use",
            "the tool does not report it for this session",
        ),
        (
            Capability::Memory,
            "memory in the session",
            "the tool is not told about the memory tools: `anvil kg` stays available",
        ),
        (
            Capability::UsageReport,
            "usage readings",
            "not shown to run for a background session yet: the usage gauge may stay unavailable; limit hits are still read from the transcript",
        ),
    ];
    let mut out: Vec<Watched> = table
        .into_iter()
        .filter(|(c, ..)| !caps.contains(c))
        .map(|(_, rule, reason)| Watched { rule, reason })
        .collect();
    if linked {
        out.push(Watched {
            rule: "identity after a resume",
            reason: "a copy or a conversation resumed outside may not carry the session identity: its deposits read as unverified",
        });
    }
    if vocabulary_unknown {
        out.push(Watched {
            rule: "state vocabulary",
            reason: "the tool reported a value not known here",
        });
    }
    out
}

/// `[a-z0-9-]+` (path and branch safety, RG-ST38a-1.2).
pub fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// `<data>/worktrees/<chantier>/<session>`.
pub fn copy_path(data: &str, chantier: &str, session: &str) -> String {
    format!("{data}/worktrees/{chantier}/{session}")
}

/// `<data>/worktrees/<p-hash of project>/<chantier>/<session>` (ST-134 RG-134-1).
pub fn scoped_copy_path(data: &str, project: &str, chantier: &str, session: &str) -> String {
    format!(
        "{data}/worktrees/{}/{chantier}/{session}",
        crate::key::id("p-", project)
    )
}

/// The project prefix `copy` was cut under, when it has the shape of `scoped_copy_path`.
pub fn copy_prefix(copy: &str) -> Option<&str> {
    let parts: Vec<&str> = copy.split('/').collect();
    match parts[..] {
        [.., "worktrees", p, _, _] if crate::key::is_prefix(p) => Some(p),
        _ => None,
    }
}

/// `an/<chantier>/<session>`.
pub fn branch_name(chantier: &str, session: &str) -> String {
    format!("an/{chantier}/{session}")
}

/// A started session as the poll sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tracked {
    pub id: String,
    pub tool_ref: Option<String>,
    /// Last observed state, `None` before the first poll.
    pub state: Option<State>,
    pub vocabulary_unknown: bool,
    /// A resume reserved it a moment ago: the poll leaves it alone (ST-38b RG-ST38b-2.2).
    pub resuming: bool,
}

/// What a poll changes on one session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub id: String,
    pub state: State,
    pub vocabulary_unknown: bool,
    pub alert: Option<Alert>,
}

/// Changes only. A failed read changes nothing (INV-ST38a-5); a session with a tool reference
/// absent from a good read becomes `not_found` unless it already ended.
pub fn plan_poll(sessions: &[Tracked], read: &Result<Vec<Observation>, ReadError>) -> Vec<Update> {
    let Ok(seen) = read else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for s in sessions {
        let Some(tool_ref) = s.tool_ref.as_ref().filter(|_| !s.resuming) else {
            continue;
        };
        let (state, vocab) = match seen.iter().find(|o| &o.tool_ref == tool_ref) {
            Some(o) => map_observation(
                o.status.as_deref(),
                o.state.as_deref(),
                o.waiting_for.as_deref(),
                s.state,
            ),
            None if matches!(s.state, Some(State::Stopped | State::NotFound)) => continue,
            None => (State::NotFound, false),
        };
        if s.state != Some(state) || s.vocabulary_unknown != vocab {
            out.push(Update {
                id: s.id.clone(),
                state,
                vocabulary_unknown: vocab,
                alert: alert_transition(s.state, state),
            });
        }
    }
    out
}

/// The session word of RG-216-1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    Reserved,
    Running,
    Ended(EndedAs),
    Lost,
    Released,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndedAs {
    Stopped,
    NotFound,
}

/// The stored facts `lifecycle` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SessionFacts {
    pub released: bool,
    pub lost: bool,
    pub adopted: bool,
    pub ended_by_pilot: bool,
    pub has_tool_ref: bool,
    pub state: Option<State>,
}

/// RG-216-1: first matching row wins.
pub fn lifecycle(f: &SessionFacts) -> Lifecycle {
    let seen = f.has_tool_ref || f.ended_by_pilot;
    match f.state {
        _ if f.released => Lifecycle::Released,
        Some(State::Stopped) if seen => Lifecycle::Ended(EndedAs::Stopped),
        Some(State::NotFound) if seen => Lifecycle::Ended(EndedAs::NotFound),
        _ if f.lost => Lifecycle::Lost,
        _ if f.has_tool_ref || f.adopted => Lifecycle::Running,
        _ => Lifecycle::Reserved,
    }
}

/// `Lifecycle` without its payload: the entity `session_life` of `laws/cycle.law` (TR-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionLife {
    Reserved,
    Running,
    Ended,
    Lost,
    Released,
}

impl Lifecycle {
    pub fn life(self) -> SessionLife {
        match self {
            Lifecycle::Reserved => SessionLife::Reserved,
            Lifecycle::Running => SessionLife::Running,
            Lifecycle::Ended(_) => SessionLife::Ended,
            Lifecycle::Lost => SessionLife::Lost,
            Lifecycle::Released => SessionLife::Released,
        }
    }

    /// `Reserved` and `Running`.
    pub fn live(self) -> bool {
        matches!(self, Lifecycle::Reserved | Lifecycle::Running)
    }

    /// `Reserved`, `Running` and `Lost`.
    pub fn counts_toward_cap(self) -> bool {
        self.live() || self == Lifecycle::Lost
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Lifecycle::Reserved => "reserved",
            Lifecycle::Running => "running",
            Lifecycle::Ended(_) => "ended",
            Lifecycle::Lost => "lost",
            Lifecycle::Released => "released",
        }
    }
}

/// RG-216-2: `false` when `item` is `None` (a pseudo work item), else `fenced(..)` is an error.
pub fn session_fenced(item: Option<&Chantier>, attempt: Option<u32>, released: bool) -> bool {
    item.is_some_and(|c| crate::chantier::fenced(c, attempt, released).is_err())
}

/// RG-216-17: the time of the last good read when it is older than `D_OBSERVE_SECS`.
/// Base is the later of `read_at` and the earliest running start (F-5).
pub fn observation_since(
    read_at: Option<u64>,
    earliest_running_started: Option<u64>,
    now: u64,
) -> Option<u64> {
    let base = earliest_running_started?.max(read_at.unwrap_or(0));
    (now.saturating_sub(base) > D_OBSERVE_SECS * 1000).then_some(base)
}

/// RG-216-30: `NotFound` is stored only once the listing grace has passed.
pub fn not_found_is_final(started_at: u64, now: u64) -> bool {
    now.saturating_sub(started_at) >= D_LISTING_GRACE_SECS * 1000
}
