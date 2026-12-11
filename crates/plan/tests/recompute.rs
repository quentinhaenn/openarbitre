//! `plan.recompute` (ST-11 cases 1-19, `.ctdd/stories/ST-11/02_specs.md`).

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use arbitre_core::*;
use arbitre_plan::agenda::{
    Agenda, AgendaError, Block, Event, OwnBlock, Patch, Response, SimAgenda,
};
use arbitre_plan::{Plan, is_plan_question};

/// 2026-01-15 (a Thursday) 14:05 UTC.
const NOW: u64 = 1_768_485_900_000;
/// 2026-01-15 00:00 UTC.
const D0: i64 = 1_768_435_200_000;
const DAY: i64 = 86_400_000;

/// A `SimAgenda` that counts the calendar reads.
struct Counting {
    inner: SimAgenda,
    reads: Cell<u32>,
}

impl Agenda for Counting {
    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        self.reads.set(self.reads.get() + 1);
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
        self.inner.create(b)
    }
    fn update<'a>(
        &'a self,
        id: &'a str,
        p: &'a Patch,
    ) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        self.inner.update(id, p)
    }
    fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        self.inner.delete(id)
    }
}

struct M {
    store: SimStore,
    clock: SimClock,
    plan: Plan,
    cal: Rc<Counting>,
}

fn m(connected: bool) -> M {
    on_device(1, connected)
}

fn on_device(device: u128, connected: bool) -> M {
    let cal = Rc::new(Counting {
        inner: SimAgenda::default(),
        reads: Cell::new(0),
    });
    M {
        store: SimStore::new(DeviceId::from_u128(device)),
        clock: SimClock::new(NOW),
        plan: if connected {
            Plan::with_agenda(Box::new(cal.clone()))
        } else {
            Plan::default()
        },
        cal,
    }
}

fn inp(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn n(x: i64) -> Value {
    Value::Int(x)
}

fn field<'a>(v: &'a Value, k: &str) -> &'a Value {
    match v {
        Value::Object(o) => o.get(k).unwrap_or_else(|| panic!("{k} in {v:?}")),
        _ => panic!("not an object"),
    }
}

fn int(v: &Value, k: &str) -> i64 {
    match field(v, k) {
        Value::Int(x) => *x,
        o => panic!("{k}: {o:?}"),
    }
}

fn text(v: &Value, k: &str) -> String {
    match field(v, k) {
        Value::Str(t) => t.clone(),
        o => panic!("{k}: {o:?}"),
    }
}

fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    match field(v, k) {
        Value::List(l) => l,
        o => panic!("{k}: {o:?}"),
    }
}

/// `(agenda, asked, retired, skipped)` of a `plan.recompute` output.
fn out(v: &Value) -> (String, i64, i64, String) {
    (
        text(v, "agenda"),
        int(v, "asked"),
        int(v, "retired"),
        text(v, "skipped"),
    )
}

/// Day `k` after Thursday 2026-01-15 as a date.
fn date(k: i64) -> String {
    let d = jiff::civil::date(2026, 1, 15) + jiff::Span::new().days(k);
    d.to_string()
}

impl M {
    fn call_as(&self, author: Author, name: &str, input: Value) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let ctx = Context {
            projects: &[],
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "plan", author, &self.clock),
            ai: None,
            principal: match author {
                Author::UiUser => Principal::Pilot,
                Author::CliUser => Principal::LocalCli,
                _ => Principal::Agent { session: None },
            },
        };
        ready(Module::<SimStore>::execute(&self.plan, name, input, &ctx))
    }

    fn call(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        self.call_as(Author::CliUser, name, input)
    }

    fn recompute(&self) -> Value {
        self.call("plan.recompute", inp(&[])).unwrap()
    }

    fn task_with(&self, title: &str, minutes: i64, extra: &[(&str, Value)]) -> String {
        let mut kv = vec![("title", s(title)), ("minutes", n(minutes))];
        kv.extend(extra.iter().cloned());
        text(&self.call("plan.add", inp(&kv)).unwrap(), "id")
    }

    fn hot(&self, title: &str, minutes: i64) -> String {
        self.task_with(title, minutes, &[("urgent", s("yes"))])
    }

    fn edit(&self, id: &str, kv: &[(&str, Value)]) {
        let mut all = vec![("id", s(id))];
        all.extend(kv.iter().cloned());
        self.call("plan.edit", inp(&all)).unwrap();
    }

    /// Two urgent items of 240 minutes (360 a day): the second asks. Returns its id.
    fn urgent_pair(&self) -> String {
        self.hot("u1", 240);
        self.hot("u2", 240);
        let d = self.call("plan.arbitrate", inp(&[])).unwrap();
        text(&list(&d, "questions")[0], "item")
    }

    /// Title to planned day, from `plan.list`.
    fn planned(&self) -> BTreeMap<String, String> {
        let l = self.call("plan.list", inp(&[])).unwrap();
        list(&l, "items")
            .iter()
            .map(|i| (text(i, "title"), text(i, "planned")))
            .collect()
    }

    /// The question items of `plan`, whatever their status.
    fn questions(&self) -> Vec<Item> {
        let view = ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock);
        let (items, _) = ready(view.items()).unwrap();
        items.into_iter().filter(is_plan_question).collect()
    }

    /// Ids of the unanswered, unretired questions.
    fn open_ids(&self) -> BTreeSet<String> {
        (self.questions().into_iter())
            .filter(|i| i.stored == StoredStatus::Active)
            .map(|i| i.id)
            .collect()
    }

    fn answer(&self, id: &str, option: &str) {
        let ops = [ItemOp::Choose {
            id: id.into(),
            option: option.into(),
        }];
        let run = apply_items(
            &self.store,
            &self.clock,
            Author::UiUser,
            Actor::Pilot,
            vec![],
            &ops,
            &[],
        );
        ready(run).expect("answered");
    }

    fn sync_to(&self, other: &M) {
        let all = ready(self.store.writes_since(Position::START)).unwrap();
        let batch: Vec<_> = all.into_iter().map(|(_, w)| w).collect();
        ready(other.store.apply(&batch)).expect("merge");
    }

    /// Number of writes in the store: its position.
    fn writes(&self) -> usize {
        ready(self.store.writes_since(Position::START))
            .unwrap()
            .len()
    }
}

fn all_day(start: i64) -> Event {
    Event {
        id: "off".into(),
        start,
        end: start + DAY,
        all_day: true,
        response: Response::Accepted,
        free: false,
        own: false,
        title: String::new(),
        environment: None,
    }
}

#[test]
fn case_1_an_urgent_item_that_does_not_fit_is_stored_as_a_question_and_no_day_is_planned() {
    let m = m(true);
    let u2 = m.urgent_pair();
    let before = m.planned();
    m.cal.reads.set(0);
    let o = m.recompute();
    assert_eq!(out(&o), ("read".into(), 1, 0, "".into()));
    assert_eq!(text(&o, "day"), date(0));
    assert_eq!(m.cal.reads.get(), 1, "one calendar read per run");
    let q = m.questions();
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].id, format!("plan-q-urgent-{}-{u2}", date(0)));
    assert_eq!(q[0].stored, StoredStatus::Active);
    assert_eq!(m.planned(), before, "no planned day written");
}

#[test]
fn case_2_a_second_recompute_changes_nothing() {
    let m = m(true);
    m.urgent_pair();
    m.recompute();
    let at = m.writes();
    let o = m.recompute();
    assert_eq!(out(&o), ("read".into(), 0, 0, "".into()));
    assert_eq!(m.writes(), at, "no write at all");
}

#[test]
fn case_3_slipped_and_new_items_make_no_question_and_no_move() {
    let m = m(true);
    for t in ["a", "b", "c"] {
        m.task_with(t, 150, &[]);
    }
    let before = m.planned();
    let o = m.recompute();
    assert_eq!(out(&o), ("read".into(), 0, 0, "".into()));
    assert!(m.questions().is_empty());
    assert_eq!(m.planned(), before, "moves are only a proposal");
}

#[test]
fn case_4_apply_after_recompute_finds_the_question_open_and_creates_none() {
    let m = m(false);
    m.urgent_pair();
    m.recompute();
    let o = m.call("plan.arbitrate.apply", inp(&[])).unwrap();
    assert_eq!((int(&o, "asked"), int(&o, "retired")), (0, 0));
    assert!(int(&o, "planned") > 0, "the moves are applied");
    assert_eq!(m.questions().len(), 1);
    let again = m.recompute();
    assert_eq!(out(&again).1, 0);
}

#[test]
fn case_5_a_question_whose_situation_is_gone_is_retired() {
    let m = m(false);
    let u2 = m.urgent_pair();
    m.recompute();
    m.edit(&u2, &[("minutes", n(60))]);
    let o = m.recompute();
    assert_eq!(out(&o), ("none".into(), 0, 1, "".into()));
    assert_eq!(m.questions()[0].stored, StoredStatus::Deleted);
}

#[test]
fn case_6_an_answered_question_is_not_recreated() {
    let m = m(false);
    m.urgent_pair();
    m.recompute();
    let q = m.questions()[0].id.clone();
    m.answer(&q, &format!("plan:{}", date(1)));
    let at = m.writes();
    let o = m.recompute();
    assert_eq!(out(&o), ("none".into(), 0, 0, "".into()));
    assert_eq!(m.writes(), at, "no write");
    assert_eq!(m.questions().len(), 1);
}

#[test]
fn case_7_a_retired_question_is_not_recreated_and_the_write_is_not_refused() {
    let m = m(false);
    let u2 = m.urgent_pair();
    m.recompute();
    m.edit(&u2, &[("minutes", n(60))]);
    m.recompute();
    m.edit(&u2, &[("minutes", n(240))]);
    let o = m.call("plan.recompute", inp(&[])).expect("not refused");
    assert_eq!(out(&o), ("none".into(), 0, 0, "".into()));
    assert_eq!(m.questions().len(), 1, "still the one, Deleted");
    assert_eq!(m.questions()[0].stored, StoredStatus::Deleted);
}

#[test]
fn case_8_yesterdays_question_is_retired_and_todays_is_created() {
    let m = m(false);
    m.urgent_pair();
    m.recompute();
    let old = m.questions()[0].id.clone();
    m.clock.advance(DAY as u64);
    let o = m.recompute();
    assert_eq!(out(&o), ("none".into(), 1, 1, "".into()));
    let open = m.open_ids();
    assert_eq!(open.len(), 1);
    assert!(!open.contains(&old));
    assert!(open.iter().next().unwrap().contains(&date(1)));
}

#[test]
fn case_9_on_a_saturday_nothing_is_stored_retired_or_planned() {
    let m = m(false);
    m.urgent_pair();
    m.recompute();
    let thursday = m.open_ids();
    m.clock.advance(2 * DAY as u64);
    let first = m.recompute();
    assert_eq!(out(&first), ("none".into(), 0, 0, "closed_day".into()));
    assert_eq!(text(&first, "day"), date(2));
    assert_eq!(m.open_ids(), thursday, "Friday's keeps over the weekend");
    assert!(m.planned().values().all(|d| d == "not planned"));
    let at = m.writes();
    m.recompute();
    assert_eq!(m.writes(), at, "ranks were given by the first run");
}

#[test]
fn case_9_on_a_saturday_no_question_is_created() {
    let m = m(false);
    m.clock.advance(2 * DAY as u64);
    m.urgent_pair();
    let o = m.recompute();
    assert_eq!(out(&o), ("none".into(), 0, 0, "closed_day".into()));
    assert!(m.questions().is_empty());
}

#[test]
fn case_10_an_all_day_absence_closes_the_day_after_one_read() {
    let m = m(true);
    m.cal.inner.add(all_day(D0));
    m.urgent_pair();
    m.cal.reads.set(0);
    let o = m.recompute();
    assert_eq!(out(&o), ("read".into(), 0, 0, "closed_day".into()));
    assert!(m.questions().is_empty());
    assert_eq!(m.cal.reads.get(), 1, "the closed test reuses the read");
}

#[test]
fn case_11_without_an_agenda_the_setting_capacity_asks() {
    let m = m(false);
    m.urgent_pair();
    assert_eq!(out(&m.recompute()), ("none".into(), 1, 0, "".into()));
}

#[test]
fn case_12_14_a_calendar_failure_succeeds_and_creates_nothing() {
    for (e, id) in [
        (AgendaError::CredentialsUnavailable, "agenda_credentials"),
        (AgendaError::Unreachable, "agenda_unreachable"),
        (AgendaError::Refused, "agenda_refused"),
    ] {
        let m = m(true);
        m.urgent_pair();
        m.cal.inner.set_failure(Some(e));
        m.cal.reads.set(0);
        let o = m.recompute();
        assert_eq!(out(&o), (id.into(), 0, 0, "".into()), "{id}");
        assert!(m.questions().is_empty(), "{id}");
        assert_eq!(m.cal.reads.get(), 1, "{id}: one read");
    }
}

#[test]
fn case_13_a_calendar_failure_retires_nothing() {
    let m = m(true);
    let u2 = m.urgent_pair();
    m.recompute();
    m.edit(&u2, &[("minutes", n(60))]);
    m.cal
        .inner
        .set_failure(Some(AgendaError::CredentialsUnavailable));
    let o = m.recompute();
    assert_eq!(out(&o), ("agenda_credentials".into(), 0, 0, "".into()));
    assert_eq!(m.open_ids().len(), 1, "the gone question stays open");
}

#[test]
fn case_15_the_calendar_back_creates_the_question() {
    let m = m(true);
    m.urgent_pair();
    m.cal.inner.set_failure(Some(AgendaError::Unreachable));
    m.recompute();
    m.cal.inner.set_failure(None);
    assert_eq!(out(&m.recompute()), ("read".into(), 1, 0, "".into()));
    assert_eq!(m.open_ids().len(), 1);
}

#[test]
fn case_16_after_a_gap_the_fire_computes_that_day_and_retires_the_old() {
    let m = m(false);
    m.clock.set(NOW - 3 * DAY as u64); // Monday 2026-01-12
    m.urgent_pair();
    m.recompute();
    let monday = m.open_ids();
    assert!(monday.iter().next().unwrap().contains("2026-01-12"));
    m.clock.set(NOW); // Thursday: the Mac slept three days
    let o = m.recompute();
    assert_eq!(out(&o), ("none".into(), 1, 1, "".into()));
    assert_eq!(text(&o, "day"), date(0));
    let open = m.open_ids();
    assert_eq!(open.len(), 1);
    assert!(open.iter().next().unwrap().contains(&date(0)));
    let all = m.questions();
    assert!(
        all.iter()
            .all(|q| !q.id.contains("2026-01-13") && !q.id.contains("2026-01-14")),
        "the days in between owed nothing"
    );
}

/// Deterministic pseudo-random numbers.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 = (self.0)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }
}

#[test]
fn case_17_after_any_run_the_open_questions_are_the_derived_ones() {
    for seed in 0..40 {
        let m = m(true);
        let mut rng = Lcg(seed);
        let mut ids = Vec::new();
        for step in 0..12 {
            match rng.next(4) {
                0 => ids.push(m.hot(&format!("t{step}"), 60 + 30 * rng.next(8) as i64)),
                1 if !ids.is_empty() => {
                    let id = &ids[rng.next(ids.len() as u64) as usize];
                    m.edit(id, &[("minutes", n(30 + 30 * rng.next(10) as i64))]);
                }
                2 => m.clock.advance(rng.next(4) * DAY as u64),
                _ => {
                    let down = rng.next(2) == 0;
                    m.cal
                        .inner
                        .set_failure(down.then_some(AgendaError::Unreachable));
                }
            }
            let day = m.call("plan.arbitrate", inp(&[])).unwrap();
            let derived: BTreeSet<String> = list(&day, "questions")
                .iter()
                .filter(|q| text(q, "state") != "closed")
                .map(|q| text(q, "id"))
                .collect();
            let (before, planned) = (m.open_ids(), m.planned());
            let o = m.recompute();
            let kept = text(&o, "skipped") == "closed_day"
                || !matches!(text(&o, "agenda").as_str(), "none" | "read");
            let want = if kept { before } else { derived };
            assert_eq!(m.open_ids(), want, "seed {seed} step {step}: {o:?}");
            assert_eq!(m.planned(), planned, "seed {seed} step {step}: a day moved");
        }
    }
}

#[test]
fn case_18_two_devices_running_the_same_night_end_with_one_question() {
    let (x, y) = (on_device(1, false), on_device(2, false));
    x.urgent_pair();
    x.sync_to(&y);
    assert_eq!(out(&x.recompute()).1, 1);
    assert_eq!(out(&y.recompute()).1, 1, "y has not seen x's question");
    x.sync_to(&y);
    y.sync_to(&x);
    let (qx, qy) = (x.questions(), y.questions());
    assert_eq!((qx.len(), qy.len()), (1, 1));
    assert_eq!(qx[0].id, qy[0].id);
    assert_eq!(out(&x.recompute()).1, 0);
}

#[test]
fn case_19_the_same_items_in_two_orders_give_the_same_question() {
    let titles = |order: [&str; 2]| {
        let m = m(false);
        let ids: Vec<_> = order.iter().map(|t| m.hot(t, 240)).collect();
        for (k, id) in ids.iter().enumerate() {
            let at = if order[k] == "u1" { 1 } else { 2 };
            m.call("plan.move", inp(&[("id", s(id)), ("to", n(at))]))
                .unwrap();
        }
        m.recompute();
        let q = m.questions();
        assert_eq!(q.len(), 1);
        (q[0].title.clone(), q[0].options.clone())
    };
    assert_eq!(titles(["u1", "u2"]), titles(["u2", "u1"]));
}

#[test]
fn any_caller_may_recompute_and_the_output_conforms() {
    let m = m(false);
    let all = Module::<SimStore>::actions(&m.plan);
    let d = all.iter().find(|a| a.name == "plan.recompute").unwrap();
    assert!(d.mutating && !d.pilot_only);
    conforms(&d.input, &inp(&[])).expect("no input");
    m.urgent_pair();
    let o = m
        .call_as(Author::Assistant, "plan.recompute", inp(&[]))
        .unwrap();
    conforms(&d.output, &o).expect("output conforms");
    m.clock.advance(2 * DAY as u64);
    conforms(&d.output, &m.recompute()).expect("closed day conforms");
}
