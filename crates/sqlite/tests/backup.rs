//! `SqliteStore::backup_to` (ST-197 T-14, RG-197-14): a consistent copy, never an overwrite.

#[path = "support/common.rs"]
mod common;

use anvil_core::{Author, Change, LocalChange, Position, Store, ready};
use anvil_sqlite::{BackupError, SqliteStore};
use common::{fresh_dir, open, rec};

fn put(id: &str, v: &[u8]) -> LocalChange {
    LocalChange {
        record: rec("c", id),
        change: Change::field("f", v),
        author: Author::CliUser,
    }
}

#[test]
fn the_copy_holds_every_write_and_opens_as_a_store() {
    let dir = fresh_dir("backup-copy");
    let s = open(&dir.join("store.db"));
    ready(s.apply_local(1, &[put("a", b"x"), put("b", b"y")])).unwrap();
    let copy = dir.join("store.db.2026-12-13.bak");
    assert_eq!(s.backup_to(&copy), Ok(()));
    let b = open(&copy);
    let got = ready(b.writes_since(Position::START)).unwrap().len();
    assert_eq!(got, 2);
    let st = ready(b.state(&rec("c", "a"))).unwrap().unwrap();
    assert_eq!(st.text("f").as_deref(), Some("x"));
}

#[test]
fn the_source_is_left_usable_and_unchanged() {
    let dir = fresh_dir("backup-source");
    let s = open(&dir.join("store.db"));
    ready(s.apply_local(1, &[put("a", b"x")])).unwrap();
    s.backup_to(&dir.join("c.bak")).unwrap();
    ready(s.apply_local(2, &[put("b", b"y")])).expect("still writable");
    assert_eq!(ready(s.writes_since(Position::START)).unwrap().len(), 2);
}

#[test]
fn an_existing_target_is_refused_and_left_as_it_was() {
    let dir = fresh_dir("backup-exists");
    let s: SqliteStore = open(&dir.join("store.db"));
    let copy = dir.join("c.bak");
    std::fs::write(&copy, b"precious").unwrap();
    assert_eq!(s.backup_to(&copy), Err(BackupError::Exists));
    assert_eq!(std::fs::read(&copy).unwrap(), b"precious");
}

#[test]
fn a_missing_directory_is_a_failure_not_a_panic() {
    let dir = fresh_dir("backup-nodir");
    let s = open(&dir.join("store.db"));
    let r = s.backup_to(&dir.join("no/such/dir/c.bak"));
    assert!(matches!(r, Err(BackupError::Failed(_))), "{r:?}");
}
