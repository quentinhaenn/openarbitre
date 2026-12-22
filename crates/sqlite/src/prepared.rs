//! One prepared text per pull request, in a SQLite file of its own beside the store
//! (`docs/decisions/review-precompute.md`, step B). It never opens the store and does not know what it holds.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, Error, ErrorCode, Transaction, TransactionBehavior};

const SCHEMA: &str = "
CREATE TABLE owner (name TEXT NOT NULL);
CREATE TABLE prepared (pr TEXT PRIMARY KEY, versions TEXT NOT NULL, merge_base TEXT NOT NULL,
    head TEXT NOT NULL, sum TEXT NOT NULL, body BLOB NOT NULL);";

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
    conn: Connection,
    path: PathBuf,
}

/// Whether `e` says the file is not what this module wrote; a busy or locked file is not damaged.
// ponytail: a damaged page is noticed only by the operation that reads it; `quick_check` at open if it happens.
fn damaged(e: &Error) -> bool {
    match e {
        Error::SqlInputError { .. } | Error::QueryReturnedNoRows | Error::InvalidColumnType(..) => {
            true
        }
        _ => matches!(
            e.sqlite_error_code(),
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt | ErrorCode::Unknown)
        ),
    }
}

fn delete(path: &Path) {
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let mut file = path.as_os_str().to_owned();
        file.push(suffix);
        let _ = std::fs::remove_file(file);
    }
}

/// The connection of `owner`'s file, its tables created when it has none; `None` for another owner's.
fn connect(path: &Path, owner: &str) -> rusqlite::Result<Option<Connection>> {
    let conn = Connection::open(path)?;
    conn.busy_timeout(Duration::from_millis(100))?;
    let empty = |c: &Connection| {
        c.query_row("SELECT count(*) = 0 FROM sqlite_schema", [], |r| {
            r.get::<_, bool>(0)
        })
    };
    if empty(&conn)? {
        let tx = Transaction::new_unchecked(&conn, TransactionBehavior::Immediate)?;
        if empty(&tx)? {
            tx.execute_batch(SCHEMA)?;
            tx.execute("INSERT INTO owner (name) VALUES (?1)", [owner])?;
        }
        tx.commit()?;
    }
    let theirs: String = conn.query_row("SELECT name FROM owner", [], |r| r.get(0))?;
    if theirs != owner {
        return Ok(None);
    }
    conn.prepare("SELECT pr, versions, merge_base, head, sum, body FROM prepared")?;
    Ok(Some(conn))
}

impl Prepared {
    /// The file at `path`, created for the store `owner` when absent and again when damaged; `None` when it
    /// belongs to another store, is in use, or cannot be opened. A file in use is never deleted.
    pub fn open(path: &Path, owner: &str) -> Option<Self> {
        let conn = match connect(path, owner) {
            Err(e) if damaged(&e) => {
                delete(path);
                connect(path, owner)
            }
            other => other,
        };
        Some(Self {
            conn: conn.ok()??,
            path: path.to_path_buf(),
        })
    }

    /// The row of `pr` when it was made from exactly these.
    pub fn get(&self, pr: &str, versions: &str, merge_base: &str, head: &str) -> Option<Row> {
        let (sum, body): (String, Vec<u8>) = self
            .conn
            .query_row(
                "SELECT sum, body FROM prepared
                 WHERE pr = ?1 AND versions = ?2 AND merge_base = ?3 AND head = ?4",
                [pr, versions, merge_base, head],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok()?;
        Some(Row {
            pr: pr.into(),
            versions: versions.into(),
            merge_base: merge_base.into(),
            head: head.into(),
            sum,
            body: String::from_utf8(body).ok()?,
        })
    }

    /// Replaces the row of its pull request, after dropping the rows of other versions and those `keep(pr, head)`
    /// refuses. `false`, and nothing kept for that pull request, when the bodies would pass `max` bytes.
    pub fn put(&self, row: &Row, max: u64, keep: &dyn Fn(&str, &str) -> bool) -> bool {
        self.try_put(row, max, keep).unwrap_or_else(|e| {
            if damaged(&e) {
                delete(&self.path);
            }
            false
        })
    }

    fn try_put(
        &self,
        row: &Row,
        max: u64,
        keep: &dyn Fn(&str, &str) -> bool,
    ) -> rusqlite::Result<bool> {
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        tx.execute(
            "DELETE FROM prepared WHERE pr = ?1 OR versions <> ?2",
            [&row.pr, &row.versions],
        )?;
        let others: Vec<(String, String)> = tx
            .prepare("SELECT pr, head FROM prepared")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (pr, _) in others.iter().filter(|(pr, head)| !keep(pr, head)) {
            tx.execute("DELETE FROM prepared WHERE pr = ?1", [pr])?;
        }
        let used: i64 = tx.query_row(
            "SELECT coalesce(sum(length(body)), 0) FROM prepared",
            [],
            |r| r.get(0),
        )?;
        let fits = used.unsigned_abs().saturating_add(row.body.len() as u64) <= max;
        if fits {
            tx.execute(
                "INSERT INTO prepared (pr, versions, merge_base, head, sum, body)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (
                    &row.pr,
                    &row.versions,
                    &row.merge_base,
                    &row.head,
                    &row.sum,
                    row.body.as_bytes(),
                ),
            )?;
        }
        tx.commit()?;
        Ok(fits)
    }

    pub fn remove(&self, pr: &str) {
        let _ = self
            .conn
            .execute("DELETE FROM prepared WHERE pr = ?1", [pr]);
    }
}
