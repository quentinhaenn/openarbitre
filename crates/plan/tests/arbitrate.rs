//! ST-13 PR 1: the day's proposal, `plan.arbitrate` and `plan.arbitrate.apply`
//! (`.ctdd/stories/ST-13/02_specs.md`, cases 3, 8, 10, 15, 26 to 33, 35, 37, 38 and the properties of T-3).

use std::collections::BTreeMap;
use std::rc::Rc;

use arbitre_core::*;
use arbitre_plan::Plan;
use arbitre_plan::agenda::{AgendaError, Event, Response, SimAgenda};

/// 2026-01-15 (a Thursday) 14:05 UTC.
const NOW: u64 = 1_768_485_900_000;
/// 2026-01-15 00:00 UTC.
const D0: i64 = 1_768_435_200_000;
const H: i64 = 3_600_000;
const DAY: i64 = 86_400_000;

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

fn n(x: i64) -> Value {
    Value::Int(x)
}

fn field<'a>(v: &'a Value, k: &str) -> &'a Value {
    match v {
        Value::Object(o) => o.get(k).unwrap_or_else(|| panic!("{k} in {v:?}")),
        _ => panic!("not an object"),
    }
}

fn has(v: &Value, k: &str) -> bool {
    matches!(v, Value::Object(o) if o.contains_key(k))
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

fn texts(v: &Value, k: &str) -> Vec<String> {
    list(v, k)
        .iter()
        .map(|x| match x {
            Value::Str(t) => t.clone(),
            o => panic!("{o:?}"),
        })
        .collect()
}

fn refusal(r: Result<Value, ActionError>) -> String {
    r.expect_err("refusal").id().to_string()
}

fn raw(h: &M, id: &str, field: &str, raw: &str) {
    let view = ModuleStore::new(&h.store, "plan", Author::CliUser, &h.clock);
    let change = Change::field(field, raw.as_bytes());
    ready(view.apply(&[("item".into(), id.into(), change)])).unwrap();
}

impl M {
    fn call_as(&self, author: Author, name: &str, input: Value) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let ctx = Context {
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "plan", author, &self.clock),
            ai: None,
            caller: None,
        };
        ready(Module::<SimStore>::execute(&self.plan, name, input, &ctx))
    }

    fn call(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        self.call_as(Author::CliUser, name, input)
    }

    fn block(&self, name: &str, minutes: i64, days: &str) {
        let kv = [
            ("name", s(name)),
            ("minutes", n(minutes)),
            ("days", s(days)),
        ];
        self.call("plan.block.set", inp(&kv)).unwrap();
    }

    fn task_with(&self, title: &str, minutes: i64, extra: &[(&str, Value)]) -> String {
        let mut kv = vec![("title", s(title)), ("minutes", n(minutes))];
        kv.extend(extra.iter().cloned());
        text(&self.call("plan.add", inp(&kv)).unwrap(), "id")
    }

    fn task(&self, title: &str, minutes: i64) -> String {
        self.task_with(title, minutes, &[])
    }

    fn hot(&self, title: &str, minutes: i64) -> String {
        self.task_with(title, minutes, &[("urgent", s("yes"))])
    }

    fn edit(&self, id: &str, kv: &[(&str, Value)]) {
        let mut all = vec![("id", s(id))];
        all.extend(kv.iter().cloned());
        self.call("plan.edit", inp(&all)).unwrap();
    }

    fn day(&self) -> Value {
        self.call("plan.arbitrate", inp(&[])).unwrap()
    }

    fn apply(&self, kv: &[(&str, Value)]) -> Result<Value, ActionError> {
        self.call("plan.arbitrate.apply", inp(kv))
    }

    /// Title to planned day (`not planned`), from `plan.list`.
    fn planned(&self) -> BTreeMap<String, String> {
        let l = self.call("plan.list", inp(&[])).unwrap();
        list(&l, "items")
            .iter()
            .map(|i| (text(i, "title"), text(i, "planned")))
            .collect()
    }

    /// An item of module `agents` addressed to the pilot: no extension record, no rank.
    fn agents_item(&self, title: &str) -> String {
        self.clock.advance(1);
        let op = ItemOp::Create {
            id: None,
            kind: ItemType::Gesture,
            title: title.into(),
            recipient: Recipient::Pilot,
            origin_object: None,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: vec![],
        };
        let v = ModuleStore::new(&self.store, "agents", Author::Assistant, &self.clock);
        let w = ready(v.apply_items(&[], &[op])).expect("create");
        w.iter()
            .find(|w| w.record.module == "arbitre" && w.record.category == "item")
            .expect("item write")
            .record
            .id
            .clone()
    }

    fn plan_records(&self) -> usize {
        let view = ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock);
        ready(view.records("item")).unwrap().len()
    }
}

/// Day `k` after Thursday 2026-01-15 as a date.
fn date(k: i64) -> String {
    let d = jiff::civil::date(2026, 1, 15) + jiff::Span::new().days(k);
    d.to_string()
}

fn event(id: &str, start: i64, end: i64) -> Event {
    Event {
        id: id.into(),
        start,
        end,
        all_day: false,
        response: Response::Accepted,
        free: false,
        own: false,
    }
}

/// `(title, why)` of the `stay` lines.
fn stay(d: &Value) -> Vec<(String, String)> {
    list(d, "stay")
        .iter()
        .map(|x| (text(x, "title"), text(x, "why")))
        .collect()
}

/// `(title, to)` of the `moves` lines.
fn moves(d: &Value) -> Vec<(String, String)> {
    list(d, "moves")
        .iter()
        .map(|x| (text(x, "title"), text(x, "to")))
        .collect()
}

#[test]
fn the_day_shows_its_capacity_load_and_changes() {
    let m = m(false);
    m.block("lunch", 30, "weekdays");
    for t in ["a", "b", "c"] {
        m.task(t, 150);
    }
    let d = m.day();
    assert_eq!(text(&d, "date"), date(0));
    assert_eq!(text(&d, "agenda"), "none");
    assert_eq!((int(&d, "capacity"), int(&d, "blocks")), (330, 30));
    assert_eq!(
        (
            int(field(&d, "before"), "load"),
            int(field(&d, "before"), "over")
        ),
        (450, 120)
    );
    assert_eq!(
        (
            int(field(&d, "after"), "load"),
            int(field(&d, "after"), "over")
        ),
        (300, 0)
    );
    assert_eq!(int(&d, "free"), 30);
    assert_eq!(
        stay(&d),
        [("a".into(), "new".into()), ("b".into(), "new".into())]
    );
    assert_eq!(moves(&d), [("c".into(), date(1))]);
    assert_eq!(list(&d, "changes").len(), 3, "a and b today, c Friday");
    assert!(list(&d, "retire").is_empty() && list(&d, "questions").is_empty());
}

#[test]
fn case_26_apply_writes_the_days_then_a_second_proposal_is_empty() {
    let m = m(false);
    for t in ["a", "b", "c"] {
        m.task(t, 200);
    }
    let d = m.day();
    assert_eq!(
        texts(&d, "changes")
            .iter()
            .map(|c| c.split_once('@').unwrap().1)
            .collect::<Vec<_>>(),
        [date(0), date(1), date(4)],
        "Friday holds one more, the weekend is closed"
    );
    let out = m.apply(&[]).unwrap();
    assert_eq!(
        (
            int(&out, "planned"),
            int(&out, "asked"),
            int(&out, "retired")
        ),
        (3, 0, 0)
    );
    let p = m.planned();
    assert_eq!((&p["a"], &p["b"], &p["c"]), (&date(0), &date(1), &date(4)));
    let again = m.day();
    assert!(list(&again, "changes").is_empty() && list(&again, "moves").is_empty());
    assert_eq!(stay(&again), [("a".into(), "planned".into())]);
    assert_eq!(int(&m.apply(&[]).unwrap(), "planned"), 0);
}

#[test]
fn case_27_a_subset_of_the_changes_writes_only_those() {
    let m = m(false);
    for t in ["a", "b", "c"] {
        m.task(t, 200);
    }
    let shown = texts(&m.day(), "changes");
    let out = m.apply(&[("changes", s(&shown[1]))]).unwrap();
    assert_eq!(int(&out, "planned"), 1);
    let p = m.planned();
    assert_eq!(
        (&p["a"], &p["b"], &p["c"]),
        (
            &"not planned".to_string(),
            &date(1),
            &"not planned".to_string()
        )
    );
}

#[test]
fn case_28_a_change_that_is_not_proposed_refuses_and_writes_nothing() {
    let m = m(false);
    let a = m.task("a", 100);
    let b = m.task("b", 100);
    let shown = texts(&m.day(), "changes");
    for bad in [
        format!("{a}@{}", date(1)),
        format!("{b}@{},nobody@{}", date(0), date(0)),
        "x".to_string(),
    ] {
        let given = format!("{},{bad}", shown[0]);
        assert_eq!(
            refusal(m.apply(&[("changes", s(&given))])),
            "proposal_changed"
        );
    }
    assert!(m.planned().values().all(|d| d == "not planned"));
    m.edit(&b, &[("planned", s(&date(3)))]);
    let given = shown.join(",");
    assert_eq!(
        refusal(m.apply(&[("changes", s(&given))])),
        "proposal_changed"
    );
    assert_eq!(
        m.planned()["a"],
        "not planned",
        "the moved item left the proposal"
    );
    for not_text in [n(1), Value::List(vec![s(&shown[0])])] {
        assert_eq!(
            refusal(m.apply(&[("changes", not_text)])),
            "proposal_changed"
        );
    }
}

#[test]
fn case_29_changes_are_a_set_whatever_the_order_spaces_or_repeats() {
    let m = m(false);
    m.task("a", 300);
    m.task("b", 300);
    let mut shown = texts(&m.day(), "changes");
    shown.reverse();
    let given = format!(" {} ,{},{} ,", shown[0], shown[1], shown[0]);
    assert_eq!(
        int(&m.apply(&[("changes", s(&given))]).unwrap(), "planned"),
        2
    );
}

#[test]
fn case_30_no_changes_given_is_all_and_an_empty_text_is_none() {
    let m = m(false);
    m.task("a", 100);
    assert_eq!(int(&m.apply(&[("changes", s(""))]).unwrap(), "planned"), 0);
    assert_eq!(m.planned()["a"], "not planned");
    assert_eq!(int(&m.apply(&[]).unwrap(), "planned"), 1);
    assert_eq!(m.planned()["a"], date(0));
}

#[test]
fn case_32_a_failing_agenda_falls_back_to_the_setting_and_says_why() {
    for (e, id) in [
        (AgendaError::Unreachable, "agenda_unreachable"),
        (AgendaError::CredentialsUnavailable, "agenda_credentials"),
        (AgendaError::Refused, "agenda_refused"),
    ] {
        let m = m(true);
        m.sim.add(event("meet", D0 + 9 * H, D0 + 12 * H));
        m.sim.set_failure(Some(e));
        m.call("plan.capacity.set", inp(&[("minutes", n(200))]))
            .unwrap();
        let d = m.day();
        assert_eq!((text(&d, "agenda"), int(&d, "capacity")), (id.into(), 200));
    }
    assert_eq!(text(&m(false).day(), "agenda"), "none");
}

#[test]
fn case_33_meetings_lower_the_capacity_and_push_more() {
    let m = m(true);
    m.sim.add(event("meet", D0 + 9 * H, D0 + 12 * H));
    m.task("a", 100);
    m.task("b", 100);
    let d = m.day();
    assert_eq!(
        (text(&d, "agenda"), int(&d, "capacity")),
        ("read".into(), 180)
    );
    assert_eq!(stay(&d), [("a".into(), "new".into())]);
    assert_eq!(moves(&d), [("b".into(), date(1))]);
}

#[test]
fn case_35_a_recurring_block_takes_its_minutes_from_today() {
    let m = m(false);
    m.block("lunch", 30, "thu");
    m.block("monday-only", 200, "mon");
    let d = m.day();
    assert_eq!((int(&d, "capacity"), int(&d, "blocks")), (330, 30));
}

#[test]
fn case_3_without_urgent_items_the_moves_are_the_overflow_tail() {
    let m = m(false);
    for (t, d) in [("a", 120), ("b", 120), ("c", 120), ("d", 90), ("e", 30)] {
        let id = m.task(t, d);
        m.edit(&id, &[("planned", s(&date(0)))]);
    }
    let late = m.task("late", 60);
    m.edit(&late, &[("planned", s(&date(-1)))]);
    let o = m.call("plan.overflow", inp(&[])).unwrap();
    let d = m.day();
    let tail: Vec<String> = list(&o, "moves").iter().map(|x| text(x, "title")).collect();
    assert!(tail.len() >= 2, "the day overflows: {tail:?}");
    let got = moves(&d);
    assert_eq!(got.iter().map(|(t, _)| t.clone()).collect::<Vec<_>>(), tail);
    assert!(
        got.iter().all(|(_, to)| *to == text(&o, "to")),
        "tomorrow is open"
    );
}

#[test]
fn case_8_an_agents_request_is_arbitrated_like_any_item_and_gets_its_record() {
    let m = m(false);
    m.agents_item("from the agent");
    let d = m.day();
    assert_eq!(stay(&d), [("from the agent".into(), "new".into())]);
    m.apply(&[]).unwrap();
    assert_eq!(m.planned()["from the agent"], date(0));
    assert_eq!(m.plan_records(), 1, "its extension record was created");
}

#[test]
fn case_38_a_planned_day_that_does_not_decode_is_new() {
    let m = m(false);
    let id = m.task("odd", 60);
    raw(&m, &id, "planned_day", "\"soon\"");
    assert_eq!(stay(&m.day()), [("odd".into(), "new".into())]);
    m.apply(&[]).unwrap();
    assert_eq!(m.planned()["odd"], date(0));
}

#[test]
fn case_10_an_urgent_item_comes_in_and_the_tail_of_the_others_goes() {
    let m = m(false);
    let a = m.task("a", 200);
    let b = m.task("b", 200);
    m.edit(&a, &[("planned", s(&date(0)))]);
    m.edit(&b, &[("planned", s(&date(0)))]);
    m.hot("hot", 100);
    let d = m.day();
    let kept = stay(&d);
    assert!(kept.contains(&("hot".to_string(), "urgent".to_string())));
    let moved = moves(&d);
    assert_eq!(moved.len(), 1, "one of the two 200 goes: {moved:?}");
    assert_eq!(moved[0].1, date(1));
    assert_eq!(kept.len(), 2);
}

/// The id of the item titled `title`.
fn id_of(m: &M, title: &str) -> String {
    let l = m.call("plan.list", inp(&[])).unwrap();
    let it = list(&l, "items")
        .iter()
        .find(|i| text(i, "title") == title)
        .unwrap();
    text(it, "id")
}

#[test]
fn case_15_a_second_urgent_item_that_does_not_fit_is_a_question_not_a_change() {
    let m = m(false);
    m.hot("u1", 240);
    m.hot("u2", 240);
    let d = m.day();
    let kept = stay(&d);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].1, "urgent");
    let q = &list(&d, "questions")[0];
    let u2 = id_of(&m, if kept[0].0 == "u1" { "u2" } else { "u1" });
    assert_eq!(text(q, "id"), format!("plan-q-urgent-{}-{u2}", date(0)));
    assert_eq!(
        (text(q, "kind"), text(q, "state"), text(q, "item")),
        ("urgent".into(), "new".into(), u2)
    );
    let keys: Vec<String> = list(q, "options").iter().map(|o| text(o, "key")).collect();
    assert_eq!(
        keys,
        [format!("plan:{}", date(0)), format!("plan:{}", date(1))]
    );
    assert_eq!(
        text(&list(q, "options")[0], "label"),
        "today anyway: 480 of 360 min, 120 over"
    );
    assert_eq!(list(&d, "changes").len(), 1, "u2 gets no change");
    let before = m.plan_records();
    let out = m.apply(&[]).unwrap();
    assert_eq!((int(&out, "planned"), int(&out, "asked")), (1, 0));
    assert_eq!(m.plan_records(), before, "PR 1 stores no question");
    assert_eq!(
        m.planned().values().filter(|d| *d == "not planned").count(),
        1
    );
}

#[test]
fn a_warning_names_an_item_no_day_can_hold() {
    let m = m(false);
    m.task("huge", 500);
    m.hot("u", 60);
    let d = m.day();
    let w = &list(&d, "warnings")[0];
    assert_eq!(
        (text(w, "title"), text(w, "reason"), int(w, "duration")),
        ("huge".into(), "too_long".into(), 500)
    );
    assert!(list(&d, "questions").is_empty());
    assert_eq!(list(&d, "changes").len(), 1, "only u");
    assert_eq!(int(field(&d, "after"), "load"), 560);
}

#[test]
fn any_caller_may_propose_and_apply() {
    let m = m(false);
    m.task("a", 100);
    m.call_as(Author::Assistant, "plan.arbitrate", inp(&[]))
        .unwrap();
    let out = m
        .call_as(Author::Assistant, "plan.arbitrate.apply", inp(&[]))
        .unwrap();
    assert_eq!(int(&out, "planned"), 1);
}

#[test]
fn the_descriptors_declare_the_day_actions_and_their_outputs_conform() {
    let m = m(false);
    let all = Module::<SimStore>::actions(&m.plan);
    let get = |name: &str| all.iter().find(|a| a.name == name).expect(name);
    assert!(!get("plan.arbitrate").mutating);
    assert!(get("plan.arbitrate.apply").mutating);
    assert!(!get("plan.arbitrate").pilot_only && !get("plan.arbitrate.apply").pilot_only);
    assert_eq!(get("plan.arbitrate.apply").logged_as, LoggedAs::None);
    let (show, apply) = (get("plan.arbitrate"), get("plan.arbitrate.apply"));
    conforms(&show.output, &m.day()).expect("empty day conforms");
    for (t, d) in [("u1", 240), ("u2", 240), ("u3", 240)] {
        m.hot(t, d);
    }
    m.task("huge", 500);
    m.task("x", 100);
    let d = m.day();
    assert!(!list(&d, "questions").is_empty() && !list(&d, "warnings").is_empty());
    assert!(!list(&d, "stay").is_empty() && has(&d, "retire"));
    conforms(&show.output, &d).expect("output conforms");
    let input = inp(&[("changes", s("a@2026-01-15"))]);
    conforms(&apply.input, &input).expect("input conforms");
    let out = m.apply(&[]).unwrap();
    conforms(&apply.output, &out).expect("apply output conforms");
}

/// A named scenario of the day, built twice in two orders.
fn scenario(m: &M, order: &[usize]) {
    m.block("lunch", 30, "weekdays");
    let items = [
        ("a", 120, "high", None),
        ("b", 90, "normal", None),
        ("c", 60, "low", Some(date(-1))),
        ("d", 300, "normal", Some(date(0))),
        ("e", 30, "high", None),
        ("f", 90, "low", Some(date(2))),
    ];
    let mut ids = BTreeMap::new();
    for &i in order {
        let (t, d, p, planned) = &items[i];
        let id = m.task_with(t, *d, &[("priority", s(p))]);
        if let Some(day) = planned {
            m.edit(&id, &[("planned", s(day))]);
        }
        ids.insert(*t, id);
    }
    m.hot("hot", 60);
    // The stack order is stored data: fix it, whatever the insertion order gave.
    for (k, id) in ids.values().enumerate() {
        let kv = [("id", s(id)), ("to", n(k as i64 + 1))];
        m.call("plan.move", inp(&kv)).unwrap();
    }
}

type Digest = (Vec<(String, String)>, Vec<(String, String)>, i64, i64);

/// The day as titles and minutes only.
fn digest(m: &M) -> Digest {
    let d = m.day();
    (
        stay(&d),
        moves(&d),
        int(field(&d, "after"), "load"),
        int(&d, "free"),
    )
}

#[test]
fn case_37_the_same_data_in_two_insertion_orders_gives_the_same_day() {
    let (x, y) = (m(false), m(false));
    scenario(&x, &[0, 1, 2, 3, 4, 5]);
    scenario(&y, &[5, 4, 3, 2, 1, 0]);
    let (dx, dy) = (digest(&x), digest(&y));
    assert!(
        dx.0.len() > 1 && !dx.1.is_empty(),
        "the scenario keeps and moves: {dx:?}"
    );
    assert_eq!(dx, dy);
}

/// Deterministic pseudo-random numbers.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }
}

#[test]
fn properties_hold_over_generated_days() {
    for seed in 0..60 {
        let mut r = Lcg(seed + 1);
        let m = m(true);
        for b in 0..r.next(3) {
            m.block(&format!("b{b}"), 30 + 30 * r.next(6) as i64, "weekdays");
        }
        if r.next(2) == 0 {
            let day = r.next(3) as i64;
            m.sim.add(event(
                "meet",
                D0 + day * DAY + 9 * H,
                D0 + day * DAY + 13 * H,
            ));
        }
        let mut dues = BTreeMap::new();
        for i in 0..2 + r.next(9) {
            let minutes = [30, 60, 90, 120, 240, 400][r.next(6) as usize];
            let title = format!("t{i}");
            let mut extra = vec![];
            match r.next(8) {
                0 => extra.push(("urgent", s("yes"))),
                1 => {
                    let due = date(r.next(6) as i64 - 1);
                    extra.push(("due", s(&due)));
                    dues.insert(title.clone(), due);
                }
                _ => {}
            }
            let id = m.task_with(&title, minutes, &extra);
            if r.next(3) == 0 {
                m.edit(&id, &[("planned", s(&date(r.next(9) as i64 - 2)))]);
            }
        }
        let before = m.planned();
        let items = m.call("plan.list", inp(&[])).unwrap();
        let minutes: BTreeMap<String, i64> = list(&items, "items")
            .iter()
            .map(|i| (text(i, "title"), int(i, "duration")))
            .collect();
        let title_of: BTreeMap<String, String> = list(&items, "items")
            .iter()
            .map(|i| (text(i, "id"), text(i, "title")))
            .collect();
        let week = m.call("plan.week", inp(&[("span", n(14))])).unwrap();
        let cap: BTreeMap<String, i64> = list(&week, "days")
            .iter()
            .map(|d| (text(d, "date"), int(d, "capacity")))
            .collect();
        let d = m.day();
        let moved: i64 = list(&d, "moves").iter().map(|x| int(x, "duration")).sum();
        assert_eq!(
            int(field(&d, "after"), "load"),
            int(field(&d, "before"), "load") - moved,
            "seed {seed}: after is what remains"
        );
        let mut sent: BTreeMap<String, i64> = BTreeMap::new();
        for x in list(&d, "moves") {
            let (title, to) = (text(x, "title"), text(x, "to"));
            assert!(to > date(0), "seed {seed}: a move goes to a later day");
            *sent.entry(to.clone()).or_default() += int(x, "duration");
            if let Some(due) = dues.get(&title) {
                assert!(to <= *due, "seed {seed}: {title} pushed past its due date");
            }
        }
        for (day, sent) in &sent {
            let held: i64 = before
                .iter()
                .filter(|(_, p)| *p == day)
                .map(|(t, _)| minutes[t])
                .sum();
            assert!(held + sent <= cap[day], "seed {seed}: {day} over capacity");
        }
        for c in texts(&d, "changes") {
            let title = &title_of[c.split_once('@').unwrap().0];
            let was = before[title].as_str();
            assert!(
                was == "not planned" || was <= date(0).as_str(),
                "seed {seed}: a later item moved"
            );
        }
        m.apply(&[("changes", s(&texts(&d, "changes").join(",")))])
            .unwrap();
        let after = m.planned();
        for (title, day) in &before {
            if day.as_str() > date(0).as_str() && day != "not planned" {
                assert_eq!(after[title], *day, "seed {seed}: later {title} moved");
            }
        }
        let again = m.day();
        assert!(
            list(&again, "changes").is_empty(),
            "seed {seed}: not idempotent: {:?}",
            texts(&again, "changes")
        );
        assert_eq!(m.planned(), after, "seed {seed}");
    }
}
