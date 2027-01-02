//! The orphan of an ended session (ST-254 RG-254-4/5): the pure classification and the
//! per-pid stop (da A1), std only. The wiring (the `ps` and `lsof` reads, the sweep, the
//! report) is in the `anvil` crate. Why and ceilings: the sheet of ST-254 and its da (A1: one
//! pid at a time, re-verified, never the group, no lease guard; A2: the recorded group lives
//! in the adapter's state.json; A9: ps and lsof).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::exec::STOP_GRACE_SECS;

/// The poll tick of the stop, as `lease.rs` uses for its own waits.
const TICK: Duration = Duration::from_millis(50);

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

/// Whether `c` continues a path component (a letter, digit or `.`, `-`, `_`): a match of the
/// copy inside a longer component is not the copy (a wrong condition b would kill a process
/// that only looks related, RG-254-5).
fn continues_path(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')
}

/// Whether the command line or the working folder is inside the copy (RG-254-4 condition b):
/// the copy path appears in the command line as a whole path, or the working folder is the
/// copy or below it (a component-wise prefix match on the canonicalized copy path).
pub fn in_copy(command: &str, cwd: Option<&Path>, copy: &Path) -> bool {
    let copy_s = copy.to_string_lossy();
    let carried = command.match_indices(copy_s.as_ref()).any(|(i, _)| {
        let before = command[..i].chars().next_back();
        let after = command[i + copy_s.len()..].chars().next();
        before.is_none_or(|c| !continues_path(c)) && after.is_none_or(|c| !continues_path(c))
    });
    if carried {
        return true;
    }
    cwd.is_some_and(|cwd| cwd.starts_with(copy))
}

/// The classification of `live` against the session `rec` (RG-254-4/5): both conditions make
/// an orphan, exactly one a report-only, and a session not ended with a free lease, or
/// without a recorded group, is never touched.
pub fn classify(live: &Live, rec: &Record) -> Verdict {
    // a session not ended with a free lease, or without a recorded group: never touched
    if !rec.ended || !rec.lease_free {
        return Verdict::NotMine;
    }
    let Some(pgid) = rec.pgid else {
        return Verdict::NotMine;
    };
    let group = live.pgid == pgid;
    let copy = in_copy(&live.command, live.cwd.as_deref(), &rec.copy);
    match (group, copy) {
        (true, true) => Verdict::Orphan,
        (true, false) | (false, true) => Verdict::ReportOnly,
        (false, false) => Verdict::NotMine,
    }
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

impl PidStop {
    pub fn as_str(self) -> &'static str {
        match self {
            PidStop::Stopped => "stopped",
            PidStop::Survives => "survives",
            PidStop::Unverified => "unverified",
        }
    }
}

/// Arguments of `kill -SIG <pid>`; none for `pid <= 1` (never init, never a broadcast).
/// No `--` separator: the BSD `kill` of macOS does not need it for a plain pid, and the
/// per-pid form is the one the sweep signals (da A1).
fn pid_args(sig: &str, pid: i64) -> Option<[String; 2]> {
    (pid > 1).then(|| [format!("-{sig}"), pid.to_string()])
}

fn signal_pid(sig: &str, pid: i64) -> bool {
    pid_args(sig, pid).is_some_and(|a| {
        Command::new("kill")
            .args(a)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    })
}

/// `SIGTERM`, `STOP_GRACE_SECS` of grace, then `SIGKILL` to the one pid, never the group
/// (ST-254 RG-254-4, da A1): the orphan sweep stops a classified process only, and `still`
/// re-verifies it (command line and working folder) immediately before each signal, so a
/// recycled pid is never signalled. No lease guard, unlike `lease::stop_group`: the sweep
/// runs on a free lease by definition, so the two-condition classification and `still` are
/// the only protections (da A1).
// ponytail: polling `still` at the TICK, as `lease::wait_free` does.
pub fn stop_pid(pid: i64, still: &dyn Fn() -> bool) -> PidStop {
    // da A1: `still` re-verifies before each signal; a false answer sends nothing
    if !still() {
        return PidStop::Unverified;
    }
    signal_pid("TERM", pid);
    let t0 = Instant::now();
    while still() && t0.elapsed() < Duration::from_secs(STOP_GRACE_SECS) {
        std::thread::sleep(TICK);
    }
    if !still() {
        return PidStop::Stopped;
    }
    // still holds after the grace: re-verified above, `SIGKILL` the one pid
    signal_pid("KILL", pid);
    let t1 = Instant::now();
    while still() && t1.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(TICK);
    }
    if still() {
        PidStop::Survives
    } else {
        PidStop::Stopped
    }
}
