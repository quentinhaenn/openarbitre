//! Dated copies of the store file: `<store>.<YYYY-MM-DD>.bak`, at most 14 kept (ST-197 T-14,
//! RG-197-14). `anvil.store.backup` (`wiring/anvil_backup.rs`) and `serve` at start call it.

use std::path::{Path, PathBuf};

use anvil_core::ActionError;
use anvil_sqlite::SqliteStore;
use jiff::civil::Date;

/// Copies kept by `at_start`.
pub const KEEP: usize = 14;

/// `<store>.<day>.bak`, beside the store file.
pub fn backup_path(_store: &Path, _day: Date) -> PathBuf {
    todo!("ST-197 T-14")
}

/// The dates of the names that are backups of `store` (`<file name>.<YYYY-MM-DD>.bak`); other
/// names, and impossible dates, are left out.
pub fn dates_of(_store: &Path, _names: &[String]) -> Vec<Date> {
    todo!("ST-197 T-14")
}

/// A copy is due when the newest one is dated before `today`, or there is none.
pub fn due(_newest: Option<Date>, _today: Date) -> bool {
    todo!("ST-197 T-14")
}

/// Names to delete: every backup of `store` but the `KEEP` newest by the date in the name
/// (never by mtime).
pub fn expired(_store: &Path, _names: &[String]) -> Vec<String> {
    todo!("ST-197 T-14")
}

/// The UTC day of `now` (ms).
pub fn day_of(_now: u64) -> Date {
    todo!("ST-197 T-14")
}

/// Writes `backup_path(store, today)`: `backup_exists` (refusal) when the name is taken,
/// `backup_failed` (tool error) when the copy fails.
pub fn backup(_store: &SqliteStore, _today: Date) -> Result<PathBuf, ActionError> {
    todo!("ST-197 T-14")
}

/// What `serve` runs at start: a copy when `due`, then the `expired` ones deleted. `Ok(None)`
/// when none was due or the name was taken (silent); other failures are the caller's to print.
pub fn at_start(_store: &SqliteStore, _now: u64) -> Result<Option<PathBuf>, ActionError> {
    todo!("ST-197 T-14")
}

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
