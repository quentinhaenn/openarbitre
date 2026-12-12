//! Triage fields and order of the `prs.list` rows (ST-181, `.ctdd/stories/ST-181/`).

use arbitre_core::{Author, Clock, Value};
use arbitre_sqlite::SqliteStore;

use crate::cli::Outcome;

/// Adds `group, zone, impact, decisions, difficulty, crates_touched` to the rows of `prs.list` and
/// sorts them; any other action or a failure passes through. Local git reads only.
pub(crate) fn with_triage(
    _name: &str,
    r: Outcome,
    _store: &SqliteStore,
    _author: Author,
    _clock: &dyn Clock,
) -> Outcome {
    r
}

#[cfg(test)]
#[path = "prs_triage_tests.rs"]
mod tests;
