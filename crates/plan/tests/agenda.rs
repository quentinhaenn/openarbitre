//! ST-09: capacity per day on a simulated calendar (`.ctdd/stories/ST-09/02_specs.md`, cases 1 to 18).

use std::rc::Rc;

use arbitre_core::*;
use arbitre_plan::Plan;
use arbitre_plan::agenda::{Agenda, AgendaError, Block, Event, Response, SimAgenda};
use arbitre_plan::day::{self, Interval, calendar_day};

/// 2026-01-15 (a Thursday) 00:00 UTC.
const D0: i64 = 1_768_435_200_000;
const H: i64 = 3_600_000;
const NOW: u64 = 1_768_485_900_000;
const UTC: jiff::tz::TimeZone = jiff::tz::TimeZone::UTC;

fn ev(id: &str, from_h: i64, to_h: i64) -> Event {
    Event {
        id: id.into(),
        start: D0 + from_h * H,
        end: D0 + to_h * H,
        all_day: false,
        response: Response::Accepted,
        free: false,
        own: false,
    }
}

fn cap(base: u32, date: &str, events: &[Event]) -> u32 {
    calendar_day(base, date, &UTC, events).unwrap().capacity
}

fn iv(from_h: i64, to_h: i64) -> Interval {
    Interval {
        start: D0 + from_h * H,
        end: D0 + to_h * H,
    }
}

#[test]
fn capacity_is_the_base_minus_the_meetings() {
    assert_eq!(cap(450, "2026-01-15", &[ev("a", 9, 12)]), 270);
    assert_eq!(cap(450, "2026-01-15", &[ev("a", 0, 8)]), 0, "floor at 0");
    assert_eq!(cap(450, "2026-01-15", &[ev("a", 0, 7)]), 30);
}

#[test]
fn overlaps_count_once_and_touching_events_merge() {
    assert_eq!(
        cap(450, "2026-01-15", &[ev("a", 10, 12), ev("b", 11, 13)]),
        270
    );
    assert_eq!(
        cap(450, "2026-01-15", &[ev("a", 10, 12), ev("b", 10, 12)]),
        330
    );
    assert_eq!(
        cap(450, "2026-01-15", &[ev("a", 10, 14), ev("b", 11, 12)]),
        210,
        "nested"
    );
    let d = calendar_day(450, "2026-01-15", &UTC, &[ev("b", 11, 12), ev("a", 10, 11)]).unwrap();
    assert_eq!(
        d.busy,
        vec![iv(10, 12)],
        "unsorted and touching: one interval"
    );
}

#[test]
fn declined_free_own_and_empty_events_are_not_counted() {
    let mut declined = ev("a", 9, 12);
    declined.response = Response::Declined;
    let mut free = ev("b", 9, 12);
    free.free = true;
    let mut own = ev("c", 9, 12);
    own.own = true;
    let inverted = ev("d", 12, 9);
    let empty = ev("e", 9, 9);
    assert_eq!(
        cap(450, "2026-01-15", &[declined, free, own, inverted, empty]),
        450
    );
}

#[test]
fn tentative_and_unanswered_events_count() {
    let mut a = ev("a", 9, 10);
    a.response = Response::Tentative;
    let mut b = ev("b", 11, 12);
    b.response = Response::NoResponse;
    assert_eq!(cap(450, "2026-01-15", &[a, b]), 330);
}

#[test]
fn an_absence_or_a_weekend_closes_the_day() {
    let mut off = ev("a", 0, 24);
    off.all_day = true;
    let d = calendar_day(450, "2026-01-15", &UTC, &[off.clone()]).unwrap();
    assert_eq!((d.capacity, d.closed, d.free.len()), (0, true, 0));
    off.free = true;
    assert_eq!(
        cap(450, "2026-01-15", &[off.clone()]),
        450,
        "a free all-day event is ignored"
    );
    off.free = false;
    off.response = Response::Declined;
    assert_eq!(cap(450, "2026-01-15", &[off]), 450);
    for date in ["2026-01-17", "2026-01-18"] {
        let d = calendar_day(0, date, &UTC, &[]).unwrap();
        assert_eq!((d.capacity, d.closed, d.free), (0, true, vec![]), "{date}");
    }
    assert_eq!(cap(450, "2026-01-19", &[]), 450, "monday");
    let open = calendar_day(450, "2026-01-17", &UTC, &[]).unwrap();
    assert_eq!(
        (open.capacity, open.closed),
        (450, false),
        "a Saturday with a base is open"
    );
}

#[test]
fn an_absence_ending_at_midnight_leaves_the_next_day_open() {
    let mut off = ev("a", 0, 24);
    off.all_day = true;
    assert_eq!(cap(450, "2026-01-16", &[off]), 450);
}

#[test]
fn an_event_across_midnight_counts_on_each_day() {
    let e = [ev("a", 23, 25)];
    assert_eq!(cap(450, "2026-01-15", &e), 390);
    assert_eq!(cap(450, "2026-01-16", &e), 390);
    let long = [ev("b", -30, 100)];
    assert_eq!(cap(1440, "2026-01-15", &long), 0, "clipped on both sides");
}

#[test]
fn free_intervals_surround_the_events() {
    let d = calendar_day(450, "2026-01-15", &UTC, &[ev("a", 10, 11)]).unwrap();
    assert_eq!(d.busy, vec![iv(10, 11)]);
    assert_eq!(d.free, vec![iv(0, 10), iv(11, 24)]);
    let d = calendar_day(450, "2026-01-15", &UTC, &[ev("a", 0, 24)]).unwrap();
    assert!(d.free.is_empty(), "no empty interval");
    assert_eq!(calendar_day(450, "not a date", &UTC, &[]), None);
}

#[test]
fn partial_minutes_round_up_on_the_total() {
    let mut a = ev("a", 9, 9);
    a.end = a.start + 20_000;
    let mut b = ev("b", 11, 11);
    b.end = b.start + 20_000;
    assert_eq!(
        cap(450, "2026-01-15", &[a, b]),
        449,
        "ceil of the total (40 s) is 1 min: floor gives 0, per interval 2"
    );
}

#[test]
fn a_dst_day_has_its_own_length_and_days_tile() {
    let tz = jiff::tz::TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3").unwrap();
    let hours = |date| {
        let b = day::day_bounds(date, &tz).unwrap();
        (b.end - b.start) / H
    };
    assert_eq!(hours("2026-03-29"), 23);
    assert_eq!(hours("2026-10-25"), 25);
    assert_eq!(hours("2026-03-30"), 24);
    let (a, b) = (
        day::day_bounds("2026-10-25", &tz).unwrap(),
        day::day_bounds("2026-10-26", &tz).unwrap(),
    );
    assert_eq!(a.end, b.start);
    let d = calendar_day(0, "2026-03-29", &tz, &[]).unwrap();
    assert!(d.closed, "a base of 0");
    let d = calendar_day(450, "2026-03-27", &tz, &[]).unwrap();
    assert_eq!(d.free.len(), 1);
}

fn read_days(a: &dyn Agenda, n: u32) -> Result<Vec<day::DayCalendar>, AgendaError> {
    ready(day::read_days(
        a,
        &[450, 450, 450, 450, 450, 0, 0],
        &UTC,
        "2026-01-15",
        n,
    ))
}

#[test]
fn a_week_is_one_read_and_follows_the_simulator() {
    let sim = SimAgenda::default();
    sim.add(ev("a", 9, 12));
    let mut next = ev("b", 24 + 9, 24 + 10);
    next.id = "b".into();
    sim.add(next);
    let week = read_days(&sim, 7).unwrap();
    let caps: Vec<u32> = week.iter().map(|d| d.capacity).collect();
    assert_eq!(caps, [270, 390, 0, 0, 450, 450, 450]);
    assert_eq!(week[0].date, "2026-01-15");
    assert!(sim.remove("a"));
    assert_eq!(read_days(&sim, 1).unwrap()[0].capacity, 450);
    assert!(read_days(&sim, 0).unwrap().is_empty());
}

#[test]
fn the_simulator_writes_own_blocks_and_fails_on_demand() {
    let sim = SimAgenda::default();
    let block = Block {
        title: "work".into(),
        start: D0 + 9 * H,
        end: D0 + 11 * H,
    };
    let id = ready(sim.create(&block)).unwrap();
    let got = ready(sim.events(D0, D0 + 24 * H)).unwrap();
    assert_eq!(got.len(), 1);
    assert!(got[0].own && got[0].id == id);
    assert_eq!(
        read_days(&sim, 1).unwrap()[0].capacity,
        450,
        "own block not counted"
    );
    assert!(
        ready(sim.events(D0 + 11 * H, D0 + 12 * H))
            .unwrap()
            .is_empty(),
        "end excluded"
    );
    let bad = Block {
        end: block.start,
        ..block.clone()
    };
    assert_eq!(ready(sim.create(&bad)), Err(AgendaError::Refused));
    assert_eq!(ready(sim.delete("nope")), Err(AgendaError::Refused));
    assert_eq!(ready(sim.delete(&id)), Ok(()));
    for e in [
        AgendaError::Unreachable,
        AgendaError::CredentialsUnavailable,
        AgendaError::Refused,
    ] {
        sim.set_failure(Some(e));
        assert_eq!(ready(sim.events(0, 1)), Err(e));
        assert_eq!(ready(sim.create(&block)), Err(e));
        assert_eq!(ready(sim.delete(&id)), Err(e));
    }
    sim.set_failure(None);
    assert!(ready(sim.events(0, 1)).is_ok());
}

#[test]
fn error_ids_are_stable() {
    assert_eq!(AgendaError::Unreachable.id(), "agenda_unreachable");
    assert_eq!(
        AgendaError::CredentialsUnavailable.id(),
        "agenda_credentials"
    );
    assert_eq!(AgendaError::Refused.id(), "agenda_refused");
}

// Module level: plan.day, plan.overflow, plan.push on the calendar capacity.

struct M {
    store: SimStore,
    clock: SimClock,
    plan: Plan,
    sim: Rc<SimAgenda>,
}

fn m(connected: bool) -> M {
    let sim = Rc::new(SimAgenda::default());
    M {
        store: SimStore::new(DeviceId::from_u128(1)),
        clock: SimClock::new(NOW),
        plan: if connected {
            Plan::with_agenda(Box::new(sim.clone()))
        } else {
            Plan::default()
        },
        sim,
    }
}

fn inp(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

impl M {
    fn call(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let ctx = Context {
            author: Author::CliUser,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock),
            ai: None,
            caller: None,
        };
        ready(Module::<SimStore>::execute(&self.plan, name, input, &ctx))
    }

    fn task(&self, title: &str, minutes: i64) {
        self.call(
            "plan.add",
            inp(&[
                ("title", Value::Str(title.into())),
                ("minutes", Value::Int(minutes)),
            ]),
        )
        .unwrap();
    }

    fn day(&self) -> Value {
        self.call("plan.day", inp(&[])).unwrap()
    }

    fn set_capacity(&self, minutes: i64) {
        self.call(
            "plan.capacity.set",
            inp(&[("minutes", Value::Int(minutes))]),
        )
        .unwrap();
    }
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

#[test]
fn with_a_calendar_the_day_overflows_by_the_meetings() {
    let m = m(true);
    m.set_capacity(450);
    m.sim.add(ev("a", 9, 12));
    m.task("one", 120);
    m.task("two", 150);
    m.task("three", 30);
    let d = m.day();
    assert_eq!(
        (int(&d, "capacity"), int(&d, "load"), int(&d, "over")),
        (270, 300, 30)
    );
    assert_eq!(field(&d, "overflow"), &Value::Bool(true));
    assert_eq!(agenda_of(&d), "read");
    assert_eq!(int(&d, "fits"), 2);
    let o = m.call("plan.overflow", inp(&[])).unwrap();
    assert_eq!(
        int(&o, "minutes"),
        150,
        "one task goes: the stack puts the short one first"
    );
}

#[test]
fn load_equal_to_capacity_does_not_overflow() {
    let m = m(true);
    m.set_capacity(450);
    m.sim.add(ev("a", 9, 12));
    m.task("one", 270);
    let d = m.day();
    assert_eq!(
        (int(&d, "over"), field(&d, "overflow")),
        (0, &Value::Bool(false))
    );
}

#[test]
fn the_capacity_follows_the_simulator_and_own_blocks_do_not_count() {
    let m = m(true);
    m.set_capacity(450);
    m.sim.add(ev("a", 9, 12));
    assert_eq!(int(&m.day(), "capacity"), 270);
    assert!(m.sim.remove("a"));
    assert_eq!(int(&m.day(), "capacity"), 450);
    let block = Block {
        title: "work".into(),
        start: D0 + 9 * H,
        end: D0 + 12 * H,
    };
    ready(m.sim.create(&block)).unwrap();
    assert_eq!(int(&m.day(), "capacity"), 450);
}

#[test]
fn an_agenda_error_falls_back_to_the_setting_and_names_the_reason() {
    let m = m(true);
    m.set_capacity(450);
    m.sim.add(ev("a", 9, 12));
    for (e, id) in [
        (AgendaError::Unreachable, "agenda_unreachable"),
        (AgendaError::CredentialsUnavailable, "agenda_credentials"),
        (AgendaError::Refused, "agenda_refused"),
    ] {
        m.sim.set_failure(Some(e));
        let d = m.day();
        assert_eq!((int(&d, "capacity"), agenda_of(&d).as_str()), (450, id));
    }
}

#[test]
fn without_a_calendar_it_is_st59() {
    let m = m(false);
    m.sim.add(ev("a", 9, 12));
    m.task("one", 400);
    let d = m.day();
    assert_eq!((int(&d, "capacity"), int(&d, "over")), (360, 40));
    assert_eq!(
        (agenda_of(&d).as_str(), field(&d, "overflow")),
        ("none", &Value::Bool(true))
    );
}

#[test]
fn push_moves_what_the_calendar_capacity_leaves_over() {
    let m = m(true);
    m.set_capacity(450);
    m.sim.add(ev("a", 9, 12));
    m.task("one", 270);
    m.task("two", 30);
    let o = m.call("plan.overflow", inp(&[])).unwrap();
    let Value::List(moves) = field(&o, "moves") else {
        panic!()
    };
    assert_eq!(moves.len(), 1);
    let ids = Value::List(moves.iter().map(|x| field(x, "id").clone()).collect());
    let r = m.call("plan.push", inp(&[("ids", ids)])).unwrap();
    assert_eq!(int(&r, "moved"), 1);
    let d = m.day();
    assert_eq!((int(&d, "load"), int(&d, "over")), (270, 0));
}

#[test]
fn the_day_is_the_clock_zone_day() {
    let m = m(true);
    m.set_capacity(450);
    m.clock
        .set_timezone(jiff::tz::TimeZone::get("Europe/Paris").unwrap());
    // 23:00 UTC is 00:00 the next day in Paris: not today there.
    m.sim.add(ev("a", 23, 24));
    assert_eq!(int(&m.day(), "capacity"), 450);
    // 08:00 UTC is 09:00 in Paris: today.
    m.sim.add(ev("b", 8, 9));
    assert_eq!(int(&m.day(), "capacity"), 390);
}

#[test]
fn an_own_all_day_event_does_not_close_the_day() {
    let mut off = ev("a", 0, 24);
    off.all_day = true;
    off.own = true;
    assert_eq!(cap(450, "2026-01-15", &[off]), 450);
}

#[test]
fn overflow_and_push_name_the_reason_when_the_calendar_fails() {
    let m = m(true);
    m.set_capacity(450);
    m.task("one", 400);
    m.task("two", 100);
    let ok = m.call("plan.overflow", inp(&[])).unwrap();
    assert_eq!(agenda_of(&ok), "read");
    m.sim.set_failure(Some(AgendaError::Unreachable));
    let o = m.call("plan.overflow", inp(&[])).unwrap();
    assert_eq!(agenda_of(&o), "agenda_unreachable");
    let Value::List(moves) = field(&o, "moves") else {
        panic!()
    };
    let ids = Value::List(moves.iter().map(|x| field(x, "id").clone()).collect());
    m.sim.set_failure(Some(AgendaError::CredentialsUnavailable));
    let r = m.call("plan.push", inp(&[("ids", ids)])).unwrap();
    assert_eq!(agenda_of(&r), "agenda_credentials");
    assert_eq!(int(&r, "moved"), 1);
}
