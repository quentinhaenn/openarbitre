//! No-op writes and `open(create: false)` leave the db and its `-wal` byte for byte as they were
//! (ST-108, RG-108-1; CASE-108-1 to 4).
#[path = "support/common.rs"]
mod common;

use std::path::{Path, PathBuf};

use arbitre_core::{
    Author, Change, DeviceId, LocalChange, Store, TextIndex, TextQuery, Watermark, ready,
};
use arbitre_sqlite::{Options, SqliteStore};
use common::{fresh_dir, open, raw_k, rec};
use rusqlite::Connection;

fn arbitrary(t: &str) -> String {
    arbitre_core::encode(&arbitre_core::Value::Str(t.into()))
}

fn lc(id: &str, value: &str) -> LocalChange {
    LocalChange {
        record: rec("c", id),
        change: Change::field("f", value.as_bytes()),
        author: Author::System,
    }
}

/// Bytes of the db and of its `-wal` (empty when there is none).
fn bytes(path: &Path) -> (Vec<u8>, Vec<u8>) {
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    (
        std::fs::read(path).unwrap(),
        std::fs::read(PathBuf::from(wal)).unwrap_or_default(),
    )
}

fn built(tag: &str) -> (PathBuf, SqliteStore) {
    let path = fresh_dir(tag).join("store.db");
    let s = open(&path);
    ready(s.apply_local(1000, &[lc("a", "1"), lc("b", "2")])).unwrap();
    ready(s.advance_watermark(DeviceId::from_u128(1), Watermark(3, 0))).unwrap();
    (path, s)
}

#[test]
fn noop_apply_changes_no_byte() {
    let (path, s) = built("noop-apply");
    let stored: Vec<_> = ready(s.writes_since(arbitre_core::Position(0)))
        .unwrap()
        .into_iter()
        .map(|(_, w)| w)
        .collect();
    assert_eq!(stored.len(), 2);
    let before = bytes(&path);
    ready(s.apply(&stored)).expect("already applied");
    ready(s.apply(&[])).expect("empty batch");
    assert!(bytes(&path) == before, "db or -wal changed");
}

#[test]
fn noop_advance_watermark_changes_no_byte() {
    let (path, s) = built("noop-mark");
    let peer = DeviceId::from_u128(1);
    let before = bytes(&path);
    for to in [Watermark(3, 0), Watermark(1, 0)] {
        ready(s.advance_watermark(peer, to)).unwrap();
        assert!(bytes(&path) == before, "db or -wal changed at {to:?}");
    }
    assert_eq!(ready(s.watermark(peer)).unwrap(), Some(Watermark(3, 0)));
}

#[test]
fn apply_with_new_write_advances_clock() {
    let (path, s) = built("new-write");
    let other = open(&fresh_dir("other").join("o.db"));
    ready(other.apply_local(5000, &[lc("z", "9")])).unwrap();
    let batch: Vec<_> = ready(other.writes_since(arbitre_core::Position(0)))
        .unwrap()
        .into_iter()
        .map(|(_, w)| w)
        .collect();
    let (before, k) = (bytes(&path), raw_k(&Connection::open(&path).unwrap()));
    assert_eq!(k.0, 1000);
    ready(s.apply(&batch)).unwrap();
    assert!(bytes(&path) != before, "a new write writes");
    assert_eq!(raw_k(&Connection::open(&path).unwrap()).0, 5000);
    assert_eq!(
        ready(s.writes_since(arbitre_core::Position(0)))
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn advance_watermark_keeps_larger_mark() {
    let (_path, s) = built("mark-larger");
    let peer = DeviceId::from_u128(2);
    assert_eq!(ready(s.watermark(peer)).unwrap(), None);
    ready(s.advance_watermark(peer, Watermark(5, 0))).unwrap();
    ready(s.advance_watermark(peer, Watermark(3, 0))).unwrap();
    assert_eq!(ready(s.watermark(peer)).unwrap(), Some(Watermark(5, 0)));
    ready(s.advance_watermark(peer, Watermark(5, 1))).unwrap();
    assert_eq!(ready(s.watermark(peer)).unwrap(), Some(Watermark(5, 1)));
}

/// DoD: an up-to-date store opened with `create: false` is not written (RG-108-1.4).
#[test]
fn open_up_to_date_store_changes_no_byte() {
    let (path, _first) = built("open-bytes");
    // `built` wrote after its own open: one more open brings the checked marker up to date.
    drop(open(&path));
    let keep = open(&path); // holds the WAL so that it is not checkpointed away
    let before = bytes(&path);
    let options = Options {
        create: false,
        ..Options::default()
    };
    let second = SqliteStore::open(&path, &options).expect("open create:false");
    assert!(bytes(&path) == before, "db or -wal changed by open");
    drop((second, keep));
}

/// CASE-108-4: no `ensure` step is skipped, an older index version is rebuilt on open.
#[test]
fn index_version_bump_rebuilds_on_open() {
    let path = fresh_dir("bump").join("store.db");
    let p = "[\"p\",\"employer\"]";
    {
        let s = open(&path);
        let field = |cat: &str, name: &str, v: &str| LocalChange {
            record: arbitre_core::RecordId {
                module: "arbitre".into(),
                category: cat.into(),
                id: "a".into(),
            },
            change: Change::field(name, v.as_bytes()),
            author: Author::System,
        };
        // A `kg-node` as `kg_text.rs` writes it: encoded `Str` fields, the scope as given.
        let text = arbitrary;
        ready(s.apply_local(
            1,
            &[
                field(
                    arbitre_core::kg::NODE,
                    arbitre_core::kg::CLASS,
                    &text("decision"),
                ),
                field(arbitre_core::kg::NODE, arbitre_core::kg::SCOPE, p),
                field(
                    arbitre_core::kg::NODE,
                    "statement",
                    &text("kept in the log"),
                ),
            ],
        ))
        .unwrap();
    }
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "DROP TABLE index_knowledge_v1; CREATE VIRTUAL TABLE index_knowledge_v0 USING fts5(x)",
        )
        .unwrap();
    let options = Options {
        create: false,
        ..Options::default()
    };
    let s = SqliteStore::open(&path, &options).expect("open create:false");
    let q = TextQuery {
        partition: p,
        text: "log",
        include_withdrawn: false,
        limit: 20,
        after: None,
    };
    let hits = ready(s.search(&q)).unwrap();
    assert_eq!(
        hits.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(),
        ["a"]
    );
    let old: i64 = Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name = 'index_knowledge_v0'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(old, 0);
}

/// A store with a short busy wait, and a raw connection holding the write lock.
fn locked(tag: &str) -> (SqliteStore, Vec<arbitre_core::Write>, Connection) {
    let (path, s) = built(tag);
    let stored = ready(s.writes_since(arbitre_core::Position(0)))
        .unwrap()
        .into_iter()
        .map(|(_, w)| w)
        .collect();
    drop(s);
    let short = Options {
        wait: std::time::Duration::from_millis(200),
        ..Options::default()
    };
    let s = SqliteStore::open(&path, &short).unwrap();
    let raw = Connection::open(&path).unwrap();
    raw.execute_batch("BEGIN IMMEDIATE").unwrap();
    (s, stored, raw)
}

#[test]
fn noop_apply_takes_no_write_lock() {
    // A no-op never waits for the write lock (refonte ch.1, audit 1.5: explicit no-op guard).
    let (s, stored, _raw) = locked("noop-apply-locked");
    ready(s.apply(&stored)).expect("already applied: no write lock needed");
    ready(s.apply(&[])).expect("empty batch: no write lock needed");
}

#[test]
fn noop_advance_watermark_takes_no_write_lock() {
    let (s, _, _raw) = locked("noop-mark-locked");
    let peer = DeviceId::from_u128(1);
    for to in [Watermark(3, 0), Watermark(1, 0)] {
        ready(s.advance_watermark(peer, to)).expect("not above the stored mark");
    }
}

#[test]
fn real_write_still_waits_for_the_lock() {
    // The guard skips no-ops only: a larger mark or a new write still needs the lock.
    let (s, _, _raw) = locked("real-locked");
    let busy = Err(arbitre_core::StoreError::Unavailable(
        arbitre_core::Cause::Busy,
    ));
    assert_eq!(
        ready(s.advance_watermark(DeviceId::from_u128(1), Watermark(4, 0))),
        busy
    );
    assert_eq!(
        ready(s.apply_local(2000, &[lc("z", "9")])).map(|_| ()),
        Err(arbitre_core::ApplyError::Store(
            arbitre_core::StoreError::Unavailable(arbitre_core::Cause::Busy)
        ))
    );
}
