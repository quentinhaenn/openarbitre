//! One comparison per merge base, kept beside the store (`docs/decisions/review-precompute.md`, step B). Best effort:
//! whatever goes wrong here is a miss, and nothing here can reach a verdict, a decision or a stored report.

use std::path::Path;

use anvil_core::Value;
use anvil_diff::comparison::{Outcome, Versions};
use anvil_sqlite::SqliteStore;

/// The file, in the directory of the selected store.
pub(super) const FILE: &str = "comparison-cache.sqlite";
/// Most bytes of content kept (256 MiB: the decision record says why).
const _MAX_BYTES: u64 = 268_435_456;

/// What the entries of this store are checked and dropped by, from the snapshots of `prs.refresh`: `store`
/// (`<device>/<file name>`), `complete` (every bound environment has a snapshot, none truncated) and `open` (the
/// open pull requests, `<owner/repo#n>` in lower case to head).
pub(super) fn listed(_store: &SqliteStore) -> Option<Value> {
    None
}

/// The place of one comparison in the file.
pub(super) struct Kept {}

impl Kept {
    /// `input` is the action's, with `prepared` as `listed` gives it; `None` without it.
    pub(super) fn of(
        _input: &Value,
        _data: &Path,
        _pr: &str,
        _versions: &Versions,
        _merge_base: &str,
        _head: &str,
    ) -> Option<Self> {
        None
    }

    /// What was kept, now asked against the base `requested`; an entry that does not hold together is dropped.
    pub(super) fn read(&self, _requested: &str) -> Option<Outcome> {
        None
    }

    /// Keeps a sound result: a comparison, or that it is too large. Any other outcome is not kept.
    pub(super) fn write(&self, _outcome: &Outcome) {}

    /// Drops the entry of the pull request.
    pub(super) fn forget(&self) {}
}

/// The versions an entry is good for: segmentation, analyzers and code extractor.
pub(super) fn versions_text(_versions: &Versions, _extractor: u32) -> String {
    String::new()
}
