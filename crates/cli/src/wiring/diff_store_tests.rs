//! ST-206 T-17: the comparison store (RG-ST206-27, 51): write if absent, checked after, never overwritten.

use std::cell::{Cell, RefCell};

use anvil_core::{
    ActionError, ApplyError, Author, Category, Change, DeviceId, LocalChange, Module, ModuleStore,
    Position, RecordId, RecordState, Report, SimClock, Stamp, Store, StoreError, Watermark, Write,
};
use anvil_diff::comparison::{Versions, encode, key};
use anvil_diff::model::{AnalyzerRun, Comparison, Pin, Status};

use super::diff_read::{comparison_unreadable, store_comparison, stored_comparison};
use super::{COMPARISON, Diff};
use crate::store::{block_on, wait};

const BASE: &str = "1111111111111111111111111111111111111111";
const H1: &str = "2222222222222222222222222222222222222222";
const H2: &str = "3333333333333333333333333333333333333333";

/// A comparison of `head` whose key is the real one (empty blocks: the store never looks inside).
fn comparison(head: &str) -> Comparison {
    let run = AnalyzerRun {
        name: "files".into(),
        version: "1".into(),
        status: Status::Ok,
        limits: vec![],
    };
    let versions = Versions {
        segmentation: "canon-2".into(),
        analyzers: [("files".to_string(), "1".to_string())].into(),
    };
    Comparison {
        key: key(&versions, BASE, head),
        base: Pin {
            requested_oid: BASE.into(),
            resolved: BASE.into(),
        },
        head: head.into(),
        segmentation: "canon-2".into(),
        analyzers: vec![run],
        blocks: vec![],
        observations: vec![],
    }
}

fn open(tag: &str) -> (anvil_sqlite::SqliteStore, SimClock) {
    let dir = std::env::temp_dir().join(format!("anvil-t17-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    (
        crate::store::open(&dir.join("s.db")).expect("store"),
        SimClock::new(5_000),
    )
}

fn view<'a, S: Store>(s: &'a S, c: &'a SimClock) -> ModuleStore<'a, S> {
    ModuleStore::new(s, "diff", Author::UiUser, c)
}

fn body_of<S: Store>(s: &S, key: &str) -> Option<String> {
    let rec = RecordId {
        module: "diff".into(),
        category: COMPARISON.into(),
        id: key.into(),
    };
    wait(s.state(&rec)).unwrap().and_then(|st| st.text("body"))
}

fn write_raw<S: Store>(v: &ModuleStore<'_, S>, id: &str, body: &str) {
    block_on(v.apply(&[(
        COMPARISON.into(),
        id.into(),
        Change::field("body", body.as_bytes()),
    )]))
    .unwrap()
    .unwrap();
}

fn conflict(e: &ActionError) -> bool {
    e.id() == "comparison_conflict" && e.category() == Category::ToolError
}

#[test]
fn a_comparison_is_written_once_and_a_second_call_writes_nothing() {
    let (s, c) = open("once");
    let cmp = comparison(H1);
    assert!(
        block_on(store_comparison(&view(&s, &c), &cmp))
            .unwrap()
            .unwrap()
    );
    let first = body_of(&s, &cmp.key).unwrap();
    assert_eq!(first, encode(&cmp));
    let writes = wait(s.writes_since(Position::START)).unwrap().len();
    assert!(
        !block_on(store_comparison(&view(&s, &c), &cmp))
            .unwrap()
            .unwrap()
    );
    assert_eq!(wait(s.writes_since(Position::START)).unwrap().len(), writes);
    assert_eq!(body_of(&s, &cmp.key).unwrap(), first);
}

#[test]
fn a_different_body_under_the_same_key_is_a_conflict_and_is_not_written() {
    let (s, c) = open("conflict");
    let cmp = comparison(H1);
    block_on(store_comparison(&view(&s, &c), &cmp))
        .unwrap()
        .unwrap();
    let mut other = cmp.clone();
    other.head = H2.into();
    let err = block_on(store_comparison(&view(&s, &c), &other))
        .unwrap()
        .unwrap_err();
    assert!(conflict(&err), "{err:?}");
    assert_eq!(body_of(&s, &cmp.key).unwrap(), encode(&cmp));
}

/// Applies `intruder` right after the first `apply_local`: a concurrent writer of the same record.
struct Racy<'a> {
    inner: &'a anvil_sqlite::SqliteStore,
    intruder: Cell<Option<Vec<LocalChange>>>,
    /// The intruder lands before our write (our stamp is the later one) instead of after it.
    before: bool,
    /// What `stored_comparison` returned at each later write: the restore window (body encoded).
    window: RefCell<Vec<Option<String>>>,
    landed: Cell<bool>,
}

impl Store for Racy<'_> {
    async fn device(&self) -> Result<DeviceId, StoreError> {
        self.inner.device().await
    }
    async fn reserve_stamp(&self, pt: u64) -> Result<Stamp, ApplyError> {
        self.inner.reserve_stamp(pt).await
    }
    async fn apply_local(
        &self,
        pt: u64,
        changes: &[LocalChange],
    ) -> Result<Vec<Write>, ApplyError> {
        if self.landed.get() {
            let clock = SimClock::new(9_000);
            let v = view(self.inner, &clock);
            let seen = stored_comparison(&v, &changes[0].record.id).await;
            self.window
                .borrow_mut()
                .push(seen.unwrap().map(|c| encode(&c)));
        }
        if self.before
            && let Some(other) = self.intruder.take()
        {
            self.landed.set(true);
            for ch in other {
                self.inner.apply_local(pt, &[ch]).await?;
            }
        }
        let done = self.inner.apply_local(pt, changes).await?;
        if let Some(other) = self.intruder.take() {
            self.landed.set(true);
            for ch in other {
                self.inner.apply_local(pt + 1, &[ch]).await?;
            }
        }
        Ok(done)
    }
    async fn apply(&self, batch: &[Write]) -> Result<Report, ApplyError> {
        self.inner.apply(batch).await
    }
    async fn writes_of(&self, record: &RecordId) -> Result<Vec<Write>, StoreError> {
        self.inner.writes_of(record).await
    }
    async fn state(&self, record: &RecordId) -> Result<Option<RecordState>, StoreError> {
        self.inner.state(record).await
    }
    async fn records(
        &self,
        module: &str,
        category: &str,
    ) -> Result<Vec<(RecordId, RecordState)>, StoreError> {
        self.inner.records(module, category).await
    }
    async fn writes_since(&self, from: Position) -> Result<Vec<(Position, Write)>, StoreError> {
        self.inner.writes_since(from).await
    }
    async fn watermark(&self, peer: DeviceId) -> Result<Option<Watermark>, StoreError> {
        self.inner.watermark(peer).await
    }
    async fn advance_watermark(&self, peer: DeviceId, to: Watermark) -> Result<(), StoreError> {
        self.inner.advance_watermark(peer, to).await
    }
}

#[test]
fn a_concurrent_writer_between_our_write_and_the_check_is_detected() {
    let (s, c) = open("race");
    let cmp = comparison(H1);
    let intruder = LocalChange {
        record: RecordId {
            module: "diff".into(),
            category: COMPARISON.into(),
            id: cmp.key.clone(),
        },
        change: Change::field("body", b"another body"),
        author: Author::UiUser,
    };
    let racy = Racy {
        inner: &s,
        intruder: Cell::new(Some(vec![intruder])),
        before: false,
        window: RefCell::default(),
        landed: Cell::new(false),
    };
    let err = block_on(store_comparison(&view(&racy, &c), &cmp))
        .unwrap()
        .unwrap_err();
    assert!(conflict(&err), "{err:?}");
}

#[test]
fn the_stored_comparison_is_found_by_key_and_an_unknown_key_by_none() {
    let (s, c) = open("find");
    let cmp = comparison(H1);
    assert_eq!(
        block_on(stored_comparison(&view(&s, &c), &cmp.key))
            .unwrap()
            .unwrap(),
        None
    );
    block_on(store_comparison(&view(&s, &c), &cmp))
        .unwrap()
        .unwrap();
    let found = block_on(stored_comparison(&view(&s, &c), &cmp.key))
        .unwrap()
        .unwrap();
    assert_eq!(found, Some(cmp));
    write_raw(&view(&s, &c), "bad", "{not a comparison");
    assert_eq!(
        block_on(stored_comparison(&view(&s, &c), "bad"))
            .unwrap()
            .unwrap(),
        None
    );
}

#[test]
fn late_results_are_kept_h1_h2_then_h1_again() {
    let (s, c) = open("rb-r6");
    let (c1, c2) = (comparison(H1), comparison(H2));
    assert_ne!(c1.key, c2.key);
    let v = view(&s, &c);
    assert!(block_on(store_comparison(&v, &c1)).unwrap().unwrap());
    assert!(block_on(store_comparison(&v, &c2)).unwrap().unwrap());
    assert!(!block_on(store_comparison(&v, &c1)).unwrap().unwrap());
    assert_eq!(wait(s.records("diff", COMPARISON)).unwrap().len(), 2);
    assert_eq!(body_of(&s, &c1.key).unwrap(), encode(&c1));
    assert_eq!(body_of(&s, &c2.key).unwrap(), encode(&c2));
    let again = block_on(stored_comparison(&v, &c1.key))
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(again.head, H1);
}

#[test]
fn unreadable_is_a_body_that_does_not_decode_or_an_id_that_is_not_its_key() {
    let cmp = comparison(H1);
    let body = encode(&cmp);
    assert!(!comparison_unreadable(&cmp.key, Some(&body)));
    assert!(comparison_unreadable(&"0".repeat(64), Some(&body)));
    assert!(comparison_unreadable(&cmp.key, Some("{nope")));
    assert!(comparison_unreadable(&cmp.key, None));
}

#[test]
fn revalidate_reports_comparison_unreadable_only_for_the_bad_records() {
    let (s, c) = open("revalidate");
    let cmp = comparison(H1);
    let v = view(&s, &c);
    block_on(store_comparison(&v, &cmp)).unwrap().unwrap();
    write_raw(&v, &"a".repeat(64), &encode(&cmp));
    write_raw(&v, &"b".repeat(64), "{nope");
    let records: Vec<(String, String)> = wait(s.records("diff", COMPARISON))
        .unwrap()
        .into_iter()
        .map(|(r, _)| (r.category, r.id))
        .collect();
    let problems = block_on(Module::<anvil_sqlite::SqliteStore>::revalidate(
        &Diff, &records, &v,
    ))
    .unwrap()
    .unwrap();
    let mut bad: Vec<(&str, &str)> = problems
        .iter()
        .map(|p| (p.id.as_str(), p.record.id.as_str()))
        .collect();
    bad.sort();
    assert_eq!(
        bad,
        vec![
            ("comparison_unreadable", "a".repeat(64).as_str()),
            ("comparison_unreadable", "b".repeat(64).as_str()),
        ]
    );
}

#[test]
fn a_writer_between_our_read_and_our_write_is_never_overwritten() {
    let (s, c) = open("race-before");
    let cmp = comparison(H1);
    let intruder = LocalChange {
        record: RecordId {
            module: "diff".into(),
            category: COMPARISON.into(),
            id: cmp.key.clone(),
        },
        change: Change::field("body", b"first writer"),
        author: Author::UiUser,
    };
    let racy = Racy {
        inner: &s,
        intruder: Cell::new(Some(vec![intruder])),
        before: true,
        window: RefCell::default(),
        landed: Cell::new(false),
    };
    let err = block_on(store_comparison(&view(&racy, &c), &cmp))
        .unwrap()
        .unwrap_err();
    assert!(conflict(&err), "{err:?}");
    // our write carried the later stamp: the record must still read as the first writer's body.
    assert_eq!(body_of(&s, &cmp.key).as_deref(), Some("first writer"));
}

#[test]
fn three_writers_converge_on_the_earliest_body() {
    let (s, c) = open("race-three");
    let cmp = comparison(H1);
    let other = |body: &[u8]| LocalChange {
        record: RecordId {
            module: "diff".into(),
            category: COMPARISON.into(),
            id: cmp.key.clone(),
        },
        change: Change::field("body", body),
        author: Author::UiUser,
    };
    let racy = Racy {
        inner: &s,
        intruder: Cell::new(Some(vec![other(b"first"), other(b"second")])),
        before: true,
        window: RefCell::default(),
        landed: Cell::new(false),
    };
    // ours is the third and latest write: the record must read as the first body afterwards.
    let err = block_on(store_comparison(&view(&racy, &c), &cmp))
        .unwrap()
        .unwrap_err();
    assert!(conflict(&err), "{err:?}");
    assert_eq!(body_of(&s, &cmp.key).as_deref(), Some("first"));
}

/// Same key, same analyzers, a different body: a valid comparison of the key that is not ours.
fn intruder_of(cmp: &Comparison) -> Comparison {
    let mut other = cmp.clone();
    other.analyzers[0].limits = vec![anvil_diff::model::Limit {
        code: "evidence_dropped".into(),
        text: "o-1: identifier_absent".into(),
    }];
    other
}

#[test]
fn a_read_during_the_restore_window_never_returns_the_intruder() {
    let (s, c) = open("window");
    let cmp = comparison(H1);
    let other = intruder_of(&cmp);
    assert_ne!(encode(&other), encode(&cmp));
    let intruder = LocalChange {
        record: RecordId {
            module: "diff".into(),
            category: COMPARISON.into(),
            id: cmp.key.clone(),
        },
        change: Change::field("body", encode(&other).as_bytes()),
        author: Author::UiUser,
    };
    let racy = Racy {
        inner: &s,
        intruder: Cell::new(Some(vec![intruder])),
        before: false,
        window: RefCell::default(),
        landed: Cell::new(false),
    };
    let err = block_on(store_comparison(&view(&racy, &c), &cmp))
        .unwrap()
        .unwrap_err();
    assert!(conflict(&err), "{err:?}");
    // the restore wrote once: the read just before it saw the earliest body, not the intruder's.
    assert_eq!(*racy.window.borrow(), vec![Some(encode(&cmp))]);
}

#[test]
fn an_interrupted_race_never_serves_the_intruder_body() {
    let (s, c) = open("interrupted");
    let cmp = comparison(H1);
    let other = intruder_of(&cmp);
    let v = view(&s, &c);
    write_raw(&v, &cmp.key, &encode(&cmp));
    write_raw(&v, &cmp.key, &encode(&other));
    // killed before any restore: the intruder's body is the current one ...
    assert_eq!(body_of(&s, &cmp.key), Some(encode(&other)));
    // ... and is still never served; the earliest body is.
    let served = block_on(stored_comparison(&v, &cmp.key)).unwrap().unwrap();
    assert_eq!(served.map(|c| encode(&c)), Some(encode(&cmp)));
}

#[test]
fn a_body_written_before_a_delete_is_never_served() {
    let (s, c) = open("delete");
    let cmp = comparison(H1);
    let other = intruder_of(&cmp);
    let v = view(&s, &c);
    write_raw(&v, &cmp.key, &encode(&cmp));
    block_on(v.apply(&[(COMPARISON.into(), cmp.key.clone(), Change::Delete)]))
        .unwrap()
        .unwrap();
    // deleted: nothing is served, and a new body is stored as the first of the record.
    assert_eq!(
        block_on(stored_comparison(&v, &cmp.key)).unwrap().unwrap(),
        None
    );
    assert!(block_on(store_comparison(&v, &other)).unwrap().unwrap());
    let served = block_on(stored_comparison(&v, &cmp.key)).unwrap().unwrap();
    assert_eq!(served.map(|c| encode(&c)), Some(encode(&other)));
}

#[test]
fn revalidate_reports_a_record_whose_earliest_body_is_not_text() {
    let (s, c) = open("revalidate-bytes");
    let v = view(&s, &c);
    block_on(v.apply(&[(
        COMPARISON.into(),
        "c".repeat(64),
        Change::field("body", &[0xff, 0xfe]),
    )]))
    .unwrap()
    .unwrap();
    let records = vec![(COMPARISON.to_string(), "c".repeat(64))];
    let problems = block_on(Module::<anvil_sqlite::SqliteStore>::revalidate(
        &Diff, &records, &v,
    ))
    .unwrap()
    .unwrap();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].id, "comparison_unreadable");
}
