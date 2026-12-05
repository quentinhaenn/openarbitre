//! The pure check: matching, verdict, suspect, unreadable, bypass, not checked (RG-ST22-2.3 to 3.4).

use crate::facts::{Reader, Snapshot};
use crate::invariants::{Invariants, Issue};
use crate::report::Report;

/// Extensions of languages no reader handles (RG-ST22-3.2, D-5).
pub const KNOWN: &[&str] = &[
    "py", "pyi", "ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "go", "java", "kt", "kts",
    "scala", "rb", "php", "cs", "fs", "swift", "c", "h", "cc", "cpp", "cxx", "hh", "hpp", "m",
    "mm", "dart", "ex", "exs", "erl", "hs", "ml", "lua", "r", "jl", "zig", "clj", "cljs",
];

/// Parses the invariants text. `Ok(None)`: nothing declared (absent, empty, zero invariants).
pub fn prepare(
    text: Option<&str>,
    readers: &[&dyn Reader],
) -> Result<Option<Invariants>, Vec<Issue>> {
    let _ = (text, readers);
    todo!("T-3: prepare, RG-ST22-3.1")
}

/// The report for declared `invariants` on `snapshot`.
pub fn run(invariants: &Invariants, snapshot: &Snapshot, readers: &[&dyn Reader]) -> Report {
    let _ = (invariants, snapshot, readers);
    todo!("T-3: run, RG-ST22-2.3 to 2.8, 3.2 to 3.4")
}

/// `prepare` then `run`; nothing declared reads no file (RG-ST22-3.1).
pub fn check_snapshot(
    snapshot: &Snapshot,
    invariants: Option<&str>,
    readers: &[&dyn Reader],
) -> Result<Report, Vec<Issue>> {
    let _ = (snapshot, invariants, readers);
    todo!("T-3: check_snapshot, INV-ST22-6")
}
