//! ST-12 PR 1a: recurring blocks and the net capacity of the day (`.ctdd/stories/ST-12/02_specs.md`,
//! cases 8, 12, 31 to 36, 42, 46).

use std::rc::Rc;

use arbitre_core::*;
use arbitre_plan::Plan;
use arbitre_plan::agenda::{AgendaError, Event, Response, SimAgenda};

/// 2026-01-15 (a Thursday) 14:05 UTC.
const NOW: u64 = 1_768_485_900_000;
/// 2026-01-15 00:00 UTC.
const D0: i64 = 1_768_435_200_000;
const H: i64 = 3_600_000;
const DAY: u64 = 86_400_000;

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

fn s(x: &str) -> Value {
    Value::Str(x.into())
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

fn text(v: &Value, k: &str) -> String {
    match field(v, k) {
        Value::Str(t) => t.clone(),
        o => panic!("{k}: {o:?}"),
    }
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

    fn set(&self, name: &str, minutes: i64, days: &str) -> Value {
        self.call(
            "plan.block.set",
            inp(&[
                ("name", s(name)),
                ("minutes", Value::Int(minutes)),
                ("days", s(days)),
            ]),
        )
        .unwrap()
    }

    fn blocks(&self) -> Vec<Value> {
        match field(&self.call("plan.block.list", inp(&[])).unwrap(), "blocks") {
            Value::List(l) => l.clone(),
            o => panic!("{o:?}"),
        }
    }

    fn day(&self) -> Value {
        self.call("plan.day", inp(&[])).unwrap()
    }

    fn task(&self, title: &str, minutes: i64) {
        let kv = [("title", s(title)), ("minutes", Value::Int(minutes))];
        self.call("plan.add", inp(&kv)).unwrap();
    }

    fn problems(&self, name: &str) -> Vec<String> {
        let view = ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock);
        let records = [("block".to_string(), name.to_string())];
        ready(Module::<SimStore>::revalidate(&self.plan, &records, &view))
            .unwrap()
            .into_iter()
            .map(|p| p.id)
            .collect()
    }
}

fn refusal(r: Result<Value, ActionError>) -> String {
    r.expect_err("refusal").id().to_string()
}

fn meeting(id: &str, from_h: i64, to_h: i64) -> Event {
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

#[test]
fn a_block_is_stored_as_plan_block_name_and_listed_with_its_days() {
    let m = m(false);
    let out = m.set("lunch", 60, "weekdays");
    assert_eq!(
        (
            text(&out, "name"),
            text(&out, "title"),
            int(&out, "minutes")
        ),
        ("lunch".to_string(), "lunch".to_string(), 60),
        "title defaults to the name"
    );
    assert_eq!(text(&out, "days"), "mon,tue,wed,thu,fri");
    let st = ready(m.store.state(&RecordId {
        module: "plan".into(),
        category: "block".into(),
        id: "lunch".into(),
    }))
    .unwrap()
    .expect("record plan/block/lunch");
    assert_eq!(
        (st.text("title"), st.text("minutes"), st.text("days")),
        (
            Some("lunch".into()),
            Some("60".into()),
            Some("mon,tue,wed,thu,fri".into())
        )
    );
    let list = m.blocks();
    assert_eq!(list.len(), 1);
    assert_eq!(text(&list[0], "days"), "mon,tue,wed,thu,fri");
}

#[test]
fn case_31_setting_a_name_twice_keeps_one_block_with_the_second_values() {
    let m = m(false);
    m.set("lunch", 60, "weekdays");
    m.call(
        "plan.block.set",
        inp(&[
            ("name", s("lunch")),
            ("minutes", Value::Int(45)),
            ("days", s("sat,mon,mon")),
            ("title", s("Lunch break")),
        ]),
    )
    .unwrap();
    m.set("admin", 30, "daily");
    let list = m.blocks();
    let names: Vec<String> = list.iter().map(|b| text(b, "name")).collect();
    assert_eq!(names, ["admin", "lunch"], "sorted by name");
    assert_eq!(
        (
            int(&list[1], "minutes"),
            text(&list[1], "days"),
            text(&list[1], "title")
        ),
        (45, "mon,sat".to_string(), "Lunch break".to_string())
    );
}

#[test]
fn case_32_invalid_declarations_are_refused_and_write_nothing() {
    let m = m(false);
    let long = "a".repeat(33);
    let bad: [(&str, Value, &str); 7] = [
        ("lunch", Value::Int(0), "weekdays"),
        ("lunch", Value::Int(1441), "weekdays"),
        ("lunch", Value::Int(30), "mon,someday"),
        ("lunch", Value::Int(30), ""),
        ("Bad Name", Value::Int(30), "weekdays"),
        ("", Value::Int(30), "weekdays"),
        (long.as_str(), Value::Int(30), "weekdays"),
    ];
    for (name, minutes, days) in bad {
        let r = m.call(
            "plan.block.set",
            inp(&[("name", s(name)), ("minutes", minutes), ("days", s(days))]),
        );
        assert_eq!(refusal(r), "block_invalid", "{name:?} {days:?}");
    }
    let no_minutes = m.call("plan.block.set", inp(&[("name", s("lunch"))]));
    assert_eq!(refusal(no_minutes), "block_invalid");
    let empty_title = m.call(
        "plan.block.set",
        inp(&[
            ("name", s("lunch")),
            ("minutes", Value::Int(30)),
            ("title", s("")),
        ]),
    );
    assert_eq!(refusal(empty_title), "block_invalid");
    assert!(m.blocks().is_empty());
    m.set("edge", 1440, "daily");
    m.set(&"a".repeat(32), 1, "sun");
    let list = m.blocks();
    assert_eq!(list.len(), 2, "boundaries are accepted");
    assert!(
        list.iter()
            .all(|b| matches!(b, Value::Object(o) if !o.contains_key("problem"))),
        "and read back as valid: {list:?}"
    );
}

#[test]
fn cases_33_and_42_remove_deletes_the_block_and_an_unknown_name_is_refused() {
    let m = m(false);
    assert_eq!(
        refusal(m.call("plan.block.remove", inp(&[("name", s("lunch"))]))),
        "block_not_found"
    );
    m.set("lunch", 60, "weekdays");
    m.set("admin", 30, "weekdays");
    let r = m
        .call("plan.block.remove", inp(&[("name", s("lunch"))]))
        .unwrap();
    assert_eq!(text(&r, "name"), "lunch");
    let names: Vec<String> = m.blocks().iter().map(|b| text(b, "name")).collect();
    assert_eq!(names, ["admin"], "read back after remove");
    assert_eq!(int(&m.day(), "blocks"), 30);
    assert_eq!(
        refusal(m.call("plan.block.remove", inp(&[("name", s("lunch"))]))),
        "block_not_found",
        "twice"
    );
    m.set("lunch", 15, "weekdays");
    assert_eq!(m.blocks().len(), 2, "a removed name can be declared again");
    let delete = Module::<SimStore>::actions(&m.plan)
        .into_iter()
        .find(|d| d.name == "plan.block.remove")
        .unwrap();
    assert_eq!(delete.logged_as, LoggedAs::Delete);
}

#[test]
fn any_caller_may_declare_and_remove_a_block() {
    let m = m(false);
    let set = inp(&[("name", s("deep")), ("minutes", Value::Int(120))]);
    m.call_as(Author::Assistant, "plan.block.set", set).unwrap();
    assert_eq!(int(&m.day(), "blocks"), 120);
    m.call_as(
        Author::Assistant,
        "plan.block.remove",
        inp(&[("name", s("deep"))]),
    )
    .unwrap();
    assert!(m.blocks().is_empty());
}

#[test]
fn case_34_a_stored_block_that_does_not_decode_takes_no_capacity() {
    let m = m(false);
    m.set("good", 30, "weekdays");
    let view = ModuleStore::new(&m.store, "plan", Author::CliUser, &m.clock);
    let write = |f: &str, v: &str| {
        (
            "block".to_string(),
            "bad".to_string(),
            Change::field(f, v.as_bytes()),
        )
    };
    ready(view.apply(&[
        write("title", "t"),
        write("minutes", "0"),
        write("days", "daily"),
    ]))
    .unwrap();
    let list = m.blocks();
    assert_eq!(list.len(), 2);
    assert_eq!(text(&list[0], "name"), "bad");
    assert_eq!(text(&list[0], "problem"), "minutes: 0");
    assert!(matches!(&list[0], Value::Object(o) if !o.contains_key("minutes")));
    assert_eq!(text(&list[1], "name"), "good");
    assert_eq!(int(&m.day(), "blocks"), 30, "only the good one counts");
    assert_eq!(m.problems("bad"), ["bad_block"]);
    assert!(m.problems("good").is_empty());
    m.set("bad", 10, "daily");
    assert!(
        m.problems("bad").is_empty(),
        "repaired by a new declaration"
    );
    ready(view.apply(&[write("days", "someday")])).unwrap();
    assert_eq!(m.problems("bad"), ["bad_block"], "days is checked too");
    m.call("plan.block.remove", inp(&[("name", s("bad"))]))
        .unwrap();
    assert!(
        m.problems("bad").is_empty(),
        "a removed block is not reported"
    );
}

#[test]
fn case_35_the_day_is_net_of_the_blocks_that_apply_today() {
    let m = m(false);
    m.set("lunch", 30, "weekdays");
    m.set("sync", 15, "thu");
    m.set("weekend-run", 60, "sat,sun");
    m.set("monday-only", 200, "mon");
    let d = m.day();
    assert_eq!(
        (int(&d, "blocks"), int(&d, "capacity")),
        (45, 315),
        "Thursday: lunch and sync"
    );
    m.task("a", 300);
    m.task("b", 30);
    let d = m.day();
    assert_eq!((int(&d, "load"), int(&d, "over")), (330, 15));
    let o = m.call("plan.overflow", inp(&[])).unwrap();
    assert_eq!(int(&o, "minutes"), 30, "overflow is computed on 315");
    let Value::List(moves) = field(&o, "moves") else {
        panic!()
    };
    let ids = Value::List(moves.iter().map(|x| field(x, "id").clone()).collect());
    m.call("plan.push", inp(&[("ids", ids)])).unwrap();
    let d = m.day();
    assert_eq!((int(&d, "load"), int(&d, "over")), (300, 0));
    let shown = m.call("plan.capacity.show", inp(&[])).unwrap();
    assert_eq!(int(&shown, "minutes"), 360, "the setting is not net");
}

#[test]
fn case_36_without_a_block_the_day_is_st09_plus_a_zero() {
    let m = m(false);
    let d = m.day();
    assert_eq!(
        (int(&d, "capacity"), int(&d, "blocks"), text(&d, "agenda")),
        (360, 0, "none".to_string())
    );
}

#[test]
fn case_11_blocks_never_take_more_than_the_calendar_leaves() {
    let m = m(false);
    m.set("a", 250, "daily");
    m.set("b", 150, "daily");
    let d = m.day();
    assert_eq!((int(&d, "blocks"), int(&d, "capacity")), (360, 0));
    m.set("b", 110, "daily");
    let d = m.day();
    assert_eq!(
        (int(&d, "blocks"), int(&d, "capacity")),
        (360, 0),
        "250 + 110 = 360 exactly"
    );
    m.set("b", 109, "daily");
    assert_eq!(
        (int(&m.day(), "blocks"), int(&m.day(), "capacity")),
        (359, 1)
    );
}

#[test]
fn cases_8_and_12_the_calendar_comes_first_then_the_blocks() {
    let m = m(true);
    m.set("lunch", 30, "weekdays");
    m.sim.add(meeting("a", 9, 12));
    let d = m.day();
    assert_eq!(
        (int(&d, "capacity"), int(&d, "blocks"), text(&d, "agenda")),
        (150, 30, "read".to_string()),
        "360 - 3 h meetings - 30"
    );
    for (e, id) in [
        (AgendaError::Unreachable, "agenda_unreachable"),
        (AgendaError::CredentialsUnavailable, "agenda_credentials"),
        (AgendaError::Refused, "agenda_refused"),
    ] {
        m.sim.set_failure(Some(e));
        let d = m.day();
        assert_eq!(
            (int(&d, "capacity"), int(&d, "blocks"), text(&d, "agenda")),
            (330, 30, id.to_string()),
            "setting less blocks when the calendar fails"
        );
    }
}

#[test]
fn case_46_a_saturday_is_closed_with_or_without_a_calendar_and_blocks_take_nothing() {
    for connected in [false, true] {
        let m = m(connected);
        m.clock.set(NOW + 2 * DAY);
        m.set("run", 60, "sat");
        let d = m.day();
        assert_eq!(text(&d, "date"), "2026-01-17");
        assert_eq!(
            (int(&d, "capacity"), int(&d, "blocks")),
            (0, 0),
            "connected {connected}"
        );
        if connected {
            for (e, id) in [
                (AgendaError::Unreachable, "agenda_unreachable"),
                (AgendaError::CredentialsUnavailable, "agenda_credentials"),
                (AgendaError::Refused, "agenda_refused"),
            ] {
                m.sim.set_failure(Some(e));
                let d = m.day();
                assert_eq!(
                    (int(&d, "capacity"), int(&d, "blocks"), text(&d, "agenda")),
                    (0, 0, id.to_string())
                );
            }
        }
    }
    let m = m(false);
    m.clock.set(NOW + 3 * DAY);
    assert_eq!(int(&m.day(), "capacity"), 0, "Sunday");
    m.clock.set(NOW + 4 * DAY);
    assert_eq!(int(&m.day(), "capacity"), 360, "Monday");
}

#[test]
fn case_10_a_block_on_other_days_leaves_today_alone() {
    let m = m(false);
    m.set("run", 60, "sat");
    let d = m.day();
    assert_eq!((int(&d, "blocks"), int(&d, "capacity")), (0, 360));
}

// ST-75: capacity per weekday, Saturday and Sunday closed by default.

fn show(m: &M) -> Value {
    m.call("plan.capacity.show", inp(&[])).unwrap()
}

fn set_cap(m: &M, weekday: &str, minutes: i64) -> Result<Value, ActionError> {
    m.call(
        "plan.capacity.set",
        inp(&[("weekday", s(weekday)), ("minutes", Value::Int(minutes))]),
    )
}

#[test]
fn st75_by_default_monday_to_friday_hold_the_default_and_the_weekend_is_0() {
    let shown = show(&m(false));
    let days: Vec<i64> = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
        .iter()
        .map(|w| int(&shown, w))
        .collect();
    assert_eq!(days, [360, 360, 360, 360, 360, 0, 0]);
    assert_eq!(int(&shown, "minutes"), 360);
}

#[test]
fn st75_a_saturday_set_by_hand_is_open_with_or_without_a_calendar() {
    for connected in [false, true] {
        let m = m(connected);
        set_cap(&m, "sat", 120).unwrap();
        m.set("run", 60, "sat");
        m.clock.set(NOW + 2 * DAY);
        let d = m.day();
        assert_eq!(text(&d, "date"), "2026-01-17");
        assert_eq!(
            (int(&d, "capacity"), int(&d, "blocks")),
            (60, 60),
            "connected {connected}: 120 less the 60 min block"
        );
        m.clock.set(NOW + 3 * DAY);
        assert_eq!(int(&m.day(), "capacity"), 0, "Sunday stays closed");
    }
}

#[test]
fn st75_a_weekday_at_0_is_closed_like_a_weekend() {
    let m = m(false);
    set_cap(&m, "thu", 0).unwrap();
    assert_eq!(int(&show(&m), "thu"), 0);
    assert_eq!(int(&m.day(), "capacity"), 0, "2026-01-15 is a Thursday");
    let w = m
        .call("plan.week", inp(&[("from", s("2026-01-15"))]))
        .unwrap();
    let Value::List(days) = field(&w, "days") else {
        panic!()
    };
    let closed: Vec<bool> = days
        .iter()
        .map(|d| matches!(field(d, "closed"), Value::Bool(true)))
        .collect();
    assert_eq!(
        closed,
        [true, false, true, true],
        "Thu (set), Fri, Sat, Sun"
    );
}

#[test]
fn st75_the_default_changes_the_unset_weekdays_only() {
    let m = m(false);
    set_cap(&m, "mon", 100).unwrap();
    m.call("plan.capacity.set", inp(&[("minutes", Value::Int(200))]))
        .unwrap();
    let shown = show(&m);
    let days: Vec<i64> = ["mon", "tue", "fri", "sat", "sun"]
        .iter()
        .map(|w| int(&shown, w))
        .collect();
    assert_eq!(days, [100, 200, 200, 0, 0]);
    assert_eq!(int(&shown, "minutes"), 200);
}

#[test]
fn st75_an_invalid_weekday_capacity_is_refused_and_changes_nothing() {
    let m = m(false);
    set_cap(&m, "tue", 90).unwrap();
    for (weekday, minutes) in [("tue", 1441), ("tue", -1), ("funday", 60), ("", 60)] {
        let r = set_cap(&m, weekday, minutes);
        assert_eq!(refusal(r), "capacity_out_of_range", "{weekday} {minutes}");
    }
    let r = m.call("plan.capacity.set", inp(&[("minutes", Value::Int(0))]));
    assert_eq!(
        refusal(r),
        "capacity_out_of_range",
        "the default is 1 to 1440"
    );
    let shown = show(&m);
    assert_eq!((int(&shown, "tue"), int(&shown, "wed")), (90, 360));
    set_cap(&m, "tue", 1440).unwrap();
    assert_eq!(int(&show(&m), "tue"), 1440);
}
fn set_env(m: &M, env: &str, kv: &[(&str, Value)]) -> Result<Value, ActionError> {
    let mut all = vec![("environment", s(env))];
    all.extend(kv.iter().map(|(k, v)| (*k, v.clone())));
    m.call("plan.capacity.set", inp(&all))
}

fn show_env(m: &M, env: &str) -> Value {
    m.call("plan.capacity.show", inp(&[("environment", s(env))]))
        .unwrap()
}

#[test]
fn st84_personal_is_its_own_record_and_leaves_employer_alone() {
    let m = m(false);
    set_env(&m, "personal", &[("minutes", Value::Int(240))]).unwrap();
    assert_eq!(int(&show_env(&m, "personal"), "minutes"), 240);
    assert_eq!(int(&show(&m), "minutes"), 360, "employer keeps its default");
    set_env(
        &m,
        "personal",
        &[("weekday", s("tue")), ("minutes", Value::Int(30))],
    )
    .unwrap();
    let (e, p) = (show_env(&m, "employer"), show_env(&m, "personal"));
    assert_eq!(
        (int(&e, "tue"), int(&p, "tue"), int(&p, "wed")),
        (360, 30, 240)
    );
}

#[test]
fn st84_the_day_capacity_is_the_sum_of_the_environments() {
    let m = m(false);
    let day = |m: &M| int(&m.call("plan.day", inp(&[])).unwrap(), "capacity");
    assert_eq!(day(&m), 360, "personal never set: today's value");
    m.call("plan.capacity.set", inp(&[("minutes", Value::Int(480))]))
        .unwrap();
    set_env(&m, "personal", &[("minutes", Value::Int(240))]).unwrap();
    assert_eq!(day(&m), 720);
}

#[test]
fn st84_an_unknown_environment_is_refused() {
    let m = m(false);
    let r = m.call("plan.capacity.show", inp(&[("environment", s("other"))]));
    assert_eq!(refusal(r), "environment_invalid");
    let r = set_env(&m, "other", &[("minutes", Value::Int(60))]);
    assert_eq!(refusal(r), "environment_invalid");
    let r = set_env(&m, "personal", &[("minutes", Value::Int(1441))]);
    assert_eq!(refusal(r), "capacity_out_of_range");
}

#[test]
fn st84_personal_can_go_back_to_zero_employer_cannot() {
    let m = m(false);
    set_env(&m, "personal", &[("minutes", Value::Int(120))]).unwrap();
    set_env(&m, "personal", &[("minutes", Value::Int(0))]).unwrap();
    let p = show_env(&m, "personal");
    assert_eq!((int(&p, "minutes"), int(&p, "mon")), (0, 0));
    let r = set_env(&m, "employer", &[("minutes", Value::Int(0))]);
    assert_eq!(refusal(r), "capacity_out_of_range");
}

// ST-95: `plan.day` reads one environment's capacity when asked.
#[test]
fn st95_the_day_gauge_reads_the_asked_environment() {
    let m = m(false);
    m.call("plan.capacity.set", inp(&[("minutes", Value::Int(480))]))
        .unwrap();
    set_env(&m, "personal", &[("minutes", Value::Int(240))]).unwrap();
    let cap = |env: Option<&str>| {
        let i: Vec<_> = env.map(|e| ("environment", s(e))).into_iter().collect();
        int(&m.call("plan.day", inp(&i)).unwrap(), "capacity")
    };
    assert_eq!(cap(None), 720);
    assert_eq!(cap(Some("personal")), 240);
    assert_eq!(cap(Some("employer")), 480);
    let e = m.call("plan.day", inp(&[("environment", s("other"))]));
    assert_eq!(e.unwrap_err().id(), "environment_invalid");
}

// ST-147 RG-147-1, RG-147-2: an event takes time from its own environment's day, or from both
// when it has none; the summed day takes it once.
fn meeting_in(id: &str, from_h: i64, to_h: i64, env: Option<&str>) -> Event {
    Event {
        environment: env.map(String::from),
        ..meeting(id, from_h, to_h)
    }
}

/// `plan.day` of one environment.
fn day_in(m: &M, env: &str) -> Value {
    m.call("plan.day", inp(&[("environment", s(env))])).unwrap()
}

/// Capacity of employer (default 360) and personal (set to 120) today.
fn caps(m: &M) -> (i64, i64) {
    (
        int(&day_in(m, "employer"), "capacity"),
        int(&day_in(m, "personal"), "capacity"),
    )
}

#[test]
fn employer_meeting_does_not_reduce_personal() {
    let m = m(true);
    set_env(&m, "personal", &[("minutes", Value::Int(120))]).unwrap();
    m.sim.add(meeting_in("a", 14, 15, Some("employer")));
    assert_eq!(caps(&m), (300, 120));
}

#[test]
fn unbound_event_reduces_both() {
    let m = m(true);
    set_env(&m, "personal", &[("minutes", Value::Int(120))]).unwrap();
    m.sim.add(meeting_in("a", 14, 15, None));
    assert_eq!(caps(&m), (300, 60));
}

#[test]
fn none_env_subtracts_all() {
    let m = m(true);
    set_env(&m, "personal", &[("minutes", Value::Int(120))]).unwrap();
    m.sim.add(meeting_in("a", 14, 15, Some("personal")));
    assert_eq!(int(&m.day(), "capacity"), 420, "360 + 120 - 60, once");
    assert_eq!(caps(&m), (360, 60));
}

// ST-147 RG-147-5, pilot decision 5: a block belongs to one environment, absent reads employer.
fn legacy_block(m: &M) {
    let view = ModuleStore::new(&m.store, "plan", Author::CliUser, &m.clock);
    let write = |f: &str, v: &str| {
        (
            "block".to_string(),
            "old".to_string(),
            Change::field(f, v.as_bytes()),
        )
    };
    ready(view.apply(&[
        write("title", "old"),
        write("minutes", "60"),
        write("days", "weekdays"),
    ]))
    .unwrap();
}

#[test]
fn block_without_environment_reads_employer() {
    let m = m(false);
    set_env(&m, "personal", &[("minutes", Value::Int(120))]).unwrap();
    legacy_block(&m);
    assert_eq!(text(&m.blocks()[0], "environment"), "employer");
    let (e, p) = (day_in(&m, "employer"), day_in(&m, "personal"));
    assert_eq!((int(&e, "blocks"), int(&e, "capacity")), (60, 300));
    assert_eq!((int(&p, "blocks"), int(&p, "capacity")), (0, 120));
}

#[test]
fn block_set_with_personal_is_listed_personal() {
    let m = m(false);
    set_env(&m, "personal", &[("minutes", Value::Int(120))]).unwrap();
    let kv = [
        ("name", s("run")),
        ("minutes", Value::Int(45)),
        ("environment", s("personal")),
    ];
    let out = m.call("plan.block.set", inp(&kv)).unwrap();
    assert_eq!(text(&out, "environment"), "personal");
    assert_eq!(text(&m.blocks()[0], "environment"), "personal");
    let st = ready(m.store.state(&RecordId {
        module: "plan".into(),
        category: "block".into(),
        id: "run".into(),
    }))
    .unwrap()
    .expect("record");
    assert_eq!(st.text("environment"), Some("personal".into()));
    let (e, p) = (day_in(&m, "employer"), day_in(&m, "personal"));
    assert_eq!((int(&e, "blocks"), int(&e, "capacity")), (0, 360));
    assert_eq!((int(&p, "blocks"), int(&p, "capacity")), (45, 75));
    let bad = [
        ("name", s("x")),
        ("minutes", Value::Int(5)),
        ("environment", s("other")),
    ];
    assert_eq!(
        refusal(m.call("plan.block.set", inp(&bad))),
        "environment_invalid"
    );
    assert_eq!(m.blocks().len(), 1, "the refusal wrote nothing");
}

#[test]
fn lunch_is_deducted_once() {
    let m = m(false);
    set_env(&m, "personal", &[("minutes", Value::Int(120))]).unwrap();
    let kv = [
        ("name", s("lunch")),
        ("minutes", Value::Int(60)),
        ("environment", s("employer")),
    ];
    m.call("plan.block.set", inp(&kv)).unwrap();
    assert_eq!(caps(&m), (300, 120));
    let all = m.day();
    assert_eq!((int(&all, "blocks"), int(&all, "capacity")), (60, 420));
}

#[test]
fn a_block_with_an_unknown_environment_is_a_bad_block() {
    let m = m(false);
    let view = ModuleStore::new(&m.store, "plan", Author::CliUser, &m.clock);
    let write = |f: &str, v: &str| {
        (
            "block".to_string(),
            "odd".to_string(),
            Change::field(f, v.as_bytes()),
        )
    };
    ready(view.apply(&[
        write("title", "odd"),
        write("minutes", "30"),
        write("days", "daily"),
        write("environment", "other"),
    ]))
    .unwrap();
    assert_eq!(m.problems("odd"), ["bad_block"]);
}
