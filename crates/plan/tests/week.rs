//! ST-12 PR 1b: the week plan, `plan.week` and `plan.week.apply` (`.ctdd/stories/ST-12/02_specs.md`,
//! cases 6, 7, 12, 17, 23 to 30, 40, 41, 43, 45, 48, plus the properties of T-6).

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

fn flag(v: &Value, k: &str) -> bool {
    match field(v, k) {
        Value::Bool(b) => *b,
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

    fn edit(&self, id: &str, kv: &[(&str, Value)]) {
        let mut all = vec![("id", s(id))];
        all.extend(kv.iter().cloned());
        self.call("plan.edit", inp(&all)).unwrap();
    }

    fn week(&self, kv: &[(&str, Value)]) -> Value {
        self.call("plan.week", inp(kv)).unwrap()
    }

    fn apply(&self, kv: &[(&str, Value)]) -> Result<Value, ActionError> {
        self.call("plan.week.apply", inp(kv))
    }

    /// Title to planned day (`not planned`), from `plan.list`.
    fn planned(&self) -> BTreeMap<String, String> {
        let l = self.call("plan.list", inp(&[])).unwrap();
        list(&l, "items")
            .iter()
            .map(|i| (text(i, "title"), text(i, "planned")))
            .collect()
    }

    fn problems(&self, id: &str) -> Vec<String> {
        let view = ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock);
        let records = [("item".to_string(), id.to_string())];
        ready(Module::<SimStore>::revalidate(&self.plan, &records, &view))
            .unwrap()
            .into_iter()
            .map(|p| p.id)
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

fn event(id: &str, start: i64, end: i64, all_day: bool) -> Event {
    Event {
        id: id.into(),
        start,
        end,
        all_day,
        response: Response::Accepted,
        free: false,
        own: false,
        title: String::new(),
        environment: None,
    }
}

/// `(title, new)` of the items of day `i` of a `plan.week` answer.
fn on_day(w: &Value, i: usize) -> Vec<(String, bool)> {
    list(&list(w, "days")[i], "items")
        .iter()
        .map(|x| (text(x, "title"), flag(x, "new")))
        .collect()
}

fn titles(w: &Value, i: usize) -> Vec<String> {
    on_day(w, i).into_iter().map(|(t, _)| t).collect()
}

fn unplaced(w: &Value) -> Vec<(String, String)> {
    list(w, "unplaced")
        .iter()
        .map(|u| (text(u, "title"), text(u, "reason")))
        .collect()
}

const SPAN7: (&str, Value) = ("span", Value::Int(7));

#[test]
fn a_seven_day_window_lines_each_date_up_with_its_calendar_and_blocks() {
    let m = m(true);
    m.block("lunch", 30, "weekdays");
    m.block("fri-sync", 45, "fri");
    m.block("sun-run", 60, "sun");
    m.sim
        .add(event("meet", D0 + DAY + 9 * H, D0 + DAY + 12 * H, false));
    m.sim.add(event("off", D0 + 5 * DAY, D0 + 6 * DAY, true));
    let w = m.week(&[SPAN7]);
    assert_eq!((text(&w, "from"), text(&w, "to")), (date(0), date(6)));
    assert_eq!(text(&w, "agenda"), "read");
    let got: Vec<(String, bool, i64, i64)> = list(&w, "days")
        .iter()
        .map(|d| {
            (
                text(d, "date"),
                flag(d, "closed"),
                int(d, "capacity"),
                int(d, "blocks"),
            )
        })
        .collect();
    let want = [
        (date(0), false, 330, 30),
        (date(1), false, 105, 75),
        (date(2), true, 0, 0),
        (date(3), true, 0, 0),
        (date(4), false, 330, 30),
        (date(5), true, 0, 0),
        (date(6), false, 330, 30),
    ];
    assert_eq!(
        got, want,
        "Friday: 3 h meeting, lunch, sync; Tuesday: absence"
    );
}

#[test]
fn cases_6_and_7_a_weekend_and_an_absence_take_nothing() {
    let m = m(true);
    m.sim.add(event("off", D0 + 5 * DAY, D0 + 6 * DAY, true));
    for i in 0..10 {
        m.task(&format!("t{i}"), 300);
    }
    let w = m.week(&[SPAN7]);
    for closed in [2, 3, 5] {
        assert!(titles(&w, closed).is_empty(), "day {closed}");
        assert_eq!(int(&list(&w, "days")[closed], "load"), 0);
    }
    assert_eq!(texts(&w, "changes").len(), 4, "Thu, Fri, Mon, Wed");
    assert_eq!(list(&w, "unplaced").len(), 6);
    assert!(unplaced(&w).iter().all(|(_, r)| r == "no_room"));
    assert_eq!(int(&w, "warnings"), 6);
}

#[test]
fn case_12_a_failing_agenda_falls_back_to_the_setting_and_says_why() {
    for (e, id) in [
        (AgendaError::Unreachable, "agenda_unreachable"),
        (AgendaError::CredentialsUnavailable, "agenda_credentials"),
        (AgendaError::Refused, "agenda_refused"),
    ] {
        let m = m(true);
        m.sim.add(event("meet", D0 + 9 * H, D0 + 12 * H, false));
        m.sim.set_failure(Some(e));
        m.block("lunch", 30, "weekdays");
        let w = m.week(&[SPAN7]);
        assert_eq!(text(&w, "agenda"), id);
        let d = &list(&w, "days")[0];
        assert_eq!((int(d, "capacity"), int(d, "blocks")), (330, 30));
        assert!(flag(&list(&w, "days")[2], "closed"), "weekend closed");
    }
    let w = m(false).week(&[SPAN7]);
    assert_eq!(text(&w, "agenda"), "none");
}

#[test]
fn blocks_reduce_what_the_week_can_hold() {
    let m = m(false);
    m.block("lunch", 60, "weekdays");
    m.task("a", 300);
    m.task("b", 300);
    let w = m.week(&[SPAN7]);
    assert_eq!(titles(&w, 0), ["a"], "cap 300 on Thursday: one item");
    assert_eq!(titles(&w, 1), ["b"]);
}

#[test]
fn case_30_an_empty_stack_gives_empty_days_and_no_warning() {
    let m = m(false);
    let w = m.week(&[]);
    assert_eq!(list(&w, "days").len(), 4, "Thursday to Sunday");
    assert!(texts(&w, "changes").is_empty());
    assert_eq!(int(&w, "warnings"), 0);
    assert!(list(&w, "unplaced").is_empty());
}

#[test]
fn case_48_on_a_sunday_the_default_window_runs_to_the_next_sunday() {
    let m = m(false);
    m.clock.advance(3 * DAY as u64);
    let w = m.week(&[]);
    assert_eq!((text(&w, "from"), text(&w, "to")), (date(3), date(10)));
    let open: Vec<bool> = list(&w, "days")
        .iter()
        .map(|d| !flag(d, "closed"))
        .collect();
    assert_eq!(open, [false, true, true, true, true, true, false, false]);
}

#[test]
fn case_43_a_window_crosses_the_new_year() {
    let m = m(false);
    let w = m.week(&[("from", s("2026-12-29")), ("span", n(5))]);
    let days: Vec<String> = list(&w, "days").iter().map(|d| text(d, "date")).collect();
    assert_eq!(
        days,
        [
            "2026-12-29",
            "2026-12-30",
            "2026-12-31",
            "2027-01-01",
            "2027-01-02"
        ]
    );
    assert!(flag(&list(&w, "days")[4], "closed"), "a Saturday");
}

#[test]
fn case_27_a_bad_window_is_refused_whatever_the_action() {
    let m = m(false);
    for kv in [
        vec![("from", s("2026-01-14"))],
        vec![("from", s("soon"))],
        vec![("from", n(5))],
        vec![("span", n(0))],
        vec![("span", n(15))],
        vec![("span", s("3"))],
    ] {
        assert_eq!(
            refusal(m.call("plan.week", inp(&kv))),
            "week_window_invalid"
        );
        assert_eq!(
            refusal(m.call("plan.week.apply", inp(&kv))),
            "week_window_invalid"
        );
    }
    let ok = m.week(&[("from", s("2026-01-15")), ("span", n(14))]);
    assert_eq!(list(&ok, "days").len(), 14);
}

#[test]
fn case_45_a_bad_window_ranks_nothing() {
    let m = m(false);
    m.agents_item("theirs");
    assert_eq!(
        refusal(m.call("plan.week", inp(&[("span", n(0))]))),
        "week_window_invalid"
    );
    assert_eq!(refusal(m.apply(&[("span", n(99))])), "week_window_invalid");
    assert_eq!(m.plan_records(), 0, "no rank, no extension record");
    m.week(&[]);
    assert_eq!(m.plan_records(), 1, "a valid call ranks it");
}

#[test]
fn case_28_a_window_from_next_monday_leaves_todays_items_alone() {
    let m = m(false);
    let today = m.task("today", 100);
    let thu = m.task("thursday", 100);
    m.edit(&today, &[("planned", s(&date(0)))]);
    m.edit(&thu, &[("planned", s(&date(0)))]);
    m.task("fresh", 100);
    let w = m.week(&[("from", s(&date(4)))]);
    assert_eq!(text(&w, "from"), date(4));
    assert_eq!(texts(&w, "changes").len(), 1);
    assert_eq!(titles(&w, 0), ["fresh"]);
    assert_eq!(
        int(&list(&w, "days")[0], "load"),
        100,
        "today's items do not load Monday"
    );
    m.apply(&[("from", s(&date(4)))]).unwrap();
    let p = m.planned();
    assert_eq!(p["today"], date(0));
    assert_eq!(p["fresh"], date(4));
}

#[test]
fn case_17_a_slipped_item_is_placed_again_with_its_old_day_shown() {
    let m = m(false);
    let a = m.task("slipped", 60);
    let b = m.task("slipped-long", 500);
    m.edit(&a, &[("planned", s("2026-01-14"))]);
    m.edit(&b, &[("planned", s("2026-01-13"))]);
    let w = m.week(&[SPAN7]);
    assert_eq!(texts(&w, "changes"), [format!("{a}@{}", date(0))]);
    let u = &list(&w, "unplaced")[0];
    assert_eq!(
        (text(u, "title"), text(u, "reason"), text(u, "from")),
        (
            "slipped-long".into(),
            "too_long".into(),
            "2026-01-13".into()
        )
    );
    assert!(!has(u, "suggest"));
    m.apply(&[SPAN7]).unwrap();
    let p = m.planned();
    assert_eq!(p["slipped"], date(0));
    assert_eq!(
        p["slipped-long"], "2026-01-13",
        "unplaced keeps its old day"
    );
}

#[test]
fn case_41_a_malformed_planned_day_is_a_repair_with_no_from() {
    let m = m(false);
    let id = m.task("odd", 60);
    raw(&m, &id, "planned_day", "\"soon\"");
    assert_eq!(m.problems(&id), ["bad_planned"]);
    let w = m.week(&[SPAN7]);
    assert_eq!(texts(&w, "changes"), [format!("{id}@{}", date(0))]);
    m.apply(&[SPAN7]).unwrap();
    assert_eq!(m.planned()["odd"], date(0));
    assert!(m.problems(&id).is_empty(), "revalidate stops reporting it");
}

#[test]
fn cases_13_and_50_an_urgent_item_shows_a_suggestion_and_writes_nothing() {
    let m = m(false);
    let big = m.task("big", 360);
    m.edit(&big, &[("planned", s(&date(0)))]);
    m.task_with("hot", 60, &[("urgent", s("yes"))]);
    m.task("plain", 60);
    let w = m.week(&[SPAN7]);
    let u = &list(&w, "unplaced")[0];
    assert_eq!(
        (text(u, "title"), text(u, "reason"), text(u, "suggest")),
        ("hot".into(), "urgent".into(), date(1))
    );
    assert_eq!(texts(&w, "changes").len(), 1, "only the plain one");
    m.apply(&[SPAN7]).unwrap();
    assert_eq!(m.planned()["hot"], "not planned");
}

#[test]
fn cases_14_and_15_a_due_date_decides_between_placed_and_urgent() {
    let m = m(false);
    m.task("fill", 360);
    m.task_with("late", 60, &[("due", s(&date(0)))]);
    m.task_with("early-enough", 60, &[("due", s(&date(4)))]);
    let w = m.week(&[SPAN7]);
    assert_eq!(unplaced(&w), [("late".into(), "urgent".into())]);
    assert_eq!(titles(&w, 1), ["early-enough"]);
}

#[test]
fn case_40_an_item_from_the_agents_is_placed_like_any_other() {
    let m = m(false);
    let id = m.agents_item("from the agent");
    let w = m.week(&[SPAN7]);
    assert_eq!(titles(&w, 0), ["from the agent"]);
    m.apply(&[SPAN7]).unwrap();
    assert_eq!(m.planned()["from the agent"], date(0));
    assert!(m.problems(&id).is_empty());
    assert_eq!(m.plan_records(), 1, "its extension record was created");
}

#[test]
fn cases_23_and_24_apply_writes_the_shown_changes_and_a_second_proposal_is_empty() {
    let m = m(false);
    for (t, d) in [("a", 200), ("b", 200), ("c", 200)] {
        m.task(t, d);
    }
    let w = m.week(&[SPAN7]);
    let shown = texts(&w, "changes");
    assert_eq!(shown.len(), 3);
    let out = m.apply(&[SPAN7, ("changes", s(&shown.join(",")))]).unwrap();
    assert_eq!((int(&out, "planned"), int(&out, "unplaced")), (3, 0));
    assert_eq!(
        m.planned().values().filter(|d| *d != "not planned").count(),
        3
    );
    let again = m.week(&[SPAN7]);
    assert!(texts(&again, "changes").is_empty());
    assert!(on_day(&again, 0).iter().all(|(_, new)| !new), "all kept");
    let out = m.apply(&[SPAN7]).unwrap();
    assert_eq!(int(&out, "planned"), 0);
}

#[test]
fn case_25_apply_refuses_when_the_proposal_changed_and_writes_nothing() {
    let m = m(false);
    m.task("a", 100);
    let shown = texts(&m.week(&[SPAN7]), "changes").join(",");
    m.task("b", 100);
    assert_eq!(
        refusal(m.apply(&[SPAN7, ("changes", s(&shown))])),
        "proposal_changed"
    );
    assert!(m.planned().values().all(|d| d == "not planned"));
    let shown = texts(&m.week(&[SPAN7]), "changes").join(",");
    m.apply(&[SPAN7, ("changes", s(&shown))]).unwrap();
}

#[test]
fn case_25_apply_refuses_a_change_that_is_no_longer_proposed() {
    let m = m(false);
    m.task("a", 100);
    let b = m.task("b", 100);
    let shown = texts(&m.week(&[SPAN7]), "changes").join(",");
    m.edit(&b, &[("planned", s(&date(3)))]);
    assert_eq!(
        refusal(m.apply(&[SPAN7, ("changes", s(&shown))])),
        "proposal_changed"
    );
    assert_eq!(m.planned()["a"], "not planned");
}

#[test]
fn a_changes_value_that_is_not_text_is_refused_not_ignored() {
    let m = m(false);
    m.task("a", 100);
    for bad in [n(1), Value::List(vec![s("x@2026-01-12")])] {
        assert_eq!(
            refusal(m.apply(&[SPAN7, ("changes", bad)])),
            "proposal_changed"
        );
    }
    assert_eq!(m.planned()["a"], "not planned");
}

#[test]
fn case_26_changes_are_compared_as_a_set_and_an_empty_text_is_the_empty_set() {
    let m = m(false);
    m.task("a", 300);
    m.task("b", 300);
    let mut shown = texts(&m.week(&[SPAN7]), "changes");
    shown.reverse();
    m.apply(&[
        SPAN7,
        ("changes", s(&format!(" {} , {} ,", shown[0], shown[1]))),
    ])
    .unwrap();
    assert_eq!(
        m.planned().values().filter(|d| *d != "not planned").count(),
        2
    );
    let m = self::m(false);
    m.task("a", 100);
    assert_eq!(refusal(m.apply(&[("changes", s(""))])), "proposal_changed");
    let empty = self::m(false);
    empty.apply(&[("changes", s(""))]).unwrap();
}

#[test]
fn any_caller_may_propose_and_apply() {
    let m = m(false);
    m.task("a", 100);
    m.call_as(Author::Assistant, "plan.week", inp(&[])).unwrap();
    let out = m
        .call_as(Author::Assistant, "plan.week.apply", inp(&[]))
        .unwrap();
    assert_eq!(int(&out, "planned"), 1);
}

#[test]
fn the_descriptors_declare_the_week_actions() {
    let m = m(false);
    let all = Module::<SimStore>::actions(&m.plan);
    let get = |name: &str| all.iter().find(|a| a.name == name).expect(name);
    assert!(!get("plan.week").mutating);
    assert!(get("plan.week.apply").mutating);
    assert_eq!(get("plan.week.apply").logged_as, LoggedAs::None);
}

/// A named scenario of `plan.week`, built twice in two orders.
fn scenario(m: &M, order: &[usize]) {
    m.block("lunch", 30, "weekdays");
    let items = [
        ("a", 240, "high"),
        ("b", 120, "normal"),
        ("c", 60, "low"),
        ("d", 300, "normal"),
        ("e", 30, "high"),
        ("f", 90, "low"),
    ];
    let mut ids = BTreeMap::new();
    for &i in order {
        let (t, d, p) = items[i];
        ids.insert(t, m.task_with(t, d, &[("priority", s(p))]));
    }
    // The stack order is stored data: fix it, whatever the insertion order gave.
    for (k, id) in ids.values().enumerate() {
        let kv = [("id", s(id)), ("to", n(k as i64 + 1))];
        m.call("plan.move", inp(&kv)).unwrap();
    }
}

/// The week as titles only: days, unplaced, changes mapped to titles.
type Digest = (Vec<Vec<String>>, Vec<(String, String)>, Vec<String>);

fn digest(m: &M) -> Digest {
    let w = m.week(&[SPAN7]);
    let by_id: BTreeMap<String, String> = {
        let l = m.call("plan.list", inp(&[])).unwrap();
        list(&l, "items")
            .iter()
            .map(|i| (text(i, "id"), text(i, "title")))
            .collect()
    };
    let days = (0..7).map(|i| titles(&w, i)).collect();
    let changes = texts(&w, "changes")
        .iter()
        .map(|c| {
            let (id, day) = c.split_once('@').unwrap();
            format!("{}@{day}", by_id[id])
        })
        .collect();
    (days, unplaced(&w), changes)
}

#[test]
fn case_29_the_same_data_in_two_insertion_orders_gives_the_same_week() {
    let (x, y) = (m(false), m(false));
    scenario(&x, &[0, 1, 2, 3, 4, 5]);
    scenario(&y, &[5, 4, 3, 2, 1, 0]);
    let (dx, dy) = (digest(&x), digest(&y));
    assert!(dx.0.iter().any(|d| d.len() > 1), "the scenario fills days");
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
fn properties_hold_over_generated_weeks() {
    for seed in 0..40 {
        let mut r = Lcg(seed + 1);
        let m = m(true);
        for b in 0..r.next(3) {
            m.block(&format!("b{b}"), 30 + 30 * r.next(6) as i64, "weekdays");
        }
        if r.next(2) == 0 {
            let day = r.next(7) as i64;
            m.sim.add(event(
                "meet",
                D0 + day * DAY + 9 * H,
                D0 + day * DAY + 13 * H,
                false,
            ));
        }
        let mut kept = BTreeMap::new();
        let mut marked = BTreeMap::new();
        for i in 0..2 + r.next(8) {
            let minutes = [30, 60, 90, 120, 240, 400][r.next(6) as usize];
            let title = format!("t{i}");
            let mut extra = vec![];
            match r.next(8) {
                0 => {
                    extra.push(("urgent", s("yes")));
                    marked.insert(title.clone(), None);
                }
                1 => {
                    let due = date(r.next(5) as i64);
                    extra.push(("due", s(&due)));
                    marked.insert(title.clone(), Some(due));
                }
                _ => {}
            }
            let id = m.task_with(&title, minutes, &extra);
            if r.next(3) == 0 {
                let day = date(r.next(8) as i64 - 1);
                m.edit(&id, &[("planned", s(&day))]);
                if day >= date(0) {
                    kept.insert(title, day);
                }
            }
        }
        let before = m.planned();
        let w = m.week(&[SPAN7]);
        for d in list(&w, "days") {
            let (cap, load) = (int(d, "capacity"), int(d, "load"));
            let new: i64 = list(d, "items")
                .iter()
                .filter(|x| flag(x, "new"))
                .map(|x| int(x, "duration"))
                .sum();
            assert!(
                new == 0 || load <= cap,
                "seed {seed}: {new} placed, load {load} cap {cap}"
            );
            for x in list(d, "items").iter().filter(|x| flag(x, "new")) {
                match marked.get(&text(x, "title")) {
                    Some(None) => panic!("seed {seed}: an urgent task was placed"),
                    Some(Some(due)) => assert!(
                        text(d, "date") <= *due,
                        "seed {seed}: placed after its due date"
                    ),
                    None => {}
                }
            }
            let closed = flag(d, "closed");
            assert!(!closed || new == 0, "seed {seed}: closed day takes nothing");
        }
        let widest = list(&w, "days")
            .iter()
            .map(|d| int(d, "capacity"))
            .max()
            .unwrap();
        for u in list(&w, "unplaced") {
            let dur = int(u, "duration");
            match text(u, "reason").as_str() {
                "no_room" => {
                    for d in list(&w, "days") {
                        assert!(
                            int(d, "capacity") - int(d, "load") < dur,
                            "seed {seed}: {} had room on {}",
                            text(u, "title"),
                            text(d, "date")
                        );
                    }
                    assert!(
                        widest == 0 || dur <= widest,
                        "seed {seed}: no_room above widest"
                    );
                }
                "too_long" => assert!(dur > widest && widest > 0, "seed {seed}"),
                other => assert_eq!(other, "urgent"),
            }
        }
        m.apply(&[SPAN7, ("changes", s(&texts(&w, "changes").join(",")))])
            .unwrap();
        let after = m.planned();
        for (title, day) in &kept {
            assert_eq!(after[title], *day, "seed {seed}: a kept item moved");
        }
        for (title, d) in &before {
            let slipped = d.as_str() < "2026-01-15";
            let was_planned = d != "not planned";
            assert!(
                slipped || !was_planned || after[title] == *d,
                "seed {seed}: {title} moved"
            );
        }
        let again = m.week(&[SPAN7]);
        assert!(
            texts(&again, "changes").is_empty(),
            "seed {seed}: not idempotent"
        );
        assert_eq!(m.planned(), after, "seed {seed}");
    }
}
