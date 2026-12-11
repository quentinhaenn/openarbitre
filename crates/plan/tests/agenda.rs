//! ST-09: capacity per day on a simulated calendar (`.ctdd/stories/ST-09/02_specs.md`, cases 1 to 18).

use std::rc::Rc;

use arbitre_core::*;
use arbitre_plan::Plan;
use arbitre_plan::agenda::{Agenda, AgendaError, Block, Event, Patch, Response, SimAgenda};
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
        title: String::new(),
        environment: None,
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
        &Default::default(),
        &UTC,
        "2026-01-15",
        n,
        None,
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
        key: "2026-01-15/aa".into(),
        title: "work".into(),
        start: D0 + 9 * H,
        end: D0 + 11 * H,
        environment: None,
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

const K1: &str = "2026-01-15/aa";

fn block(key: &str, from_h: i64, to_h: i64) -> Block {
    Block {
        key: key.into(),
        title: "work".into(),
        start: D0 + from_h * H,
        end: D0 + to_h * H,
        environment: None,
    }
}

fn own(sim: &SimAgenda) -> Vec<arbitre_plan::agenda::OwnBlock> {
    ready(sim.own_blocks(D0, D0 + 24 * H)).unwrap()
}

#[test]
fn own_blocks_carry_key_title_and_the_written_span() {
    let sim = SimAgenda::default();
    sim.add(ev("meeting", 8, 9));
    let id = ready(sim.create(&block(K1, 10, 12))).unwrap();
    let got = own(&sim);
    assert_eq!(got.len(), 1, "a meeting is not an own block");
    assert_eq!(got[0].id, id);
    assert_eq!(got[0].key, K1);
    assert_eq!(got[0].title, "work");
    assert_eq!((got[0].start, got[0].end), (D0 + 10 * H, D0 + 12 * H));
    assert_eq!(got[0].written, Some((D0 + 10 * H, D0 + 12 * H)));
    assert!(
        ready(sim.own_blocks(D0 + 12 * H, D0 + 13 * H))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn case_20_an_own_event_without_a_well_formed_key_is_not_an_own_block() {
    let sim = SimAgenda::default();
    for (i, key) in ["", "x", "2026-01-15/", "2026-1-15/aa", "2026-01-15-aa"]
        .into_iter()
        .enumerate()
    {
        let mut e = ev(&format!("m{i}"), 9, 10);
        e.own = true;
        sim.add_marked(e, key, "t", None);
    }
    let mut bare = ev("bare", 9, 10);
    bare.own = true;
    sim.add(bare);
    assert!(own(&sim).is_empty());
    for id in ["m0", "m1", "m2", "m3", "m4", "bare"] {
        assert_eq!(ready(sim.delete(id)), Err(AgendaError::Refused), "{id}");
    }
    assert_eq!(ready(sim.events(D0, D0 + 24 * H)).unwrap().len(), 6);
}

#[test]
fn case_32_update_and_delete_refuse_a_foreign_id() {
    let sim = SimAgenda::default();
    sim.add(ev("meeting", 9, 10));
    let patch = Patch {
        title: Some("x".into()),
        span: Some((D0, D0 + H)),
    };
    assert_eq!(
        ready(sim.update("meeting", &patch)),
        Err(AgendaError::Refused)
    );
    assert_eq!(
        ready(sim.update("ghost", &patch)),
        Err(AgendaError::Refused)
    );
    assert_eq!(ready(sim.delete("meeting")), Err(AgendaError::Refused));
    let got = ready(sim.events(D0, D0 + 24 * H)).unwrap();
    assert_eq!(got, [ev("meeting", 9, 10)]);
}

#[test]
fn case_33_create_of_an_existing_key_is_refused() {
    let sim = SimAgenda::default();
    ready(sim.create(&block(K1, 9, 10))).unwrap();
    assert_eq!(
        ready(sim.create(&block(K1, 14, 15))),
        Err(AgendaError::Refused)
    );
    assert_eq!(own(&sim).len(), 1);
    ready(sim.create(&block("2026-01-15/bb", 14, 15))).unwrap();
    assert_eq!(own(&sim).len(), 2);
}

#[test]
fn case_34_create_with_an_empty_span_or_a_malformed_key_is_refused() {
    let sim = SimAgenda::default();
    assert_eq!(
        ready(sim.create(&block(K1, 10, 10))),
        Err(AgendaError::Refused)
    );
    assert_eq!(
        ready(sim.create(&block("daily", 10, 11))),
        Err(AgendaError::Refused)
    );
    assert!(own(&sim).is_empty());
}

/// The calendar crate's table (`eventid::well_formed`): the simulator must agree.
#[test]
fn the_simulator_judges_a_key_like_the_calendar_crate() {
    for ok in ["2026-12-08/daily", "2026-02-28/0a1b2c", "2026-12-08/a/b"] {
        let sim = SimAgenda::default();
        let b = Block {
            key: ok.into(),
            ..block(K1, 10, 11)
        };
        assert!(ready(sim.create(&b)).is_ok(), "{ok}");
    }
    for bad in [
        "",
        "no-slash",
        "2026-13-40/x",
        "2026-02-30/x",
        "2026-12-08/",
        "2026-12-08",
        "2026-1-8/x",
        "2026-12-08x/y",
    ] {
        let sim = SimAgenda::default();
        let b = Block {
            key: bad.into(),
            ..block(K1, 10, 11)
        };
        assert_eq!(ready(sim.create(&b)), Err(AgendaError::Refused), "{bad}");
        let mut e = ev("m", 9, 10);
        e.own = true;
        sim.add_marked(e, bad, "t", None);
        assert!(own(&sim).is_empty(), "{bad}");
    }
}

#[test]
fn update_patches_the_title_alone_or_with_the_span_and_rearms_written() {
    let sim = SimAgenda::default();
    let id = ready(sim.create(&block(K1, 10, 12))).unwrap();
    let moved = (D0 + 14 * H, D0 + 15 * H);
    let patch = Patch {
        title: None,
        span: Some(moved),
    };
    ready(sim.update(&id, &patch)).unwrap();
    let b = own(&sim).remove(0);
    assert_eq!((b.start, b.end, b.written), (moved.0, moved.1, Some(moved)));
    assert_eq!(b.title, "work", "title untouched");
    let patch = Patch {
        title: Some("Focus".into()),
        span: None,
    };
    ready(sim.update(&id, &patch)).unwrap();
    let b = own(&sim).remove(0);
    assert_eq!((b.title.as_str(), b.written), ("Focus", Some(moved)));
    let bad = Patch {
        title: Some("lost".into()),
        span: Some((moved.1, moved.0)),
    };
    assert_eq!(ready(sim.update(&id, &bad)), Err(AgendaError::Refused));
    assert_eq!(
        own(&sim)[0].title,
        "Focus",
        "a refused patch changes nothing"
    );
}

#[test]
fn a_title_patch_leaves_written_of_a_touched_block() {
    let sim = SimAgenda::default();
    let written = Some((D0 + 10 * H, D0 + 11 * H));
    sim.add_marked(ev("b", 15, 16), "2026-01-15/bb", "t", written);
    let patch = Patch {
        title: Some("Focus".into()),
        span: None,
    };
    ready(sim.update("b", &patch)).unwrap();
    let b = own(&sim).remove(0);
    assert_eq!(
        (b.title.as_str(), b.start, b.written),
        ("Focus", D0 + 15 * H, written)
    );
}

#[test]
fn own_blocks_window_excludes_a_block_starting_at_to() {
    let sim = SimAgenda::default();
    ready(sim.create(&block(K1, 10, 12))).unwrap();
    assert!(
        ready(sim.own_blocks(D0 + 8 * H, D0 + 10 * H))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        ready(sim.own_blocks(D0 + 8 * H, D0 + 10 * H + 1))
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn a_marker_without_written_stays_none_and_a_hand_move_leaves_written() {
    let sim = SimAgenda::default();
    let mut e = ev("a", 9, 10);
    e.own = true;
    sim.add_marked(e, K1, "t", None);
    assert_eq!(own(&sim)[0].written, None);
    let mut e = ev("b", 11, 12);
    e.own = true;
    sim.add_marked(e, "2026-01-15/bb", "t", Some((D0 + 10 * H, D0 + 11 * H)));
    let b = own(&sim).remove(1);
    assert_eq!(b.start, D0 + 11 * H);
    assert_eq!(b.written, Some((D0 + 10 * H, D0 + 11 * H)));
}

#[test]
fn new_methods_fail_on_demand() {
    let sim = SimAgenda::default();
    let id = ready(sim.create(&block(K1, 9, 10))).unwrap();
    sim.set_failure(Some(AgendaError::Unreachable));
    let e = AgendaError::Unreachable;
    assert_eq!(ready(sim.own_blocks(0, D0 * 2)), Err(e));
    assert_eq!(ready(sim.update(&id, &Patch::default())), Err(e));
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
            projects: &[],
            author: Author::CliUser,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock),
            ai: None,
            principal: Principal::LocalCli,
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
        key: "2026-01-15/aa".into(),
        title: "work".into(),
        start: D0 + 9 * H,
        end: D0 + 12 * H,
        environment: None,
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
fn rows(v: &Value) -> Vec<(i64, i64, String)> {
    let Value::List(l) = field(v, "events") else {
        panic!("events")
    };
    l.iter()
        .map(|r| {
            let Value::Str(k) = field(r, "kind") else {
                panic!("kind")
            };
            (int(r, "from"), int(r, "to"), k.clone())
        })
        .collect()
}

#[test]
fn the_timeline_lists_meetings_and_blocks_in_local_minutes() {
    let m = m(true);
    m.sim.add(ev("late", 13, 14));
    m.sim.add(ev("early", 9, 10));
    let mut free = ev("free", 11, 12);
    free.free = true;
    m.sim.add(free);
    let mut no = ev("no", 12, 13);
    no.response = Response::Declined;
    m.sim.add(no);
    let mut own = ev("own", 15, 16);
    own.own = true;
    m.sim.add(own);
    let t = m.call("plan.day.timeline", inp(&[])).unwrap();
    assert_eq!(
        rows(&t),
        [
            (540, 600, "meeting".to_string()),
            (780, 840, "meeting".to_string()),
            (900, 960, "block".to_string())
        ]
    );
    assert_eq!((int(&t, "now"), agenda_of(&t)), (845, "read".to_string()));
}

#[test]
fn an_agenda_with_no_account_reads_as_none_until_one_connects() {
    let c = m(true);
    c.sim.set_connected(false);
    let t = c.call("plan.day.timeline", inp(&[])).unwrap();
    assert_eq!(agenda_of(&t), "none");
    let d = c.call("plan.day", inp(&[])).unwrap();
    assert_eq!(agenda_of(&d), "none");
    c.sim.set_connected(true);
    let t = c.call("plan.day.timeline", inp(&[])).unwrap();
    assert_eq!(agenda_of(&t), "read");
}

#[test]
fn the_timeline_without_a_readable_calendar_is_empty_and_says_why() {
    let t = m(false).call("plan.day.timeline", inp(&[])).unwrap();
    assert_eq!((rows(&t).len(), agenda_of(&t)), (0, "none".to_string()));
    let c = m(true);
    c.sim.add(ev("a", 9, 10));
    c.sim.set_failure(Some(AgendaError::Unreachable));
    let t = c.call("plan.day.timeline", inp(&[])).unwrap();
    assert_eq!(
        (rows(&t).len(), agenda_of(&t)),
        (0, "agenda_unreachable".to_string())
    );
}

#[test]
fn the_timeline_uses_wall_clock_minutes_on_a_dst_day_and_clips_at_midnight() {
    // 2026-03-29 in Paris: clocks jump 02:00 -> 03:00 (23-hour day, starts 2026-03-28T23:00Z).
    let paris = jiff::tz::TimeZone::get("Europe/Paris").unwrap();
    let day = day::day_bounds("2026-03-29", &paris).unwrap();
    let m = m(true);
    m.clock.set_timezone(paris);
    m.clock.set(u64::try_from(day.start + 11 * H).unwrap()); // 12:00 local
    let at = |id: &str, a: i64, b: i64| Event {
        start: a,
        end: b,
        ..ev(id, 0, 1)
    };
    m.sim.add(at("nine", day.start + 8 * H, day.start + 9 * H)); // 09:00-10:00 local
    m.sim.add(at("in", day.start - 2 * H, day.start + H)); // from the day before, to 01:00
    m.sim.add(at("out", day.end - H, day.end + 2 * H)); // from 23:00, into the next day
    let t = m.call("plan.day.timeline", inp(&[])).unwrap();
    assert_eq!(
        rows(&t),
        [
            (0, 60, "meeting".to_string()),
            (540, 600, "meeting".to_string()),
            (1380, 1440, "meeting".to_string())
        ]
    );
    assert_eq!(int(&t, "now"), 720);
}
#[test]
fn st84_the_timeline_carries_the_title_and_stores_none() {
    let m = m(true);
    let mut dentist = ev("d", 9, 10);
    dentist.title = "Dentist".into();
    m.sim.add(dentist);
    m.sim.add(ev("x", 13, 14));
    let t = m.call("plan.day.timeline", inp(&[])).unwrap();
    let Value::List(l) = field(&t, "events") else {
        panic!("events")
    };
    let titles: Vec<_> = l
        .iter()
        .map(|r| format!("{:?}", field(r, "title")))
        .collect();
    assert_eq!(titles, [r#"Str("Dentist")"#, r#"Str("")"#]);
}
