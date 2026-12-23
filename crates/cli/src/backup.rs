use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use anvil_core::ActionError;
use anvil_sqlite::{BackupError, SqliteStore};
use jiff::civil::Date;
use jiff::tz::TimeZone;

/// Copies kept by `at_start`.
pub const KEEP: usize = 7;

/// `<store>.<day>.bak`, beside the store file.
pub fn backup_path(store: &Path, day: Date) -> PathBuf {
    let name = store.file_name().unwrap_or_default().to_string_lossy();
    store.with_file_name(format!("{name}.{day}.bak"))
}

/// The date of `name` when it is a backup of `store`.
fn date_in(store: &Path, name: &str) -> Option<Date> {
    let prefix = format!("{}.", store.file_name()?.to_str()?);
    let day = name.strip_prefix(&prefix)?.strip_suffix(".bak")?;
    if day.len() != 10 {
        return None;
    }
    day.parse().ok()
}

/// Whether `name` is that of a dated backup of some store: `*.<YYYY-MM-DD>.bak`.
pub fn is_backup_name(name: &str) -> bool {
    name.strip_suffix(".bak")
        .and_then(|n| n.rsplit_once('.'))
        .is_some_and(|(_, day)| day.len() == 10 && day.parse::<Date>().is_ok())
}

/// The dates of the names that are backups of `store` (`<file name>.<YYYY-MM-DD>.bak`); other
/// names, and impossible dates, are left out.
pub fn dates_of(store: &Path, names: &[String]) -> Vec<Date> {
    names.iter().filter_map(|n| date_in(store, n)).collect()
}

/// A copy is due when the newest one is dated before `today`, or there is none.
pub fn due(newest: Option<Date>, today: Date) -> bool {
    newest.is_none_or(|d| d < today)
}

/// Names to delete: every backup of `store` but the `KEEP` newest by the date in the name
/// (never by mtime).
pub fn expired(store: &Path, names: &[String]) -> Vec<String> {
    let mut dated: Vec<(Date, &String)> = names
        .iter()
        .filter_map(|n| Some((date_in(store, n)?, n)))
        .collect();
    dated.sort_by_key(|a| std::cmp::Reverse(a.0));
    dated
        .into_iter()
        .skip(KEEP)
        .map(|(_, n)| n.clone())
        .collect()
}

/// The UTC day of `now` (ms).
pub fn day_of(now: u64) -> Date {
    let ms = i64::try_from(now).unwrap_or(i64::MAX);
    jiff::Timestamp::from_millisecond(ms)
        .unwrap_or(jiff::Timestamp::MAX)
        .to_zoned(TimeZone::UTC)
        .date()
}

/// Whether `name` is an unfinished copy of `store`, or its journal.
fn is_unfinished(store: &Path, name: &str) -> bool {
    let file = store.file_name().unwrap_or_default().to_string_lossy();
    name.strip_prefix(&format!("{file}."))
        .and_then(|n| n.split_once(".bak."))
        .is_some_and(|(day, end)| {
            day.parse::<Date>().is_ok() && (end.ends_with(".tmp") || end.ends_with(".tmp-journal"))
        })
}

/// Writes `backup_path(store, today)`: `backup_exists` (refusal) when the name is taken,
/// `backup_failed` (tool error) when the copy fails.
pub fn backup(store: &SqliteStore, today: Date) -> Result<PathBuf, ActionError> {
    let path = backup_path(store.path(), today);
    let taken = || {
        ActionError::refusal(
            "backup_exists",
            format!("{} already exists", path.display()),
        )
    };
    if path.exists() {
        return Err(taken());
    }
    let failed = |m: String| ActionError::tool_error("backup_failed", m);
    // copied aside, named `.bak` only once whole (`st-246` da D-1)
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("bak.{}-{seq}.tmp", std::process::id()));
    let made = store
        .backup_to(&tmp)
        .map_err(|e| match e {
            BackupError::Exists => failed(format!("{} already exists", tmp.display())),
            // the final name, so that one cause reads the same at each try
            BackupError::Failed(m) => failed(m.replace(
                tmp.to_string_lossy().as_ref(),
                path.to_string_lossy().as_ref(),
            )),
        })
        .and_then(|()| {
            std::fs::File::open(&tmp)
                .and_then(|f| f.sync_all())
                .map_err(|e| failed(e.to_string()))?;
            // a link, unlike a rename, never replaces an existing file
            std::fs::hard_link(&tmp, &path).map_err(|e| match e.kind() {
                std::io::ErrorKind::AlreadyExists => taken(),
                _ => failed(e.to_string()),
            })
        });
    for left in [tmp.clone(), tmp.with_extension("tmp-journal")] {
        let _ = std::fs::remove_file(left);
    }
    made.map(|()| path)
}

/// Backup names in the store's directory.
fn names_beside(store: &Path) -> Result<Vec<String>, ActionError> {
    let dir = store.parent().unwrap_or(Path::new("."));
    let failed = |e: std::io::Error| ActionError::tool_error("backup_failed", e.to_string());
    std::fs::read_dir(dir)
        .map_err(failed)?
        .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()
        .map_err(failed)
}

/// What `serve` runs at start and at each wake-up: a copy when `due`, then the `expired` ones
/// deleted. `Ok(None)`
/// when none was due or the name was taken (silent); other failures are the caller's to print.
pub fn at_start(store: &SqliteStore, now: u64) -> Result<Option<PathBuf>, ActionError> {
    // none from a copy (`.ctdd/stories/ST-243/step-0.md` R-2)
    if !store.at_place() {
        return Ok(None);
    }
    let today = day_of(now);
    let path = store.path();
    let newest = dates_of(path, &names_beside(path)?).into_iter().max();
    if !due(newest, today) {
        return Ok(None);
    }
    let dir = path.parent().unwrap_or(Path::new("."));
    // ponytail: also drops a manual backup running right now, which then fails; lock if it matters
    for name in names_beside(path)? {
        if is_unfinished(path, &name) {
            let _ = std::fs::remove_file(dir.join(name));
        }
    }
    let made = match backup(store, today) {
        Ok(p) => Some(p),
        Err(e) if e.id() == "backup_exists" => None,
        Err(e) => return Err(e),
    };
    for name in expired(path, &names_beside(path)?) {
        std::fs::remove_file(dir.join(&name))
            .map_err(|e| ActionError::tool_error("backup_failed", e.to_string()))?;
    }
    Ok(made)
}

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
