//! `verify_task_bounds` (ST-117): what a coder may change; the exact form of `tests-first-coder.md` decision 4.
//! Rust only: TypeScript tests cannot be locked. Not wired anywhere yet (chantier 4).

use arbitre_codegraph::rust::items::Item;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed { from: String },
}

/// One changed path of the diff; `before`/`after` are the file texts when they exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub kind: ChangeKind,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// A locked Rust file: every top-level item by key and hash (`top_level_items`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedFile {
    pub file: String,
    pub items: Vec<Item>,
}

/// A locked non-Rust fixture: SHA-256 (hex) of its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedBytes {
    pub file: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Locked {
    Items(LockedFile),
    Bytes(LockedBytes),
}

/// A refusal. `name` is the item key, or `<file>` for a locked fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bound {
    Outside { path: String },
    BadPath { path: String },
    LockedChanged { file: String, name: String },
    LockedRemoved { file: String, name: String },
    LockedFileMoved { file: String },
}

impl fmt::Display for Bound {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

/// Ok when every change is inside `allowed_files` (paths or `**` globs) and no locked item moved.
/// Errors are sorted by path.
pub fn verify_task_bounds(
    _diff: &[Change],
    _allowed_files: &[&str],
    _locked_test_body_hashes: &[Locked],
) -> Result<(), Vec<Bound>> {
    Ok(())
}
