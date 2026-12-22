//! Rules of the executor, pure (ST-37 RG-ST37-1.1 to 1.3, 2.2, 3.1 to 3.4, 4.3). The wiring
//! reads, calls these, writes; process and lease I/O is in `lease.rs`. Why: `docs/decisions/ST-37-executor.md`.

use anvil_core::{Recipient, StoredStatus, Value, decode};

use crate::gesture::WorkItem;
use crate::key::{canonical, strip_control, text};
use crate::pilot::{
    CopyState, Extension, Facts, Malformed, Stale, Unreadable, grant_copy, int_of, object,
};
use crate::refusal::*;

/// Default `D_exec`, seconds (Q1).
pub const D_EXEC_DEFAULT_SECS: u64 = 1800;
/// Upper bound the settings action accepts for `d_exec_secs` (one day).
pub const D_EXEC_MAX_SECS: i64 = 86_400;
/// Grace between `SIGTERM` and `SIGKILL`, seconds.
pub const STOP_GRACE_SECS: u64 = 5;
/// Variables always set on the command (RG-ST37-1.3).
pub const PROMPT_OFF: [(&str, &str); 3] = [
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GH_PROMPT_DISABLED", "1"),
    ("TF_INPUT", "0"),
];

/// `D_exec` from the stored `d_exec_secs` field; absent, unreadable or zero gives the default.
pub fn d_exec_secs(stored: Option<&str>) -> u64 {
    stored
        .and_then(|t| t.trim().parse::<u64>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(D_EXEC_DEFAULT_SECS)
}

/// `{"started", "pgid"?}`: `pgid` is written right after the launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Executing {
    pub started: i64,
    pub pgid: Option<i64>,
}

impl Executing {
    pub fn encode(&self) -> String {
        let mut f = vec![("started", Value::Int(self.started))];
        f.extend(self.pgid.map(|p| ("pgid", Value::Int(p))));
        canonical(f)
    }

    pub fn decode(t: &str) -> Result<Option<Self>, Malformed> {
        let Some(o) = object(t)? else { return Ok(None) };
        let pgid = o
            .contains_key("pgid")
            .then(|| int_of(&o, "pgid"))
            .transpose()?;
        Ok(Some(Self {
            started: int_of(&o, "started")?,
            pgid,
        }))
    }
}

/// `{"at"}`: the pilot's interrupt, its own field so no field has two writers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interrupt {
    pub at: i64,
}

impl Interrupt {
    pub fn encode(&self) -> String {
        canonical(vec![("at", Value::Int(self.at))])
    }

    pub fn decode(t: &str) -> Result<Option<Self>, Malformed> {
        let Some(o) = object(t)? else { return Ok(None) };
        Ok(Some(Self {
            at: int_of(&o, "at")?,
        }))
    }
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Exited,
    Timeout,
    Interrupted,
    Lost,
}

impl Cause {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Exited => "exited",
            Self::Timeout => "timeout",
            Self::Interrupted => "interrupted",
            Self::Lost => "lost",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Res {
    Success,
    Failure,
    Unknown,
}

impl Res {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Unknown => "unknown",
        }
    }
}

/// RG-ST37-3.2 "Exit status": a group stopped by us or lost is `unknown` whatever the shell's
/// status was; else `0` is success and anything else (a signal is `None`) a failure.
pub fn result_of(cause: Cause, code: Option<i32>) -> Res {
    match (cause, code) {
        (Cause::Exited, Some(0)) => Res::Success,
        (Cause::Exited, _) => Res::Failure,
        _ => Res::Unknown,
    }
}

/// `last_outcome` text: ST-44's three keys plus `cause` and `code`.
pub fn encode_outcome(
    res: Res,
    at: i64,
    copy_changed: bool,
    cause: Cause,
    code: Option<i32>,
) -> String {
    let mut f = vec![
        ("result", text(res.as_str())),
        ("at", Value::Int(at)),
        ("copy_changed", Value::Bool(copy_changed)),
        ("cause", text(cause.as_str())),
    ];
    f.extend(code.map(|c| ("code", Value::Int(i64::from(c)))));
    canonical(f)
}

/// What to write once a run has an outcome (RG-ST37-3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settlement {
    /// `authorized` is cleared.
    pub consume: bool,
    /// The item becomes done (author System).
    pub done: bool,
    pub alert: bool,
}

pub fn settle(res: Res, critical: bool) -> Settlement {
    match (res, critical) {
        (Res::Success, _) => Settlement {
            consume: true,
            done: true,
            alert: false,
        },
        (_, true) => Settlement {
            consume: true,
            done: false,
            alert: true,
        },
        (_, false) => Settlement {
            consume: false,
            done: false,
            alert: true,
        },
    }
}

/// Who asks for a run. `item`: the key of the work item it proves or designates, empty when none.
#[derive(Debug, Clone, Copy, Default)]
pub struct Caller<'a> {
    pub pilot: bool,
    pub session: &'a str,
    pub item: &'a str,
}

/// RG-ST37-1.2: the pilot, the depositing session, or a caller of the gesture's work item, by
/// key; a gesture of no work item answers any caller that designates none, one whose work item
/// is unresolved answers the pilot alone. Names are never compared. It only says who may ask:
/// the go is `taker_rule`, `bound` and `Origin::holds`.
pub fn allowed(c: &Caller, g_session: &str, g_item: &WorkItem) -> Result<(), Refusal> {
    let (cs, gs) = (strip_control(c.session), strip_control(g_session));
    let depositor = !cs.is_empty() && cs == gs;
    match g_item {
        _ if c.pilot => Ok(()),
        WorkItem::Unresolved => denied(
            IDENTITY_UNRESOLVED,
            "chantier",
            "no project can be found for the gesture's work item: only the pilot may run it",
        ),
        _ if depositor => Ok(()),
        WorkItem::None if c.item.is_empty() => Ok(()),
        WorkItem::Key(k) if k == c.item => Ok(()),
        _ => denied(NOT_YOURS, "gesture", "not your gesture"),
    }
}

fn denied<T>(id: &'static str, field: &str, why: &str) -> Result<T, Refusal> {
    Err(Refusal::new(id, field, why))
}

/// What a run executes, as the gesture stores it.
#[derive(Debug, Clone, Copy)]
pub struct Order<'a> {
    pub command: &'a str,
    pub scope: &'a str,
    pub target: &'a str,
    pub repo: &'a str,
    pub copy: &'a str,
    pub revision: &'a str,
    pub rel_dir: &'a str,
    /// The first object of a merge, as stored: the pull request. Not looked at otherwise.
    pub object: &'a str,
}

/// The authorized fingerprint seals this very order (INV-ST37-2), in the order of
/// `Gesture::seal`.
pub fn bound(fingerprint: &str, o: &Order) -> bool {
    let Some(Value::List(l)) = decode(fingerprint) else {
        return false;
    };
    let is = |(i, want): (usize, &str)| matches!(l.get(i), Some(Value::Str(s)) if s == want);
    [
        (0, o.command),
        (1, o.scope),
        (2, o.target),
        (3, o.repo),
        (4, o.copy),
        (5, o.revision),
        (6, o.rel_dir),
    ]
    .into_iter()
    .all(is)
        && (o.scope != "merge" || is((9, o.object)))
}

/// The taker rule of ST-44, with the reason named; also the recheck of step 7.
pub fn taker_rule(f: &Facts) -> Result<(), Refusal> {
    let no = |why| denied(NOT_AUTHORIZED, "authorization", why);
    match f.item.stored {
        StoredStatus::Active => {}
        _ => return no("closed"),
    }
    if f.ext.form != "authorize" {
        return no("not a gesture to authorize");
    }
    let Some(a) = &f.ext.authorized else {
        return no("absent");
    };
    if a.fingerprint != f.ext.fingerprint {
        return no("fingerprint changed");
    }
    if f.item.recipient != Recipient::Pilot {
        return no("recipient is the agent");
    }
    if f.ext.stale.is_some() {
        return no("stale");
    }
    Ok(())
}

/// ST-72: a go is held and the last outcome is unknown and not older than it (equal times lock),
/// or cannot be read (fails closed, like an unreadable `authorized`).
pub fn outcome_unknown_since_go(ext: &Extension) -> bool {
    let Some(a) = &ext.authorized else {
        return false;
    };
    ext.unreadable.contains(&"last_outcome")
        || ext
            .last_outcome
            .as_ref()
            .is_some_and(|o| o.result == Res::Unknown.as_str() && o.at >= a.at)
}

/// ST-72 step 4b, also the recheck after the lease is held.
pub fn outcome_guard(ext: &Extension) -> Result<(), Refusal> {
    if !outcome_unknown_since_go(ext) {
        return Ok(());
    }
    let why = "the last run's outcome is unknown or unreadable; running again could repeat it. \
               The pilot checks the live state, or withdraws the go and gives a new one";
    denied(OUTCOME_UNKNOWN, "outcome", why)
}

/// Steps 3 to 5 of RG-ST37-1.1 plus ST-72's 4b, the first refusal wins (`who` is `allowed(..)` already
/// evaluated by the wiring).
pub fn take_checks(f: &Facts, who: Result<(), Refusal>) -> Result<(), Refusal> {
    who?;
    taker_rule(f)?;
    outcome_guard(f.ext)?;
    if !f.playable {
        let why = format!("blocked by {}", f.blockers.join(", "));
        return Err(Refusal::new(NOT_PLAYABLE, "gesture", why).with_blockers(f.blockers.clone()));
    }
    Ok(())
}

/// A refusal, plus the stale marker to write for it (step 6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyDenied {
    pub refusal: Refusal,
    pub stale: Option<Stale>,
}

/// Step 6: the copy conforms, else the stale refusal with its marker; unreadable decides nothing.
pub fn copy_check(
    revision: &str,
    state: &Result<CopyState, Unreadable>,
    now: i64,
) -> Result<(), Box<CopyDenied>> {
    match state {
        Err(Unreadable(why)) => Err(Box::new(CopyDenied {
            refusal: Refusal::new(COPY_UNREADABLE, "copy", why.clone()),
            stale: None,
        })),
        Ok(s) => grant_copy(s, now).map_or(Ok(()), |stale| {
            Err(Box::new(CopyDenied {
                refusal: stale.refusal(revision),
                stale: Some(stale),
            }))
        }),
    }
}

/// The lease as seen from outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    Held,
    Free,
}

/// RG-ST37-2.2: `Lost` iff `executing` is set, the lease is free and no outcome is newer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recovery {
    Nothing,
    Lost,
}

pub fn recovery(probe: Probe, ext: &Extension) -> Recovery {
    let newer = |started: i64| ext.last_outcome.as_ref().is_some_and(|o| o.at >= started);
    match (probe, ext.executing, ext.started) {
        (Probe::Free, true, Some(s)) if !newer(s) => Recovery::Lost,
        (Probe::Free, true, None) => Recovery::Lost,
        _ => Recovery::Nothing,
    }
}

/// RG-ST37-3.4: an interrupt recorded since the start names the cause.
pub fn lost_cause(ext: &Extension) -> Cause {
    match (ext.interrupt, ext.started) {
        (Some(i), Some(s)) if i >= s => Cause::Interrupted,
        _ => Cause::Lost,
    }
}

/// Seen from a finished run: the cause when the group ended by itself.
pub fn ended_cause(ext: &Extension, timed_out: bool) -> Cause {
    match (ext.interrupt, ext.started, timed_out) {
        (Some(i), Some(s), _) if i >= s => Cause::Interrupted,
        (_, _, true) => Cause::Timeout,
        _ => Cause::Exited,
    }
}

/// One gesture's use of a copy.
#[derive(Debug, Clone, Copy)]
pub struct Use<'a> {
    pub copy: &'a str,
    pub authorized: bool,
    pub executing: bool,
}

/// RG-ST37-4.3 (INV-ST37-5): a copy is in use while a gesture on it is authorized or running,
/// or its lease is held.
pub fn copy_in_use(copy: &str, gestures: &[Use], lease_held: bool) -> bool {
    lease_held
        || gestures
            .iter()
            .any(|g| g.copy == copy && (g.authorized || g.executing))
}

/// The id is a file name: `[A-Za-z0-9._-]+` and not `.` or `..` (RG-ST37-3.5).
pub fn id_is_file_name(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}
