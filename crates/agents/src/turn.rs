//! The turn of a heavy command (ST-254 RG-254-1..3): the pure rules, no I/O. The wiring (the
//! shim, the hidden `anvil turn` command, the session PATH) is in the `anvil` crate. Why and
//! ceilings: the sheet of ST-254 (store document st-2542.sheet.5) and its da (A4: one lock
//! set per store, A6: `CARGO_BUILD_JOBS` at exec time, A7: the fast default).

use std::path::{Path, PathBuf};

/// The marker the holder of a turn sets in the environment of the execed cargo (RG-254-1
/// deadlock guard): a nested cargo under it takes no turn, so a test that runs cargo inside
/// cargo cannot deadlock on the single lane. Not `ANVIL_*`: the lease's launch scrubs those
/// (lease.rs), and the marker must survive to the nested cargo.
pub const MARKER: &str = "TURN_LANE_HELD";

/// The fast subcommands (RG-254-2): only an exact first-argument match is fast (da A7);
/// flags before the subcommand, aliases and unknown words take a turn.
pub const FAST: [&str; 4] = ["fmt", "metadata", "--version", "tree"];

/// Written on standard error while every lane is taken (RG-254-1).
pub const WAITING: &str = "anvil turn: all lanes are taken, waiting for a turn\n";

/// Whether `args` (the words after `cargo`) name a fast command (RG-254-2).
// Stub: nothing is fast yet.
pub fn is_fast(args: &[String]) -> bool {
    let _ = args;
    false
}

/// The lock file of lane `n` (RG-254-1): `<data>/turn/locks/<n>.lock`.
pub fn lock_path(data: &Path, n: usize) -> PathBuf {
    data.join("turn").join("locks").join(format!("{n}.lock"))
}

/// The lock files of the `lanes` lanes, lowest first (RG-254-1).
pub fn lock_paths(data: &Path, lanes: usize) -> Vec<PathBuf> {
    (0..lanes).map(|n| lock_path(data, n)).collect()
}

/// The lowest free lane (RG-254-1): the first `n` whose lock is not taken, `None` when all
/// are taken.
// Stub: no lane is ever free.
pub fn first_free(free: &[bool]) -> Option<usize> {
    let _ = free;
    None
}

/// Whether a cargo under the marker takes no turn (RG-254-1): the marker is present in its
/// environment.
// Stub: the marker is never seen.
pub fn marked(value: Option<&str>) -> bool {
    let _ = value;
    false
}

/// The environment the holder sets on the execed cargo (RG-254-1): the marker.
pub fn holder_env() -> [(&'static str, &'static str); 1] {
    [(MARKER, "1")]
}

/// `CARGO_BUILD_JOBS` for a session or a sealed run (RG-254-3, da A6): the processor count
/// divided by the lanes, at least 1.
// Stub: the lanes are ignored.
pub fn cargo_build_jobs(processors: usize, lanes: usize) -> usize {
    let _ = lanes;
    processors.max(1)
}
