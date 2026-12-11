//! ST-06 properties on simulated stores (PROP-ST06-1, PROP-ST06-2; RG-ST06-3.3, 1.4).

use std::collections::BTreeMap;

use arbitre_core::*;
use arbitre_plan::Plan;

const NOW: u64 = 1_768_485_900_000;

struct R {
    store: SimStore,
    clock: SimClock,
}

fn replica(n: u128) -> R {
    R {
        store: SimStore::new(DeviceId::from_u128(n)),
        clock: SimClock::new(NOW),
    }
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn inp(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

fn text(v: &Value, k: &str) -> String {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::Str(t)) => t.clone(),
            other => panic!("{k}: {other:?}"),
        },
        _ => panic!("not an object"),
    }
}

impl R {
    fn view(&self) -> ModuleStore<'_, SimStore> {
        ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock)
    }

    fn call(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let ctx = Context {
            projects: &[],
            author: Author::CliUser,
            clock: &self.clock,
            store: self.view(),
            ai: None,
            principal: Principal::LocalCli,
        };
        ready(Module::<SimStore>::execute(
            &Plan::default(),
            name,
            input,
            &ctx,
        ))
    }

    fn add(&self, kv: &[(&str, Value)]) -> String {
        let mut all = vec![("title", s("t")), ("type", s("gesture"))];
        all.extend(kv.iter().cloned());
        text(&self.call("plan.add", inp(&all)).expect("add"), "id")
    }

    /// Stack order as ids, checking the positions are 1..n.
    fn order(&self) -> Vec<String> {
        let l = self.call("plan.list", inp(&[])).expect("list");
        let Value::Object(o) = l else { panic!() };
        let Some(Value::List(items)) = o.get("items") else {
            panic!()
        };
        for (i, it) in items.iter().enumerate() {
            let Value::Object(f) = it else { panic!() };
            assert_eq!(f["position"], Value::Int(i as i64 + 1));
        }
        items.iter().map(|i| text(i, "id")).collect()
    }

    fn ranks(&self) -> BTreeMap<String, Option<String>> {
        ready(self.view().records("item"))
            .expect("records")
            .into_iter()
            .map(|(id, st)| (id, st.text("rank")))
            .collect()
    }

    fn sync_to(&self, other: &R) {
        let batch: Vec<_> = ready(self.store.writes_since(Position::START))
            .expect("writes")
            .into_iter()
            .map(|(_, w)| w)
            .collect();
        ready(other.store.apply(&batch)).expect("merge");
    }
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

#[test]
fn only_insertion_move_and_apply_change_a_rank() {
    // PROP-ST06-1: a stream of events, a moving clock, weights and edges.
    for seed in 1..=5 {
        let r = replica(1);
        let mut rng = Lcg(seed);
        let mut ids: Vec<String> = vec![];
        for step in 0..40 {
            let before = r.ranks();
            let pick =
                |rng: &mut Lcg, ids: &[String]| ids[rng.next(ids.len() as u64) as usize].clone();
            let added = match (rng.next(7), ids.is_empty()) {
                (0, _) | (_, true) => {
                    let p = ["high", "normal", "low"][rng.next(3) as usize];
                    let u = ["yes", "no"][rng.next(2) as usize];
                    let id = r.add(&[("priority", s(p)), ("urgent", s(u))]);
                    ids.push(id.clone());
                    Some(id)
                }
                (1, _) => {
                    let id = pick(&mut rng, &ids);
                    let _ = r.call(
                        "plan.edit",
                        inp(&[
                            ("id", s(&id)),
                            ("priority", s("high")),
                            ("urgent", s("yes")),
                        ]),
                    );
                    None
                }
                (2, _) => {
                    let id = pick(&mut rng, &ids);
                    let _ = r.call(
                        "plan.edit",
                        inp(&[
                            ("id", s(&id)),
                            ("minutes", Value::Int(1 + rng.next(2400) as i64)),
                        ]),
                    );
                    None
                }
                (3, _) => {
                    let id = pick(&mut rng, &ids);
                    let _ = r.call("plan.done", inp(&[("id", s(&id))]));
                    None
                }
                (4, _) => {
                    let (a, b) = (pick(&mut rng, &ids), pick(&mut rng, &ids));
                    r.clock.advance(1);
                    let op = ItemOp::AddEdge {
                        name: "blocks".into(),
                        from: a,
                        to: b,
                    };
                    let _ = ready(r.view().apply_items(&[], &[op]));
                    None
                }
                (5, _) => {
                    let w = Value::Int(rng.next(101) as i64);
                    r.call("plan.weights.set", inp(&[("urgency", w)]))
                        .expect("weights");
                    None
                }
                _ => {
                    r.clock.advance(3_600_000);
                    None
                }
            };
            let _ = r.order(); // a read: first sight only
            let after = r.ranks();
            for (id, rank) in &before {
                assert_eq!(
                    after.get(id),
                    Some(rank),
                    "seed {seed} step {step}: {id} changed rank"
                );
            }
            assert!(after.len() <= before.len() + usize::from(added.is_some()));
        }
        let order = r.order();
        let live: std::collections::BTreeSet<_> = order.iter().collect();
        assert_eq!(live.len(), order.len(), "no position shared");
    }
}

#[test]
fn replicas_merge_to_one_total_order_and_lose_no_item() {
    // PROP-ST06-2 and matrix US-1 rows 9 to 11.
    let (a, b) = (replica(1), replica(2));
    let base: Vec<String> = (0..6).map(|_| a.add(&[])).collect();
    a.sync_to(&b);
    // Both add at the same place: equal keys, a tie; both move different items.
    let (xa, xb) = (a.add(&[]), b.add(&[]));
    a.call(
        "plan.move",
        inp(&[("id", s(&base[5])), ("to", Value::Int(1))]),
    )
    .unwrap();
    b.call(
        "plan.move",
        inp(&[("id", s(&base[4])), ("to", Value::Int(1))]),
    )
    .unwrap();
    // Both move the same item: the later write wins.
    a.call(
        "plan.move",
        inp(&[("id", s(&base[0])), ("to", Value::Int(3))]),
    )
    .unwrap();
    b.clock.advance(10);
    b.call(
        "plan.move",
        inp(&[("id", s(&base[0])), ("to", Value::Int(5))]),
    )
    .unwrap();
    let b_rank = b.ranks()[&base[0]].clone();
    a.sync_to(&b);
    b.sync_to(&a);
    let (oa, ob) = (a.order(), b.order());
    assert_eq!(oa, ob, "the same order on both replicas");
    assert_eq!(oa.len(), 8, "no item lost");
    for id in base.iter().chain([&xa, &xb]) {
        assert!(oa.contains(id), "{id}");
    }
    assert_eq!(a.ranks()[&base[0]], b_rank, "later write wins");
    // A move next to a tie still works and keeps the order total.
    let target = oa[2].clone();
    let moved = a
        .call(
            "plan.move",
            inp(&[("id", s(&target)), ("to", Value::Int(7))]),
        )
        .unwrap();
    assert_eq!(text(&moved, "id"), target);
    let after = a.order();
    assert_eq!(after.len(), 8);
    assert_eq!(after[6], target);
}

#[test]
fn a_change_of_current_gesture_is_announced_exactly_once_and_nothing_else() {
    let mut announced = 0;
    // PROP-ST06-3: arrivals, urgent arrivals, questions, edges, closures, moves, a clock.
    for seed in 1..=6 {
        let r = replica(1);
        let mut rng = Lcg(seed);
        let mut ids: Vec<String> = vec![];
        let mut prev: Option<String> = None; // the gesture shown by the last `now`
        for step in 0..60 {
            let pick =
                |rng: &mut Lcg, ids: &[String]| ids[rng.next(ids.len() as u64) as usize].clone();
            let mut cleared: Option<String> = None; // a pilot action on this item
            match (rng.next(9), ids.is_empty()) {
                (0..=2, _) | (_, true) => {
                    let u = ["yes", "no"][rng.next(2) as usize];
                    let t = ["gesture", "decision"][rng.next(2) as usize];
                    ids.push(r.add(&[("urgent", s(u)), ("type", s(t))]));
                }
                (3, _) => {
                    let id = pick(&mut rng, &ids);
                    if r.call("plan.done", inp(&[("id", s(&id))])).is_ok() {
                        cleared = Some(id);
                    }
                }
                (4, _) => {
                    let id = pick(&mut rng, &ids);
                    let to = Value::Int(1 + rng.next(3) as i64);
                    if r.call("plan.move", inp(&[("id", s(&id)), ("to", to)]))
                        .is_ok()
                    {
                        cleared = Some(id);
                    }
                }
                (5, _) => {
                    let id = pick(&mut rng, &ids);
                    let p = ["high", "low"][rng.next(2) as usize];
                    if r.call("plan.edit", inp(&[("id", s(&id)), ("priority", s(p))]))
                        .is_ok()
                    {
                        cleared = Some(id);
                    }
                }
                (6, _) => {
                    let (a, b) = (pick(&mut rng, &ids), pick(&mut rng, &ids));
                    r.clock.advance(1);
                    let op = ItemOp::AddEdge {
                        name: "blocks".into(),
                        from: a,
                        to: b,
                    };
                    let _ = ready(r.view().apply_items(&[], &[op]));
                }
                (7, _) => {
                    let w = Value::Int(rng.next(101) as i64);
                    r.call("plan.weights.set", inp(&[("priority", w)]))
                        .expect("weights");
                    r.clock.advance(300_000);
                }
                _ => {}
            }
            if cleared.is_some() && cleared == prev {
                prev = None;
            }
            let v = r.call("plan.now", inp(&[])).expect("now");
            let Value::Object(o) = &v else { panic!() };
            let now = o.get("current").map(|c| text(c, "id"));
            let said = o.contains_key("announcement");
            let expected = prev.is_some() && now != prev;
            assert_eq!(
                said, expected,
                "seed {seed} step {step}: prev {prev:?} now {now:?}"
            );
            // a second look right after is silent
            let again = r.call("plan.now", inp(&[])).expect("now");
            assert!(matches!(&again, Value::Object(o) if !o.contains_key("announcement")));
            announced += usize::from(said);
            prev = now;
        }
    }
    assert!(
        announced >= 10,
        "the stream must exercise announcements: {announced}"
    );
}

/// A store that counts the calls it receives (PROP-ST06-4).
struct Counting {
    inner: SimStore,
    calls: std::cell::Cell<usize>,
}

impl Counting {
    fn hit(&self) {
        self.calls.set(self.calls.get() + 1);
    }
}

impl Store for Counting {
    async fn device(&self) -> Result<DeviceId, StoreError> {
        self.hit();
        self.inner.device().await
    }
    async fn reserve_stamp(&self, pt: u64) -> Result<Stamp, ApplyError> {
        self.hit();
        self.inner.reserve_stamp(pt).await
    }
    async fn apply_local(&self, pt: u64, c: &[LocalChange]) -> Result<Vec<Write>, ApplyError> {
        self.hit();
        self.inner.apply_local(pt, c).await
    }
    async fn apply(&self, b: &[Write]) -> Result<Report, ApplyError> {
        self.hit();
        self.inner.apply(b).await
    }
    async fn writes_of(&self, r: &RecordId) -> Result<Vec<Write>, StoreError> {
        self.hit();
        self.inner.writes_of(r).await
    }
    async fn state(&self, r: &RecordId) -> Result<Option<RecordState>, StoreError> {
        self.hit();
        self.inner.state(r).await
    }
    async fn records(&self, m: &str, c: &str) -> Result<Vec<(RecordId, RecordState)>, StoreError> {
        self.hit();
        self.inner.records(m, c).await
    }
    async fn writes_since(&self, p: Position) -> Result<Vec<(Position, Write)>, StoreError> {
        self.hit();
        self.inner.writes_since(p).await
    }
    async fn watermark(&self, p: DeviceId) -> Result<Option<Watermark>, StoreError> {
        self.hit();
        self.inner.watermark(p).await
    }
    async fn advance_watermark(&self, p: DeviceId, to: Watermark) -> Result<(), StoreError> {
        self.hit();
        self.inner.advance_watermark(p, to).await
    }
}

/// Store calls of one `plan.<name>` on a ranked stack of `n` items.
fn calls_for(name: &str, n: usize) -> usize {
    let store = Counting {
        inner: SimStore::new(DeviceId::from_u128(1)),
        calls: 0.into(),
    };
    let clock = SimClock::new(NOW);
    let by_agents = ModuleStore::new(&store, "agents", Author::Assistant, &clock);
    let ops: Vec<ItemOp> = (0..n)
        .map(|_| ItemOp::Create {
            id: None,
            kind: ItemType::Gesture,
            title: "t".into(),
            recipient: Recipient::Pilot,
            origin_object: None,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: vec![],
        })
        .collect();
    ready(by_agents.apply_items(&[], &ops)).expect("batch");
    let ctx = Context {
        projects: &[],
        author: Author::CliUser,
        clock: &clock,
        store: ModuleStore::new(&store, "plan", Author::CliUser, &clock),
        ai: None,
        principal: Principal::LocalCli,
    };
    let run = || {
        ready(Module::<Counting>::execute(
            &Plan::default(),
            name,
            inp(&[]),
            &ctx,
        ))
        .expect(name)
    };
    run(); // first sight ranks the batch
    store.calls.set(0);
    run();
    store.calls.get()
}

#[test]
fn displaying_the_stack_reads_a_constant_number_of_times() {
    // PROP-ST06-4, RG-ST06-G.2
    for name in ["plan.list", "plan.now"] {
        let counts: Vec<usize> = [10, 100, 400].iter().map(|&n| calls_for(name, n)).collect();
        assert!(counts[0] > 0, "{name}: the counter sees the reads");
        assert!(counts.iter().all(|&c| c == counts[0]), "{name}: {counts:?}");
    }
}
