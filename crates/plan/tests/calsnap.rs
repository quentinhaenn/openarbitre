//! ST-180: every calendar read of the plan module answers from the stored snapshot and never
//! calls the live agenda (R-SNAP-1; `.ctdd/stories/ST-180/01_story.md`).

use std::rc::Rc;

use arbitre_core::*;
use arbitre_plan::Plan;
use arbitre_plan::agenda::{
    Agenda, AgendaError, Block, Event, OwnBlock, Patch, Response, SimAgenda,
};
use arbitre_plan::calsnap;

/// 2026-01-15 (a Thursday) 00:00 UTC.
const D0: i64 = 1_768_435_200_000;
const H: i64 = 3_600_000;
const DAY: i64 = 24 * H;
/// 2026-01-15 14:05 UTC.
const NOW: u64 = 1_768_485_900_000;

fn ev(id: &str, from_h: i64, to_h: i64) -> Event {
    Event {
        id: id.into(),
        start: D0 + from_h * H,
        end: D0 + to_h * H,
        all_day: false,
        response: Response::Accepted,
        free: false,
        own: false,
        title: format!("title {id}"),
        environment: None,
    }
}

/// A snapshot agenda: any live `events` read is a failure of the test.
struct Snap {
    sim: Rc<SimAgenda>,
    account: &'static str,
}

impl Agenda for Snap {
    fn snapshotted(&self) -> bool {
        true
    }
    fn account(&self) -> String {
        self.account.into()
    }
    fn events(&self, _: i64, _: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        panic!("a read went to the live calendar")
    }
    fn own_blocks(
        &self,
        from: i64,
        to: i64,
    ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>> {
        self.sim.own_blocks(from, to)
    }
    fn create<'a>(&'a self, b: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
        self.sim.create(b)
    }
    fn update<'a>(
        &'a self,
        id: &'a str,
        p: &'a Patch,
    ) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        self.sim.update(id, p)
    }
    fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        self.sim.delete(id)
    }
}

struct M {
    store: SimStore,
    clock: SimClock,
    plan: Plan,
}

fn m(connected: bool) -> M {
    let sim = Rc::new(SimAgenda::default());
    let snap = Snap {
        sim,
        account: "employer:a@x.com",
    };
    M {
        store: SimStore::new(DeviceId::from_u128(1)),
        clock: SimClock::new(NOW),
        plan: if connected {
            Plan::with_agenda(Box::new(snap))
        } else {
            Plan::default()
        },
    }
}

fn inp(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

fn field<'a>(v: &'a Value, k: &str) -> &'a Value {
    match v {
        Value::Object(o) => o.get(k).unwrap_or_else(|| panic!("{k} in {v:?}")),
        _ => panic!("not an object"),
    }
}

fn int(v: &Value, k: &str) -> i64 {
    match field(v, k) {
        Value::Int(n) => *n,
        o => panic!("{k}: {o:?}"),
    }
}

fn agenda_of(v: &Value) -> String {
    match field(v, "agenda") {
        Value::Str(s) => s.clone(),
        o => panic!("{o:?}"),
    }
}

impl M {
    fn call(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let ctx = Context {
            projects: &[],
            author: Author::CliUser,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock),
            ai: None,
            principal: Principal::LocalCli,
        };
        ready(Module::<SimStore>::execute(&self.plan, name, input, &ctx))
    }

    /// Writes the record the refresh writes: `body` of `events`, bound to `account`.
    fn seed(&self, events: &[Event], account: &str) {
        let body = calsnap::encode(events);
        let fields = [
            ("body", body.as_str()),
            ("account", account),
            ("status", "ok"),
            ("version", "1"),
            ("fetched_at", "1"),
        ];
        let changes: Vec<_> = fields
            .iter()
            .map(|(k, v)| {
                let c = Change::field(k, v.as_bytes());
                (calsnap::CATEGORY.to_string(), calsnap::KEY.to_string(), c)
            })
            .collect();
        let view = ModuleStore::new(&self.store, "plan", Author::System, &self.clock);
        ready(view.apply(&changes)).unwrap();
    }

    fn capacity(&self) {
        let kv = [("minutes", Value::Int(450))];
        self.call("plan.capacity.set", inp(&kv)).unwrap();
    }

    fn task(&self, title: &str, minutes: i64) {
        let kv = [
            ("title", Value::Str(title.into())),
            ("minutes", Value::Int(minutes)),
        ];
        self.call("plan.add", inp(&kv)).unwrap();
    }
}

const ACCOUNT: &str = "employer:a@x.com";

#[test]
fn events_encode_to_text_and_back_with_every_field() {
    let mut a = ev("a", 9, 12);
    a.all_day = true;
    a.response = Response::Tentative;
    a.free = true;
    a.own = true;
    a.title = "Q&A \"live\"".into();
    a.environment = Some("employer".into());
    let b = ev("b", 13, 14);
    let text = calsnap::encode(&[a.clone(), b.clone()]);
    assert_eq!(calsnap::decode(&text), Some(vec![a, b]));
    assert_eq!(calsnap::decode(&calsnap::encode(&[])), Some(vec![]));
    assert_eq!(calsnap::decode("not json"), None);
    assert_eq!(calsnap::decode(""), None);
    assert_eq!(calsnap::decode("[1]"), None);
}

#[test]
fn the_window_runs_from_yesterday_to_fourteen_days_after_today() {
    let clock = SimClock::new(NOW);
    assert_eq!(
        calsnap::window(&clock),
        Some((D0 - DAY, D0 + 15 * DAY)),
        "yesterday 00:00 to the end of today + 14"
    );
}

#[test]
fn the_timeline_reads_the_snapshot() {
    let m = m(true);
    m.seed(&[ev("a", 9, 12), ev("far", 0, 1)], ACCOUNT);
    let t = m.call("plan.day.timeline", inp(&[])).unwrap();
    assert_eq!(agenda_of(&t), "read");
    let Value::List(rows) = field(&t, "events") else {
        panic!()
    };
    assert_eq!(rows.len(), 2);
    assert_eq!((int(&rows[1], "from"), int(&rows[1], "to")), (540, 720));
}

#[test]
fn the_day_capacity_reads_the_snapshot() {
    let m = m(true);
    m.capacity();
    m.seed(&[ev("a", 9, 12)], ACCOUNT);
    let d = m.call("plan.day", inp(&[])).unwrap();
    assert_eq!((int(&d, "capacity"), agenda_of(&d).as_str()), (270, "read"));
}

#[test]
fn the_week_reads_the_snapshot() {
    let m = m(true);
    m.capacity();
    m.seed(&[ev("a", 9, 12)], ACCOUNT);
    let w = m
        .call("plan.week", inp(&[("span", Value::Int(7))]))
        .unwrap();
    assert_eq!(agenda_of(&w), "read");
    let Value::List(days) = field(&w, "days") else {
        panic!()
    };
    assert_eq!(int(&days[0], "capacity"), 270);
}

#[test]
fn the_arbitrate_read_reads_the_snapshot() {
    let m = m(true);
    m.capacity();
    m.seed(&[ev("a", 9, 12)], ACCOUNT);
    m.task("one", 300);
    let a = m.call("plan.arbitrate", inp(&[])).unwrap();
    assert_eq!(agenda_of(&a), "read");
}

#[test]
fn the_cockpit_capacity_reads_the_snapshot() {
    let m = m(true);
    m.capacity();
    m.seed(&[ev("a", 9, 12)], ACCOUNT);
    m.task("one", 270);
    m.task("two", 30);
    let o = m.call("plan.overflow", inp(&[])).unwrap();
    assert_eq!((agenda_of(&o), int(&o, "minutes")), ("read".into(), 30));
}

#[test]
fn a_bound_agenda_never_refreshed_reads_empty_and_falls_back_to_the_setting() {
    let m = m(true);
    m.capacity();
    let d = m.call("plan.day", inp(&[])).unwrap();
    assert_eq!(
        (int(&d, "capacity"), agenda_of(&d).as_str()),
        (450, "empty")
    );
    let t = m.call("plan.day.timeline", inp(&[])).unwrap();
    assert_eq!(agenda_of(&t), "empty");
}

#[test]
fn a_snapshot_of_other_accounts_reads_as_never_fetched() {
    let m = m(true);
    m.capacity();
    m.seed(&[ev("a", 9, 12)], "personal:b@y.com");
    let d = m.call("plan.day", inp(&[])).unwrap();
    assert_eq!(
        (int(&d, "capacity"), agenda_of(&d).as_str()),
        (450, "empty")
    );
}

#[test]
fn an_unbound_agenda_still_reads_none() {
    let m = m(false);
    let d = m.call("plan.day", inp(&[])).unwrap();
    assert_eq!(agenda_of(&d), "none");
    let t = m.call("plan.day.timeline", inp(&[])).unwrap();
    assert_eq!(agenda_of(&t), "none");
}

#[test]
fn a_read_keeps_only_the_events_of_its_window() {
    let m = m(true);
    m.capacity();
    let tomorrow = Event {
        start: D0 + DAY + 9 * H,
        end: D0 + DAY + 12 * H,
        ..ev("t", 0, 1)
    };
    m.seed(&[tomorrow], ACCOUNT);
    let d = m.call("plan.day", inp(&[])).unwrap();
    assert_eq!(
        int(&d, "capacity"),
        450,
        "tomorrow's meeting is not today's"
    );
}
