//! Stored snapshots of an outside source (PRs, calendar): record, version, max age, flight,
//! account binding (ST-178; `.ctdd/stories/ST-178/`). Record `snapshot/<environment>` in the
//! owning module's namespace; reads never fetch, only `refresh` does.

use arbitre_core::{ActionError, ModuleStore, Store};

use crate::cli::Outcome;
use crate::serve::refresh::Flights;

/// Longest stored `status` text.
pub(crate) const STATUS_CAP: usize = 200;

/// One stored snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub body: String,
    /// Last good fetch, ms; 0 when none succeeded.
    pub fetched_at: u64,
    /// Last attempt, ms.
    pub attempted_at: u64,
    pub version: u64,
    /// `ok` or `failed:<words>`.
    pub status: String,
    pub account: String,
}

/// What one `refresh` call asks.
pub(crate) struct Req<'a> {
    pub action: &'a str,
    pub environment: &'a str,
    /// Login bound to the environment; a snapshot of another login is not read.
    pub account: &'a str,
    pub now: u64,
    pub max_age: u64,
    pub force: bool,
}

/// `snapshot.max_age` in ms from the pilot settings (`read(key)` gives the canonical JSON text).
pub(crate) fn max_age_ms(_read: impl Fn(&str) -> Option<String>) -> u64 {
    todo!()
}

/// The snapshot of `environment`; `None` when never fetched, dropped, or bound to another login.
pub(crate) fn read<S: Store>(
    _view: &ModuleStore<'_, S>,
    _environment: &str,
    _account: &str,
) -> Result<Option<Snapshot>, ActionError> {
    todo!()
}

/// Removes the snapshot of `environment` (account rebound, connect, disconnect).
pub(crate) fn remove<S: Store>(
    _view: &ModuleStore<'_, S>,
    _environment: &str,
) -> Result<(), ActionError> {
    todo!()
}

/// The only fetcher: one flight per (action, environment). Answers an object
/// `{ran, wrote, version, fetched_at, status}`; `fetch` gives the body or an error text.
pub(crate) fn refresh<S: Store>(
    _view: &ModuleStore<'_, S>,
    _flights: &Flights,
    _req: &Req<'_>,
    _fetch: impl FnOnce() -> Result<String, String>,
) -> Outcome {
    todo!()
}

#[cfg(test)]
#[path = "snapshot_tests.rs"]
mod tests;
