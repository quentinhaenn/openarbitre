//! The orphan of an ended session (ST-254 RG-254-4/5): the pure classification and the
//! per-pid stop (da A1), std only. The wiring (the `ps` and `lsof` reads, the sweep, the
//! report) is in the `anvil` crate. Why and ceilings: the sheet of ST-254 and its da (A1: one
//! pid at a time, re-verified, never the group, no lease guard; A2: the recorded group lives
//! in the adapter's state.json; A9: ps and lsof).

use std::path::{Path, PathBuf};

/// What a live process looks like to the sweep (RG-254-4): read by the wiring (`ps` for the
/// group and the command line, `lsof` for the working folder).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Live {
    /// The process group id of the process.
    pub pgid: i64,
    /// Its command line, as `ps` prints it.
    pub command: String,
    /// Its working folder, when the wiring could read it.
    pub cwd: Option<PathBuf>,
}

/// What the sweep knows of one session (RG-254-4, da A2): the recorded group lives in the
/// adapter's `state.json` (last run only; the Claude Code adapter records none), the copy in
/// the session record; `ended` and `lease_free` are read by the wiring (the lifecycle, the
/// run lease of `run.log`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The recorded process group; `None` when the adapter recorded none.
    pub pgid: Option<i64>,
    /// The session's working copy, canonicalized by the wiring.
    pub copy: PathBuf,
    /// The session has ended (its lifecycle is `Ended`).
    pub ended: bool,
    /// Its run lease is free (the run is over).
    pub lease_free: bool,
}

/// The classification of one live process against one session record (RG-254-4/5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Both conditions hold: stop it (one pid at a time, da A1) and report it.
    Orphan,
    /// Exactly one condition holds: report it, never signal it.
    ReportOnly,
    /// Neither holds, or the session is not ended with a free lease: never touched.
    NotMine,
}

/// Whether the command line or the working folder is inside the copy (RG-254-4 condition b):
/// the copy path appears in the command line, or the working folder is the copy or below it
/// (a component-wise prefix match on the canonicalized copy path).
// Stub: nothing is ever inside.
pub fn in_copy(command: &str, cwd: Option<&Path>, copy: &Path) -> bool {
    let _ = (command, cwd, copy);
    false
}

/// The classification of `live` against the session `rec` (RG-254-4/5): both conditions make
/// an orphan, exactly one a report-only, and a session not ended with a free lease, or
/// without a recorded group, is never touched.
// Stub: nothing is ever an orphan.
pub fn classify(live: &Live, rec: &Record) -> Verdict {
    let _ = (live, rec);
    Verdict::NotMine
}

/// The outcome of stopping one classified process (ST-254 RG-254-4, da A1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PidStop {
    /// Signals were sent and the process is gone (`still` stopped holding).
    Stopped,
    /// Still alive after `SIGKILL`.
    Survives,
    /// `still` stopped holding before any signal: nothing was sent.
    Unverified,
}

/// `SIGTERM`, `STOP_GRACE_SECS` of grace, then `SIGKILL` to the one pid, never the group
/// (ST-254 RG-254-4, da A1): the orphan sweep stops a classified process only, and `still`
/// re-verifies it (command line and working folder) immediately before each signal, so a
/// recycled pid is never signalled. No lease guard, unlike `lease::stop_group`: the sweep
/// runs on a free lease by definition, so the two-condition classification and `still` are
/// the only protections (da A1).
// Stub: nothing is signalled.
// ponytail: polling `still` at the TICK, as `lease::wait_free` does.
pub fn stop_pid(pid: i64, still: &dyn Fn() -> bool) -> PidStop {
    let _ = (pid, still);
    PidStop::Survives
}
