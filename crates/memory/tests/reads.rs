//! ST-62: what a write reads. An assertion on a store with many pieces reads no whole
//! attestation, edge or knowledge category for its reconcile, and `memory reconcile` still does.

use std::cell::RefCell;

use arbitre_core::{
    ApplyError, Author, DeviceId, Facet, LocalChange, Position, RecordId, RecordIndex, RecordState,
    Report, SimClock, SimStore, Stamp, Store, StoreError, Watermark, Write, ready,
};
use arbitre_memory::ops::{self, AssertReq, Ctx};
use arbitre_memory::record::{Attest, Project};

/// A store that remembers which categories were read whole.
struct Spy {
    inner: SimStore,
    whole: RefCell<Vec<String>>,
}

impl Store for Spy {
    async fn device(&self) -> Result<DeviceId, StoreError> {
        self.inner.device().await
    }
    async fn reserve_stamp(&self, pt: u64) -> Result<Stamp, ApplyError> {
        self.inner.reserve_stamp(pt).await
    }
    async fn apply_local(&self, pt: u64, c: &[LocalChange]) -> Result<Vec<Write>, ApplyError> {
        self.inner.apply_local(pt, c).await
    }
    async fn apply(&self, batch: &[Write]) -> Result<Report, ApplyError> {
        self.inner.apply(batch).await
    }
    async fn writes_of(&self, r: &RecordId) -> Result<Vec<Write>, StoreError> {
        self.inner.writes_of(r).await
    }
    async fn state(&self, r: &RecordId) -> Result<Option<RecordState>, StoreError> {
        self.inner.state(r).await
    }
    async fn records(
        &self,
        module: &str,
        category: &str,
    ) -> Result<Vec<(RecordId, RecordState)>, StoreError> {
        self.whole.borrow_mut().push(category.into());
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

impl RecordIndex for Spy {
    async fn lookup(
        &self,
        facet: &Facet,
        key: &str,
    ) -> Result<Vec<(RecordId, RecordState)>, StoreError> {
        // The sim store answers by a scan; the SQLite adapter by a table.
        self.inner.lookup(facet, key).await
    }
}

#[test]
fn a_write_reads_no_whole_big_category_for_its_reconcile_and_the_full_pass_does() {
    let spy = Spy {
        inner: SimStore::new(DeviceId::from_u128(1)),
        whole: RefCell::new(Vec::new()),
    };
    let clock = SimClock::new(1_000);
    let project = Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: vec!["r1".into()],
    };
    let by = Attest {
        author: "s-0".into(),
        verified: true,
        tool: None,
        revision: None,
        fingerprints: None,
    };
    let say = |n: u32| {
        clock.advance(1);
        let seed = format!("seed-{n}");
        let req = AssertReq {
            kinds: vec!["finding".into()],
            statement: format!("claim {n}"),
            concerns: vec![],
            links: vec![],
            attest: by.clone(),
        };
        let ctx = Ctx::new(&clock, Author::CliUser, &seed);
        ready(ops::assert(&spy, &ctx, &project, &req)).unwrap();
    };
    for n in 0..5 {
        say(n);
    }
    spy.whole.borrow_mut().clear();
    say(99);
    let read = spy.whole.borrow().clone();
    // `apply_items` (core) still scans the items and edges; ST-62 leaves it (named ceiling).
    for big in ["attestation", "knowledge", "knowledge-edge"] {
        assert!(!read.iter().any(|c| c == big), "{big} read whole: {read:?}");
    }
    spy.whole.borrow_mut().clear();
    ready(ops::reconcile(
        &spy,
        &Ctx::new(&clock, Author::CliUser, "r"),
        "user",
    ))
    .unwrap();
    let read = spy.whole.borrow().clone();
    for big in ["attestation", "knowledge", "knowledge-edge"] {
        assert!(
            read.iter().any(|c| c == big),
            "the full pass reads {big}: {read:?}"
        );
    }
}
