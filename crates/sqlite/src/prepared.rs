//! One prepared text per pull request, in a SQLite file of its own beside the store
//! (`docs/decisions/review-precompute.md`, step B). It never opens the store and does not know what it holds.

use std::path::Path;

use rusqlite::Connection;

/// The text prepared for `pr`; `versions`, `merge_base` and `head` are what it was made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub pr: String,
    pub versions: String,
    pub merge_base: String,
    pub head: String,
    /// The caller's fingerprint of the row; not checked here.
    pub sum: String,
    pub body: String,
}

pub struct Prepared {
    _conn: Connection,
}

impl Prepared {
    /// The file at `path`, created for the store `owner` when absent and again when damaged; `None` when it
    /// belongs to another store, is in use, or cannot be opened. A file in use is never deleted.
    pub fn open(_path: &Path, _owner: &str) -> Option<Self> {
        None
    }

    /// The row of `pr` when it was made from exactly these.
    pub fn get(&self, _pr: &str, _versions: &str, _merge_base: &str, _head: &str) -> Option<Row> {
        None
    }

    /// Replaces the row of its pull request, after dropping the rows of other versions and those `keep(pr, head)`
    /// refuses. `false`, and nothing kept for that pull request, when the bodies would pass `max` bytes.
    pub fn put(&self, _row: &Row, _max: u64, _keep: &dyn Fn(&str, &str) -> bool) -> bool {
        false
    }

    pub fn remove(&self, _pr: &str) {}
}
