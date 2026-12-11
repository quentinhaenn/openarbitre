//! ST-15a: reconcile and apply on the simulator (`.ctdd/stories/ST-15a/02_specs.md`, cases 18 to 36, P-1 to P-6).

use std::cell::Cell;

use arbitre_core::*;
use arbitre_plan::agenda::{
    Agenda, AgendaError, Block, Event, OwnBlock, Patch, Response, SimAgenda,
};
use arbitre_plan::blocksync::{Applied, SyncError, apply, sync};
use arbitre_plan::reconcile::{Op, ReconcileError, reconcile};

/// 2026-01-15 00:00 UTC.
const D0: i64 = 1_768_435_200_000;
const H: i64 = 3_600_000;
const WIN: (i64, i64) = (D0, D0 + 24 * H);

fn ev(id: &str, from_h: i64, to_h: i64) -> Event {
    Event {
        id: id.into(),
        start: D0 + from_h * H,
        end: D0 + to_h * H,
        all_day: false,
        response: Response::Accepted,
        free: false,
        own: false,
        title: String::new(),
        environment: None,
    }
}

fn blk(key: &str, title: &str, from_h: i64, to_h: i64) -> Block {
    Block {
        key: key.into(),
        title: title.into(),
        start: D0 + from_h * H,
        end: D0 + to_h * H,
        environment: None,
    }
}

/// An own event as an earlier run left it: `written` is the span unless given.
fn put(
    sim: &SimAgenda,
    id: &str,
    key: &str,
    title: &str,
    span: (i64, i64),
    written: Option<(i64, i64)>,
) {
    let mut e = ev(id, span.0, span.1);
    e.own = true;
    let w = written.map(|(a, z)| (D0 + a * H, D0 + z * H));
    sim.add_marked(e, key, title, w);
}

fn own(sim: &SimAgenda) -> Vec<OwnBlock> {
    ready(sim.own_blocks(0, i64::MAX)).unwrap()
}

fn run(sim: &dyn Agenda, wanted: &[Block]) -> Applied {
    ready(sync(sim, WIN, wanted)).unwrap()
}

fn ids(ops: &[Op]) -> Vec<&str> {
    ops.iter()
        .map(|o| match o {
            Op::Create(_) => "",
            Op::Update { id, .. } | Op::Delete { id } => id.as_str(),
        })
        .collect()
}

/// A calendar that fails every write from the `n`th on, until healed.
struct Flaky {
    inner: SimAgenda,
    writes: Cell<usize>,
    fail_from: Cell<Option<usize>>,
}

impl Flaky {
    fn new(inner: SimAgenda, fail_from: Option<usize>) -> Self {
        Flaky {
            inner,
            writes: Cell::new(0),
            fail_from: fail_from.into(),
        }
    }
    fn gate(&self) -> Result<(), AgendaError> {
        let n = self.writes.get();
        self.writes.set(n + 1);
        match self.fail_from.get() {
            Some(f) if n >= f => Err(AgendaError::Unreachable),
            _ => Ok(()),
        }
    }
}

impl Agenda for Flaky {
    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        self.inner.events(from, to)
    }
    fn own_blocks(
        &self,
        from: i64,
        to: i64,
    ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>> {
        self.inner.own_blocks(from, to)
    }
    fn create<'a>(&'a self, b: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
        Box::pin(async move {
            self.gate()?;
            self.inner.create(b).await
        })
    }
    fn update<'a>(
        &'a self,
        id: &'a str,
        p: &'a Patch,
    ) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        Box::pin(async move {
            self.gate()?;
            self.inner.update(id, p).await
        })
    }
    fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        Box::pin(async move {
            self.gate()?;
            self.inner.delete(id).await
        })
    }
}

const K1: &str = "2026-01-15/k1";
const K2: &str = "2026-01-15/k2";
const K3: &str = "2026-01-15/k3";

#[test]
fn case_1_3_a_run_creates_and_the_second_does_nothing() {
    let sim = SimAgenda::default();
    let w = [blk(K1, "Focus", 10, 12)];
    let r = run(&sim, &w);
    assert_eq!((r.done.len(), r.skipped.len(), r.stopped), (1, 0, None));
    assert_eq!(own(&sim).len(), 1);
    assert_eq!(run(&sim, &w), Applied::default());
}

#[test]
fn cases_18_19_foreign_events_are_never_touched() {
    let sim = SimAgenda::default();
    sim.add(ev("m1", 9, 10));
    sim.add(ev("m2", 10, 11));
    let mut tagged = ev("tag", 12, 13);
    tagged.own = true;
    sim.add(tagged);
    assert_eq!(run(&sim, &[]), Applied::default());
    put(&sim, "a", K1, "Focus", (14, 15), None);
    put(&sim, "b", K2, "Focus", (15, 16), None);
    let r = run(&sim, &[blk(K1, "Focus", 14, 15)]);
    assert_eq!(ids(&r.done), ["b"]);
    let left: Vec<String> = ready(sim.events(0, i64::MAX))
        .unwrap()
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(left, ["m1", "m2", "tag", "a"]);
}

#[test]
fn case_27_an_outage_stops_the_run_and_the_next_finishes_it() {
    let flaky = Flaky::new(SimAgenda::default(), Some(1));
    let w = [
        blk(K1, "t", 9, 10),
        blk(K2, "t", 10, 11),
        blk(K3, "t", 11, 12),
    ];
    let r = ready(sync(&flaky, WIN, &w)).unwrap();
    assert_eq!(
        (r.done.len(), r.skipped.len(), r.stopped),
        (1, 0, Some(AgendaError::Unreachable))
    );
    assert_eq!(flaky.writes.get(), 2, "the third write is not tried");
    assert_eq!(own(&flaky.inner).len(), 1);
    flaky.fail_from.set(None);
    let r = ready(sync(&flaky, WIN, &w)).unwrap();
    assert_eq!((r.done.len(), r.stopped), (2, None));
    let mut keys: Vec<String> = own(&flaky.inner).into_iter().map(|o| o.key).collect();
    keys.sort();
    assert_eq!(keys, [K1, K2, K3]);
}

#[test]
fn case_27_credentials_also_stop_the_run() {
    let sim = SimAgenda::default();
    sim.set_failure(Some(AgendaError::CredentialsUnavailable));
    let ops = vec![
        Op::Create(blk(K1, "t", 9, 10)),
        Op::Create(blk(K2, "t", 10, 11)),
    ];
    let r = ready(apply(&sim, ops));
    assert_eq!(
        (r.done.len(), r.stopped),
        (0, Some(AgendaError::CredentialsUnavailable))
    );
}

#[test]
fn case_28_a_block_written_but_unanswered_is_seen_and_not_repeated() {
    let sim = SimAgenda::default();
    ready(sim.create(&blk(K1, "t", 9, 10))).unwrap();
    assert_eq!(run(&sim, &[blk(K1, "t", 9, 10)]), Applied::default());
}

#[test]
fn case_29_an_event_gone_since_the_read_is_skipped_and_the_run_goes_on() {
    let sim = SimAgenda::default();
    let ops = vec![
        Op::Update {
            id: "ghost".into(),
            patch: Patch {
                title: Some("x".into()),
                span: None,
            },
        },
        Op::Delete { id: "ghost".into() },
        Op::Create(blk(K1, "t", 9, 10)),
    ];
    let r = ready(apply(&sim, ops));
    assert_eq!((r.skipped.len(), r.done.len(), r.stopped), (2, 1, None));
}

#[test]
fn case_30_two_devices_with_one_plan_make_one_block_per_key() {
    let sim = SimAgenda::default();
    let w = [blk(K1, "t", 9, 10), blk(K2, "t", 10, 11)];
    let stale = own(&sim);
    let ops = reconcile(WIN, &w, &stale).unwrap();
    let (a, b) = (ready(apply(&sim, ops.clone())), ready(apply(&sim, ops)));
    assert_eq!((a.done.len(), a.skipped.len()), (2, 0));
    assert_eq!((b.done.len(), b.skipped.len()), (0, 2));
    assert_eq!(own(&sim).len(), 2);
}

#[test]
fn case_31_two_devices_delete_the_same_copies_once() {
    let sim = SimAgenda::default();
    put(&sim, "a", K1, "t", (9, 10), Some((9, 10)));
    put(&sim, "b", K1, "t", (9, 10), Some((9, 10)));
    put(&sim, "c", K1, "t", (9, 10), Some((9, 10)));
    let w = [blk(K1, "t", 9, 10)];
    let ops = reconcile(WIN, &w, &own(&sim)).unwrap();
    assert_eq!(ids(&ops), ["b", "c"]);
    let (a, b) = (ready(apply(&sim, ops.clone())), ready(apply(&sim, ops)));
    assert_eq!((a.done.len(), a.skipped.len()), (2, 0));
    assert_eq!((b.done.len(), b.skipped.len()), (0, 2));
    assert_eq!(own(&sim).len(), 1);
}

#[test]
fn case_35_a_block_moved_out_of_the_window_is_proposed_again_and_skipped() {
    let sim = SimAgenda::default();
    put(&sim, "a", K1, "t", (30, 31), Some((10, 11)));
    let r = run(&sim, &[blk(K1, "t", 10, 11)]);
    assert_eq!((r.done.len(), r.skipped.len(), r.stopped), (0, 1, None));
    assert_eq!(own(&sim).len(), 1);
}

#[test]
fn case_36_a_block_with_a_guest_is_not_deleted() {
    let sim = SimAgenda::default();
    put(&sim, "a", K1, "t", (9, 10), None);
    assert!(sim.set_guest("a"));
    assert_eq!(run(&sim, &[]), Applied::default());
    assert_eq!(ready(sim.events(0, i64::MAX)).unwrap().len(), 1);
}

#[test]
fn hand_moves_survive_a_run_and_the_title_is_restored() {
    let sim = SimAgenda::default();
    let id = ready(sim.create(&blk(K1, "Focus", 10, 12))).unwrap();
    assert!(sim.touch(&id, D0 + 15 * H, D0 + 17 * H));
    let w = [blk(K1, "Focus", 10, 12)];
    assert_eq!(run(&sim, &w), Applied::default());
    ready(sim.update(
        &id,
        &Patch {
            title: Some("Meeting".into()),
            span: None,
        },
    ))
    .unwrap();
    assert_eq!(run(&sim, &w).done.len(), 1);
    let o = &own(&sim)[0];
    assert_eq!((o.title.as_str(), o.start), ("Focus", D0 + 15 * H));
    assert_eq!(run(&sim, &w), Applied::default());
}

#[test]
fn sync_errors_write_nothing() {
    let sim = SimAgenda::default();
    sim.set_failure(Some(AgendaError::Unreachable));
    let r = ready(sync(&sim, WIN, &[blk(K1, "t", 9, 10)]));
    assert_eq!(r, Err(SyncError::Agenda(AgendaError::Unreachable)));
    sim.set_failure(None);
    let r = ready(sync(&sim, WIN, &[blk(K1, "t", 9, 10), blk(K1, "u", 9, 10)]));
    assert_eq!(
        r,
        Err(SyncError::Reconcile(ReconcileError::DuplicateKey(
            K1.into()
        )))
    );
    assert!(own(&sim).is_empty());
}

// --- properties: seeded generator, no dependency ---

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
    fn span(&mut self) -> (i64, i64) {
        let s = self.next(20) as i64;
        (s, s + 1 + self.next(3) as i64)
    }
}

/// A random calendar: meetings, own copies (touched or not), one own block out of the window;
/// and a random wanted list.
fn world(seed: u64) -> (SimAgenda, Vec<Block>) {
    let mut r = Rng(seed);
    let sim = SimAgenda::default();
    for i in 0..3 {
        let (a, z) = r.span();
        sim.add(ev(&format!("m{i}"), a, z));
    }
    let mut wanted = Vec::new();
    for k in 0..6 {
        let key = format!("2026-01-15/k{k}");
        for c in 0..[0, 1, 1, 2][r.next(4) as usize] {
            let span = r.span();
            let written = match r.next(4) {
                0 | 1 => Some(span),
                2 => Some(r.span()),
                _ => None,
            };
            let title = ["t", "x"][r.next(2) as usize];
            put(&sim, &format!("o{k}{c}"), &key, title, span, written);
        }
        if r.next(2) == 0 {
            let (a, z) = r.span();
            wanted.push(blk(&key, ["t", "w"][r.next(2) as usize], a, z));
        }
    }
    put(&sim, "far", "2026-01-15/far", "t", (30, 31), Some((30, 31)));
    (sim, wanted)
}

const SEEDS: u64 = 400;

fn shot(sim: &SimAgenda) -> Vec<(String, i64, i64)> {
    let mut v: Vec<_> = ready(sim.events(0, i64::MAX))
        .unwrap()
        .into_iter()
        .map(|e| (e.id, e.start, e.end))
        .collect();
    v.sort();
    v
}

fn in_win(o: &OwnBlock) -> bool {
    o.start >= WIN.0 && o.end <= WIN.1
}

#[test]
fn p1_p2_ownership_and_idempotence() {
    for seed in 0..SEEDS {
        let (sim, wanted) = world(seed);
        let before = own(&sim);
        let ops = reconcile(WIN, &wanted, &before).unwrap();
        for id in ids(&ops).into_iter().filter(|i| !i.is_empty()) {
            assert!(before.iter().any(|o| o.id == id), "seed {seed}: {id}");
        }
        let foreign: Vec<_> = shot(&sim)
            .into_iter()
            .filter(|e| e.0.starts_with('m'))
            .collect();
        ready(apply(&sim, ops));
        let after: Vec<_> = shot(&sim)
            .into_iter()
            .filter(|e| e.0.starts_with('m'))
            .collect();
        assert_eq!(foreign, after, "seed {seed}");
        assert_eq!(
            reconcile(WIN, &wanted, &own(&sim)),
            Ok(vec![]),
            "seed {seed}"
        );
    }
}

fn touched(o: &OwnBlock) -> bool {
    o.written != Some((o.start, o.end))
}

#[test]
fn p3_p4_convergence_and_minimality_from_the_definition() {
    for seed in 0..SEEDS {
        let (sim, wanted) = world(seed);
        let before: Vec<OwnBlock> = own(&sim).into_iter().filter(in_win).collect();
        let mut expect = 0;
        for k in 0..6 {
            let key = format!("2026-01-15/k{k}");
            let mut have: Vec<&OwnBlock> = before.iter().filter(|o| o.key == key).collect();
            have.sort_by_key(|o| (!touched(o), o.id.clone()));
            match (wanted.iter().find(|w| w.key == key), have.first()) {
                (None, _) => expect += have.len(),
                (Some(_), None) => expect += 1,
                (Some(w), Some(s)) => {
                    let span = !touched(s) && (s.start, s.end) != (w.start, w.end);
                    expect += have.len() - 1 + usize::from(span || s.title != w.title);
                }
            }
        }
        let ops = reconcile(WIN, &wanted, &own(&sim)).unwrap();
        assert_eq!(ops.len(), expect, "seed {seed}");
        ready(apply(&sim, ops));
        let after: Vec<OwnBlock> = own(&sim).into_iter().filter(in_win).collect();
        for o in &after {
            assert!(
                wanted.iter().any(|w| w.key == o.key),
                "seed {seed}: unwanted {}",
                o.key
            );
        }
        for w in &wanted {
            let got: Vec<&OwnBlock> = after.iter().filter(|o| o.key == w.key).collect();
            assert_eq!(got.len(), 1, "seed {seed}: {}", w.key);
            assert_eq!(got[0].title, w.title, "seed {seed}");
            let was = before
                .iter()
                .find(|o| o.id == got[0].id)
                .map(|o| (o.start, o.end, touched(o)));
            match was {
                Some((s, e, true)) => assert_eq!((got[0].start, got[0].end), (s, e), "seed {seed}"),
                _ => assert_eq!((got[0].start, got[0].end), (w.start, w.end), "seed {seed}"),
            }
        }
    }
}

#[test]
fn p5_the_order_of_the_inputs_does_not_matter() {
    for seed in 0..SEEDS {
        let (sim, wanted) = world(seed);
        let own = own(&sim);
        let base = reconcile(WIN, &wanted, &own);
        let (mut w, mut o) = (wanted.clone(), own.clone());
        let mut r = Rng(seed);
        for i in (1..w.len()).rev() {
            w.swap(i, r.next(i as u64 + 1) as usize);
        }
        for i in (1..o.len()).rev() {
            o.swap(i, r.next(i as u64 + 1) as usize);
        }
        assert_eq!(reconcile(WIN, &w, &o), base, "seed {seed}");
    }
}

#[test]
fn p6_an_outage_at_any_position_ends_like_an_uninterrupted_run() {
    for seed in 0..60 {
        let (sim, wanted) = world(seed);
        run(&sim, &wanted);
        let want = shot(&sim);
        let (sim, wanted) = world(seed);
        let n = reconcile(WIN, &wanted, &own(&sim)).unwrap().len();
        for at in 0..=n {
            let (sim, wanted) = world(seed);
            let f = Flaky::new(sim, Some(at));
            ready(sync(&f, WIN, &wanted)).unwrap();
            f.fail_from.set(None);
            ready(sync(&f, WIN, &wanted)).unwrap();
            assert_eq!(shot(&f.inner), want, "seed {seed} at {at}");
        }
    }
}
