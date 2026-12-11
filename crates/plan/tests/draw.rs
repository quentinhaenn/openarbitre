//! ST-14 PR 1: `plan.blocks`, the plan drawn as blocks (`.ctdd/stories/ST-14/02_specs.md`, cases
//! 1 to 9, 11, 16 to 20, 23 to 31, 33 to 39 and properties P-1 to P-6).

use std::rc::Rc;

use arbitre_core::*;
use arbitre_plan::Plan;
use arbitre_plan::agenda::{AgendaError, Event, Response, SimAgenda};

/// 2026-01-15 (a Thursday) 14:05 UTC.
const NOW: u64 = 1_768_485_900_000;
/// 2026-01-16 (a Friday) 00:00 UTC.
const FRI: i64 = 1_768_521_600_000;
const H: i64 = 3_600_000;
const M: i64 = 60_000;
const THU: &str = "2026-01-15";
const FRI_D: &str = "2026-01-16";

struct W {
    store: SimStore,
    clock: SimClock,
    plan: Plan,
    sim: Rc<SimAgenda>,
}

fn w(now: u64, connected: bool) -> W {
    let sim = Rc::new(SimAgenda::default());
    W {
        store: SimStore::new(DeviceId::from_u128(1)),
        clock: SimClock::new(now),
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

fn keys(v: &Value) -> Vec<&str> {
    match v {
        Value::Object(o) => o.keys().map(String::as_str).collect(),
        _ => panic!("not an object"),
    }
}

fn event(start: i64, end: i64) -> Event {
    Event {
        id: format!("e{start}"),
        start,
        end,
        all_day: false,
        response: Response::Accepted,
        free: false,
        own: false,
        title: String::new(),
        environment: None,
    }
}

impl W {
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

    /// An item of `minutes` planned on `day`; returns its id.
    fn task(&self, title: &str, minutes: i64, day: &str) -> String {
        let kv = [("title", s(title)), ("minutes", Value::Int(minutes))];
        let id = text(&self.call("plan.add", inp(&kv)).unwrap(), "id");
        let kv = [("id", s(&id)), ("planned", s(day))];
        self.call("plan.edit", inp(&kv)).unwrap();
        id
    }

    fn blocks(&self, kv: &[(&str, Value)]) -> Value {
        self.call("plan.blocks", inp(kv)).unwrap()
    }

    /// The blocks of the day `date` of an answer.
    fn day(v: &Value, date: &str) -> Value {
        list(v, "days")
            .iter()
            .find(|d| text(d, "date") == date)
            .unwrap_or_else(|| panic!("no day {date}"))
            .clone()
    }
}

/// `(start, end)` of the view, as `HH:MM` pairs.
fn times(b: &Value) -> (String, String) {
    let v = field(b, "view");
    let hm = |k: &str| text(v, k)[11..16].to_string();
    (hm("start"), hm("end"))
}

fn spans(day: &Value) -> Vec<(String, String)> {
    list(day, "blocks").iter().map(times).collect()
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.into(), b.into())
}

fn one_day(w: &W, date: &str) -> Value {
    W::day(
        &w.blocks(&[("from", s(date)), ("span", Value::Int(1))]),
        date,
    )
}

#[test]
fn items_in_stack_order_from_nine() {
    let w = w(NOW, true);
    w.task("a", 120, FRI_D);
    w.task("b", 60, FRI_D);
    let d = one_day(&w, FRI_D);
    assert_eq!(spans(&d), [pair("09:00", "11:00"), pair("11:00", "12:00")]);
    let first = &list(&d, "blocks")[0];
    assert_eq!(
        text(field(first, "view"), "start"),
        "2026-01-16T09:00:00+00:00"
    );
}

#[test]
fn a_meeting_pushes_the_block_and_counts_only_when_it_blocks() {
    let w = w(NOW, true);
    w.sim.add(event(FRI + 10 * H, FRI + 11 * H));
    w.task("a", 120, FRI_D);
    assert_eq!(spans(&one_day(&w, FRI_D)), [pair("11:00", "13:00")]);
}

#[test]
fn declined_free_and_own_events_do_not_block_tentative_does() {
    let w = w(NOW, true);
    let mut declined = event(FRI + 9 * H, FRI + 10 * H);
    declined.response = Response::Declined;
    let mut free = event(FRI + 9 * H, FRI + 10 * H);
    free.id = "free".into();
    free.free = true;
    let mut own = event(FRI + 9 * H, FRI + 10 * H);
    own.id = "own".into();
    own.own = true;
    for e in [declined, free, own] {
        w.sim.add(e);
    }
    let mut tentative = event(FRI + 11 * H, FRI + 12 * H);
    tentative.id = "tent".into();
    tentative.response = Response::Tentative;
    w.sim.add(tentative);
    w.task("a", 120, FRI_D);
    // 09:00-11:00 is free (the three do not count), so the 120 minutes fit before the tentative one.
    assert_eq!(spans(&one_day(&w, FRI_D)), [pair("09:00", "11:00")]);
    w.task("b", 60, FRI_D);
    assert_eq!(
        spans(&one_day(&w, FRI_D)),
        [pair("09:00", "11:00"), pair("12:00", "13:00")]
    );
}

#[test]
fn small_items_share_one_daily_block_with_a_constant_title() {
    let w = w(NOW, true);
    w.task("a", 10, FRI_D);
    w.task("b", 10, FRI_D);
    w.task("c", 29, FRI_D);
    w.task("big", 30, FRI_D);
    let d = one_day(&w, FRI_D);
    let b = list(&d, "blocks");
    assert_eq!(b.len(), 2);
    assert_eq!(times(&b[0]), pair("09:00", "09:30"));
    assert_eq!(text(&b[0], "kind"), "item");
    assert_eq!(text(&b[1], "kind"), "daily");
    assert_eq!(int(&b[1], "minutes"), 49);
    assert_eq!(text(field(&b[1], "view"), "title"), "Focus — small tasks");
    assert_eq!(text(&b[1], "subject"), "daily");
    assert_eq!(list(&b[1], "items").len(), 3);
}

#[test]
fn a_lone_small_item_gets_a_block_of_thirty() {
    let w = w(NOW, true);
    w.task("a", 10, FRI_D);
    assert_eq!(spans(&one_day(&w, FRI_D)), [pair("09:00", "09:30")]);
}

#[test]
fn no_slot_when_it_does_not_fit_and_never_split() {
    let w = w(NOW, true);
    for h in [10, 12, 14, 16] {
        w.sim.add(event(FRI + h * H + H / 2, FRI + (h + 1) * H));
    }
    w.task("a", 120, FRI_D);
    w.task("long", 600, FRI_D);
    let d = one_day(&w, FRI_D);
    assert_eq!(list(&d, "blocks").len(), 0);
    let u = list(&d, "unplaced");
    assert_eq!(u.len(), 2);
    assert_eq!(text(&u[0], "reason"), "no_slot");
    assert_eq!(int(&u[1], "minutes"), 600);
    let all = w.blocks(&[("from", s(FRI_D)), ("span", Value::Int(1))]);
    assert_eq!(int(&all, "warnings"), 2);
}

#[test]
fn a_closed_day_reports_the_item_and_draws_nothing() {
    let w = w(NOW, true);
    w.task("sat", 60, "2026-01-17");
    let d = one_day(&w, "2026-01-17");
    assert_eq!(field(&d, "closed"), &Value::Bool(true));
    assert_eq!(list(&d, "blocks").len(), 0);
    assert_eq!(list(&d, "unplaced").len(), 1);
}

#[test]
fn today_starts_after_now_on_the_grid() {
    let w = w(NOW, true); // 14:05
    w.task("a", 60, THU);
    assert_eq!(spans(&one_day(&w, THU)), [pair("14:15", "15:15")]);
}

#[test]
fn today_after_work_hours_has_no_slot_and_before_nine_starts_at_nine() {
    let late = w(NOW + 4 * 3_600_000, true); // 18:05
    late.task("a", 30, THU);
    let d = one_day(&late, THU);
    assert_eq!(list(&d, "blocks").len(), 0);
    assert_eq!(list(&d, "unplaced").len(), 1);
    let early = w(NOW - 8 * 3_600_000, true); // 06:05
    early.task("a", 30, THU);
    assert_eq!(spans(&one_day(&early, THU)), [pair("09:00", "09:30")]);
}

#[test]
fn a_meeting_before_work_hours_and_an_off_grid_end() {
    let w = w(NOW, true);
    w.sim.add(event(FRI + 7 * H, FRI + 9 * H + 30 * M));
    w.task("a", 30, FRI_D);
    assert_eq!(spans(&one_day(&w, FRI_D)), [pair("09:30", "10:00")]);
    let w2 = self::w(NOW, true);
    w2.sim.add(event(FRI + 9 * H, FRI + 10 * H + 20 * M));
    w2.task("a", 30, FRI_D);
    assert_eq!(spans(&one_day(&w2, FRI_D)), [pair("10:30", "11:00")]);
}

#[test]
fn work_hours_follow_the_zone_on_a_dst_day() {
    // Paris, Sunday 2026-03-29 (spring forward): 09:00 is +02:00.
    let w = w(1_774_500_000_000, true); // 2026-03-26
    w.clock
        .set_timezone(jiff::tz::TimeZone::get("Europe/Paris").unwrap());
    let kv = [("minutes", Value::Int(480)), ("weekday", s("sun"))];
    w.call("plan.capacity.set", inp(&kv)).unwrap();
    w.task("a", 60, "2026-03-29");
    let d = one_day(&w, "2026-03-29");
    let b = &list(&d, "blocks")[0];
    assert_eq!(text(field(b, "view"), "start"), "2026-03-29T09:00:00+02:00");
    assert_eq!(text(field(b, "view"), "end"), "2026-03-29T10:00:00+02:00");
}

#[test]
fn items_without_a_usable_day_are_undrawn() {
    let w = w(NOW, true);
    w.task("drawn", 60, FRI_D);
    let kv = [("title", s("undated")), ("minutes", Value::Int(30))];
    w.call("plan.add", inp(&kv)).unwrap();
    w.task("far", 60, "2026-02-20");
    let v = w.blocks(&[("from", s(FRI_D)), ("span", Value::Int(3))]);
    assert_eq!(int(&v, "undrawn"), 2);
    assert_eq!(list(&v, "days").len(), 3);
}

#[test]
fn done_items_are_not_drawn() {
    let w = w(NOW, true);
    let id = w.task("a", 60, FRI_D);
    w.call("plan.done", inp(&[("id", s(&id))])).unwrap();
    assert_eq!(list(&one_day(&w, FRI_D), "blocks").len(), 0);
}

#[test]
fn the_window_is_checked_like_the_week_plan() {
    let w = w(NOW, true);
    for kv in [
        [("from", s("2026-01-14"))],
        [("from", s("soon"))],
        [("span", Value::Int(0))],
        [("span", Value::Int(15))],
    ] {
        let e = w.call("plan.blocks", inp(&kv)).expect_err("refusal");
        assert_eq!(e.id(), "week_window_invalid");
    }
}

#[test]
fn agenda_states_decide_writable() {
    let read = w(NOW, true);
    let v = read.blocks(&[]);
    assert_eq!(text(&v, "agenda"), "read");
    assert_eq!(field(&v, "writable"), &Value::Bool(true));
    assert_eq!(text(field(&v, "hours"), "start"), "09:00");
    assert_eq!(text(field(&v, "hours"), "end"), "18:00");
    let none = w(NOW, false);
    let v = none.blocks(&[]);
    assert_eq!(text(&v, "agenda"), "none");
    assert_eq!(field(&v, "writable"), &Value::Bool(false));
    let down = w(NOW, true);
    down.sim.set_failure(Some(AgendaError::Unreachable));
    down.task("a", 60, FRI_D);
    let v = down.blocks(&[("from", s(FRI_D)), ("span", Value::Int(1))]);
    assert_eq!(text(&v, "agenda"), "agenda_unreachable");
    assert_eq!(field(&v, "writable"), &Value::Bool(false));
    assert_eq!(spans(&W::day(&v, FRI_D)), [pair("09:00", "10:00")]);
}

#[test]
fn view_shows_only_the_neutral_title() {
    let w = w(NOW, true);
    let id = w.task("negotiate the raise of Z", 60, FRI_D);
    let d = one_day(&w, FRI_D);
    let b = &list(&d, "blocks")[0];
    let view = field(b, "view");
    assert_eq!(keys(view), ["end", "start", "status", "title"]);
    assert_eq!(text(view, "title"), "Focus");
    assert_eq!(text(view, "status"), "busy");
    assert_eq!(text(b, "subject"), "none");
    let shown = format!("{view:?}");
    assert!(!shown.contains("raise") && !shown.contains(&id));
    // The pilot's side names the item; the key does not.
    assert_eq!(
        text(&list(b, "items")[0], "title"),
        "negotiate the raise of Z"
    );
    assert!(!text(b, "key").contains(&id));
}

#[test]
fn deterministic_idempotent_and_writes_nothing_more() {
    let w = w(NOW, true);
    w.sim.add(event(FRI + 10 * H, FRI + 11 * H));
    w.sim.add(event(FRI + 14 * H, FRI + 15 * H));
    w.task("a", 90, FRI_D);
    w.task("b", 20, FRI_D);
    let first = w.blocks(&[("from", s(FRI_D))]);
    let before = w.call("plan.list", inp(&[])).unwrap();
    assert_eq!(w.blocks(&[("from", s(FRI_D))]), first);
    assert_eq!(w.call("plan.list", inp(&[])).unwrap(), before);
    // The same calendar added in the other order.
    let w2 = self::w(NOW, true);
    w2.sim.add(event(FRI + 14 * H, FRI + 15 * H));
    w2.sim.add(event(FRI + 10 * H, FRI + 11 * H));
    w2.task("a", 90, FRI_D);
    w2.task("b", 20, FRI_D);
    let again = w2.blocks(&[("from", s(FRI_D))]);
    let a = |v: &Value| format!("{:?}", spans(&W::day(v, FRI_D)));
    assert_eq!(a(&first), a(&again));
}

#[test]
fn unplaced_and_drawn_keys_are_stable_across_devices() {
    let (a, b) = (w(NOW, true), w(NOW, true));
    for x in [&a, &b] {
        x.task("a", 60, FRI_D);
    }
    // Ids differ per device here, so only the shape is common: `<date>/<16 hex>`.
    let k = text(&list(&one_day(&a, FRI_D), "blocks")[0], "key");
    let (date, hash) = k.split_once('/').unwrap();
    assert_eq!(date, FRI_D);
    assert_eq!(hash.len(), 16);
    assert!(
        hash.bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
}

/// Deterministic pseudo-random numbers.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self, n: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as i64) % n
    }
}

fn minutes_of(t: &str) -> i64 {
    let h: i64 = t[11..13].parse().unwrap();
    let m: i64 = t[14..16].parse().unwrap();
    h * 60 + m
}

#[test]
fn properties_on_generated_plans() {
    let mut rng = Lcg(7);
    for case in 0..60 {
        let today = case % 2 == 0;
        let (date, day0) = if today {
            (THU, FRI - 24 * H)
        } else {
            (FRI_D, FRI)
        };
        let now = NOW + (rng.next(6 * 60) * M) as u64; // up to 20:05
        let w = w(now, true);
        let mut busy = Vec::new();
        for _ in 0..rng.next(4) {
            let start = day0 + (rng.next(14 * 4) + 28) * 15 * M; // 07:00 to 20:30
            let end = start + (rng.next(8) + 1) * 15 * M;
            w.sim.add(event(start, end));
            busy.push(((start - day0) / M, (end - day0) / M));
        }
        let mut ids = Vec::new();
        for i in 0..=rng.next(7) {
            let minutes = [5, 10, 29, 30, 45, 60, 90, 120, 200][rng.next(9) as usize];
            let title = format!("secret job {case}-{i}");
            ids.push((w.task(&title, minutes, date), title, minutes));
        }
        let d = one_day(&w, date);
        let blocks = list(&d, "blocks");
        let unplaced = list(&d, "unplaced");
        let ceil_now = {
            let n = w.clock.now() as i64 - day0;
            (n + 15 * M - 1) / (15 * M) * 15
        };
        let mut seen: Vec<(i64, i64)> = Vec::new();
        let mut keys_seen = Vec::new();
        let mut placed = 0;
        for b in blocks {
            let (st, en) = (
                minutes_of(&text(field(b, "view"), "start")),
                minutes_of(&text(field(b, "view"), "end")),
            );
            // P-1: disjoint from meetings and from each other.
            for (bs, be) in busy.iter().chain(seen.iter()) {
                assert!(
                    en <= *bs || st >= *be,
                    "case {case}: overlap {st}-{en} / {bs}-{be}"
                );
            }
            seen.push((st, en));
            // P-2: length.
            let items = list(b, "items");
            let sum: i64 = items.iter().map(|i| int(i, "minutes")).sum();
            let want = if text(b, "kind") == "daily" {
                sum.max(30)
            } else {
                sum
            };
            assert_eq!(en - st, want, "case {case}");
            assert_eq!(int(b, "minutes"), want);
            assert!(want >= 30);
            // P-3: work hours, grid, not before now on today.
            assert!(
                st >= 540 && en <= 1080 && st % 15 == 0,
                "case {case}: {st}-{en}"
            );
            if today {
                assert!(st >= ceil_now, "case {case}: {st} < now {ceil_now}");
            }
            // P-4: privacy.
            let view = field(b, "view");
            assert_eq!(keys(view), ["end", "start", "status", "title"]);
            let title = text(view, "title");
            assert!(title == "Focus" || title == "Focus — small tasks");
            let shown = format!("{view:?}");
            for (id, t, _) in &ids {
                assert!(!shown.contains(t.as_str()) && !shown.contains(id.as_str()));
                assert!(!text(b, "key").contains(id.as_str()));
            }
            keys_seen.push(text(b, "key"));
            placed += items.len();
        }
        for u in unplaced {
            keys_seen.push(text(u, "key"));
            placed += list(u, "items").len();
        }
        // P-5: unique keys. P-6: every planned item is in exactly one place.
        let mut sorted = keys_seen.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), keys_seen.len(), "case {case}");
        assert_eq!(placed, ids.len(), "case {case}");
    }
}
impl W {
    fn public(&self, id: &str, subject: &str) -> Result<Value, ActionError> {
        self.call("plan.edit", inp(&[("id", s(id)), ("public", s(subject))]))
    }

    /// Writes a field of the item's record by hand, as a merge from another device would.
    fn raw(&self, id: &str, field: &str, raw: &str) {
        let view = ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock);
        let change = Change::field(field, raw.as_bytes());
        ready(view.apply(&[("item".into(), id.into(), change)])).unwrap();
    }
}

fn view_title(d: &Value, i: usize) -> String {
    text(field(&list(d, "blocks")[i], "view"), "title")
}

#[test]
fn a_valid_subject_titles_the_block() {
    let w = w(NOW, true);
    let id = w.task("negotiate the raise of Z", 60, FRI_D);
    let shown = w.public(&id, "HR").unwrap();
    assert_eq!(text(&shown, "public"), "HR");
    let d = one_day(&w, FRI_D);
    assert_eq!(view_title(&d, 0), "Focus — HR");
    assert_eq!(text(&list(&d, "blocks")[0], "subject"), "public");
    assert!(!format!("{:?}", field(&list(&d, "blocks")[0], "view")).contains("raise"));
}

#[test]
fn changing_the_subject_changes_only_the_title() {
    let w = w(NOW, true);
    let id = w.task("a", 60, FRI_D);
    w.public(&id, "HR").unwrap();
    let before = one_day(&w, FRI_D);
    w.public(&id, "Admin").unwrap();
    let after = one_day(&w, FRI_D);
    assert_eq!(view_title(&after, 0), "Focus — Admin");
    let (b, a) = (&list(&before, "blocks")[0], &list(&after, "blocks")[0]);
    assert_eq!(times(b), times(a));
    assert_eq!(text(b, "key"), text(a, "key"));
    assert_eq!(field(b, "items"), field(a, "items"));
}

#[test]
fn an_invalid_stored_subject_falls_back_to_the_neutral_title() {
    let w = w(NOW, true);
    let long = "a".repeat(41);
    let bad = ["a\nb", "x—y", long.as_str(), " HR", "HR\u{202e}", "HR "];
    for (i, raw) in bad.iter().enumerate() {
        let id = w.task(&format!("t{i}"), 30, FRI_D);
        w.raw(&id, "public_subject", &format!("\"{raw}\""));
    }
    let d = one_day(&w, FRI_D);
    for (i, raw) in bad.iter().enumerate() {
        assert_eq!(view_title(&d, i), "Focus", "{raw:?}");
        assert_eq!(text(&list(&d, "blocks")[i], "subject"), "none");
    }
}

#[test]
fn a_subject_is_refused_when_invalid_or_conflicting() {
    let w = w(NOW, true);
    let id = w.task("a", 60, FRI_D);
    let long = "a".repeat(41);
    for bad in ["", "a\nb", "x—y", " HR", long.as_str()] {
        let e = w.public(&id, bad).expect_err("refusal");
        assert_eq!(e.id(), "public_invalid", "{bad:?}");
    }
    assert_eq!(view_title(&one_day(&w, FRI_D), 0), "Focus");
    w.public(&id, &"a".repeat(40)).unwrap();
    let kv = [
        ("id", s(&id)),
        ("public", s("HR")),
        ("remove_public", s("yes")),
    ];
    let e = w.call("plan.edit", inp(&kv)).expect_err("refusal");
    assert_eq!(e.id(), "conflicting_options");
    let kv = [("id", s(&id)), ("remove_public", s("yes"))];
    w.call("plan.edit", inp(&kv)).unwrap();
    assert_eq!(view_title(&one_day(&w, FRI_D), 0), "Focus");
}

#[test]
fn the_daily_block_ignores_subjects() {
    let w = w(NOW, true);
    let id = w.task("a", 10, FRI_D);
    w.public(&id, "HR").unwrap();
    let d = one_day(&w, FRI_D);
    assert_eq!(view_title(&d, 0), "Focus — small tasks");
    assert_eq!(text(&list(&d, "blocks")[0], "subject"), "daily");
}

#[test]
fn show_and_list_print_the_subject_only_when_set() {
    let w = w(NOW, true);
    let id = w.task("a", 60, FRI_D);
    let none = w.call("plan.show", inp(&[("id", s(&id))])).unwrap();
    assert!(!matches!(&none, Value::Object(o) if o.contains_key("public")));
    w.public(&id, "HR").unwrap();
    let shown = w.call("plan.show", inp(&[("id", s(&id))])).unwrap();
    assert_eq!(text(&shown, "public"), "HR");
    let l = w.call("plan.list", inp(&[])).unwrap();
    assert_eq!(text(&list(&l, "items")[0], "public"), "HR");
}
