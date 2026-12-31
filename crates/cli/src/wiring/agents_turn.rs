//! The hidden `anvil turn` command (ST-254 RG-254-1..3): the wiring. The pure rules are in
//! `anvil_agents::turn`, the advisory lock in `anvil_agents::lease`. Why and ceilings: the
//! sheet of ST-254 and its da (A4: one lock set per store, A5: the CLOEXEC step and the store
//! path, A6: `CARGO_BUILD_JOBS` at exec time, A7: the fast default).

use std::ffi::OsStr;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The hidden first word (the ST-37 decision 2 pattern): handled before parsing, like `mcp`
/// and `serve`.
pub const TURN: &str = "turn";

/// The shim script Anvil writes as `<data>/turn/cargo` (RG-254-1): it execs the absolute
/// path of the running anvil — `std::env::current_exe` when the shim is written, never a
/// PATH lookup — with `turn`, the store (da A5: the shim embeds `--store`, it is written per
/// `<data>`) and `cargo`, then the arguments.
// Stub: an empty script.
pub fn shim_script(anvil: &Path, store: &Path) -> String {
    let _ = (anvil, store);
    String::new()
}

/// The real cargo further in PATH, past the shim folder (RG-254-1): the first `cargo` of the
/// PATH entries after the shim folder.
// Stub: no real cargo is found.
pub fn real_cargo(path: &OsStr, shim_dir: &Path) -> Option<PathBuf> {
    let _ = (path, shim_dir);
    None
}

/// A lane taken for one heavy command (RG-254-1): the lock file held open, so the kernel
/// gives the turn back whenever the holder ends, killed or not. In the exec path (`prepare`)
/// its CLOEXEC flag is cleared (da A5) so the execed cargo inherits it; in the in-process
/// hold (`hold_lane`) it stays as `lease::take` opened it, and dropping the guard gives the
/// turn back.
#[derive(Debug)]
pub struct Lane {
    /// The lock file, held open by the holder.
    pub file: File,
    /// The lock file path, for the report and the tests.
    pub path: PathBuf,
}

/// What `anvil turn cargo <args>` runs: the real cargo, its arguments, the environment the
/// holder sets (the marker, RG-254-1; `CARGO_BUILD_JOBS` when absent, da A6) and the lane
/// held open across the exec.
#[derive(Debug)]
pub struct Prepared {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub lane: Option<Lane>,
}

/// The facts of one `anvil turn` call, read by the wiring and injected by the tests.
pub struct Turn<'a> {
    /// The data dir of the store: the lock files live under it (da A4: one lock set per
    /// store).
    pub data: &'a Path,
    /// The lanes N, from the pilot setting `turn_lanes` (default 1).
    pub lanes: usize,
    /// The PATH of the caller, shim folder first.
    pub path: &'a OsStr,
    /// The shim folder Anvil wrote (the PATH prefix of the session).
    pub shim_dir: &'a Path,
    /// The marker is in the environment: a nested cargo takes no turn (RG-254-1).
    pub marked: bool,
    /// The ambient `CARGO_BUILD_JOBS`, when set (da A6).
    pub jobs: Option<usize>,
    /// The processor count of the machine.
    pub processors: usize,
}

/// The prepared cargo of `anvil turn cargo <args>` (RG-254-1..3): a fast command or a nested
/// cargo under the marker execs the real cargo directly, no lane; otherwise the lowest free
/// lane is taken, and while all are taken the waiting message goes to `stderr` and the call
/// polls at the lease tick. The holder sets the marker and `CARGO_BUILD_JOBS` (when absent,
/// da A6) on the execed cargo.
// Stub: the real cargo is never found, no lane is taken, nothing waits, no environment.
pub fn prepare(t: &Turn, args: &[String], stderr: &mut dyn Write) -> Result<Prepared, String> {
    let _ = (t, args, stderr);
    Ok(Prepared {
        program: PathBuf::from("cargo"),
        args: args.to_vec(),
        env: Vec::new(),
        lane: None,
    })
}

/// The hidden command entry: `anvil turn [--store <path>] cargo <args...>`. It prepares and
/// then execs (the lock descriptor stays open in the execed cargo, da A5); a fast or nested
/// call execs directly. Exit code, output and arguments are those of cargo (RG-254-1).
// Stub: refuses with a message on standard error.
pub fn run(args: &[&str]) -> u8 {
    let _ = args;
    eprintln!("anvil turn: not implemented yet");
    1
}

/// The lane a sealed run holds in process for its whole duration (RG-254-3, T-5 option a,
/// pilot note of round 3): the caller of `run_sealed` takes the lowest free lane before the
/// run and drops this guard after it, so the sealed tests queue on the same locks as the
/// session commands without spawning a second anvil. `run_sealed` keeps its signature (the
/// sealed REF-01 test stays) and sets the held marker of `anvil_agents::turn::holder_env` on
/// its cargo, so a nested cargo takes no turn. While every lane is taken, the waiting message
/// goes to `stderr` and the call polls at the lease tick, as `prepare` does.
// Stub: no lane is ever taken.
pub fn hold_lane(data: &Path, lanes: usize, stderr: &mut dyn Write) -> Result<Lane, String> {
    let _ = (data, lanes, stderr);
    Err("anvil turn: not implemented yet".into())
}

#[cfg(test)]
#[path = "agents_turn_tests.rs"]
mod tests;
