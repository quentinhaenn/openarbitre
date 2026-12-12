//! ST-180: the calendar snapshot around the plan module (`.ctdd/stories/ST-180/01_story.md`).

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use arbitre_core::{
    Author, Context, LocalBoxFuture, Module, ModuleStore, Principal, SimClock, Value, ready,
};
use arbitre_plan::Plan;
use arbitre_plan::agenda::{
    Agenda, AgendaError, Block, Event, OwnBlock, Patch, Response, SimAgenda,
};
use arbitre_plan::calsnap;
use arbitre_sqlite::SqliteStore;

use super::*;
use crate::modules::snapshot;

/// 2026-01-15 (a Thursday) 00:00 UTC and 14:05 UTC.
const D0: i64 = 1_768_435_200_000;
const NOW: u64 = 1_768_485_900_000;
const H: i64 = 3_600_000;
const DAY: i64 = 24 * H;
const ACCOUNT: &str = "employer:a@x.com:primary";

fn ev(id: &str, from_h: i64, to_h: i64, environment: Option<&str>) -> Event {
    Event {
        id: id.into(),
        start: D0 + from_h * H,
        end: D0 + to_h * H,
        all_day: false,
        response: Response::Accepted,
        free: false,
        own: false,
        title: format!("title {id}"),
        environment: environment.map(Into::into),
    }
}

/// The live calendar double: counts every call that would reach Google.
struct Fake {
    sim: SimAgenda,
    live: RefCell<Vec<Event>>,
    events_calls: Cell<u32>,
    own_calls: Cell<u32>,
    last_window: Cell<Option<(i64, i64)>>,
    fail: Cell<bool>,
    /// Live reads from this call number on fail; 0 never.
    fail_from: Cell<u32>,
    connected: Cell<bool>,
}

impl Agenda for Fake {
    fn connected(&self) -> bool {
        self.connected.get()
    }
    fn snapshotted(&self) -> bool {
        true
    }
    fn account(&self) -> String {
        ACCOUNT.into()
    }
    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        self.events_calls.set(self.events_calls.get() + 1);
        self.last_window.set(Some((from, to)));
        let from_n = self.fail_from.get();
        let late = from_n > 0 && self.events_calls.get() >= from_n;
        let out = if self.fail.get() || late {
            Err(AgendaError::Unreachable)
        } else {
            Ok(self.live.borrow().clone())
        };
        Box::pin(async move { out })
    }
    fn own_blocks(
        &self,
        from: i64,
        to: i64,
    ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>> {
        self.own_calls.set(self.own_calls.get() + 1);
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

struct Fx {
    store: SqliteStore,
    clock: SimClock,
    fake: Rc<Fake>,
    module: PlanCalendar,
}

fn dir(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "arbitre-calsnap-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("temp dir");
    d
}

fn fx(tag: &str, live: Vec<Event>) -> Fx {
    let fake = Rc::new(Fake {
        sim: SimAgenda::default(),
        live: RefCell::new(live),
        events_calls: Cell::new(0),
        own_calls: Cell::new(0),
        last_window: Cell::new(None),
        fail: Cell::new(false),
        fail_from: Cell::new(0),
        connected: Cell::new(true),
    });
    let shared: Rc<dyn Agenda> = fake.clone();
    let plan = Plan::with_agenda(Box::new(shared.clone()))
        .with_environments(Box::new(|_| Some(Default::default())));
    let flights: &'static Flights = Box::leak(Box::new(Flights::new()));
    Fx {
        store: crate::store::open(&dir(tag).join("s.db")).expect("store"),
        clock: SimClock::new(NOW),
        module: PlanCalendar::new(plan, Some(shared)).with_flights(flights),
        fake,
    }
}

fn inp(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

fn field(v: &Value, k: &str) -> Value {
    let Value::Object(o) = v else {
        panic!("not an object: {v:?}")
    };
    o.get(k)
        .unwrap_or_else(|| panic!("no {k} in {v:?}"))
        .clone()
}

impl Fx {
    fn call_as(&self, author: Author, name: &str, input: Value) -> Result<Value, ActionError> {
        let principal = if author == Author::UiUser {
            Principal::Pilot
        } else {
            Principal::LocalCli
        };
        let ctx = Context {
            projects: &[],
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "plan", author, &self.clock),
            ai: None,
            principal,
        };
        ready(Module::<SqliteStore>::execute(
            &self.module,
            name,
            input,
            &ctx,
        ))
    }

    fn call(&self, name: &str, input: Value) -> Value {
        self.call_as(Author::CliUser, name, input).expect(name)
    }

    fn refresh(&self, kv: &[(&str, Value)]) -> Value {
        self.call(REFRESH, inp(kv))
    }

    fn stored(&self) -> Option<snapshot::Snapshot> {
        let view = ModuleStore::new(&self.store, "plan", Author::System, &self.clock);
        snapshot::read(&view, calsnap::KEY, ACCOUNT).expect("read")
    }

    fn events_stored(&self) -> Vec<Event> {
        calsnap::decode(&self.stored().expect("a snapshot").body).expect("a body")
    }
}

#[test]
fn a_refresh_writes_one_merged_record_for_both_environments() {
    let both = ev("both", 9, 10, None);
    let f = fx(
        "merge",
        vec![ev("e", 9, 12, Some("employer")), both.clone()],
    );
    let r = f.refresh(&[]);
    assert_eq!(field(&r, "ran"), Value::Bool(true));
    assert_eq!(field(&r, "revision"), Value::Int(1));
    assert_eq!(field(&r, "status"), Value::Str("ok".into()));
    let got = f.events_stored();
    assert_eq!(got.len(), 2);
    assert_eq!(got[1], both, "an event of neither environment stays so");
    assert_eq!(got[0].environment.as_deref(), Some("employer"));
    let records = ready(f.store_records()).expect("records");
    assert_eq!(records, 1, "one record in the snapshot category");
    assert_eq!(
        f.fake.last_window.get(),
        Some((D0 - DAY, D0 + 15 * DAY)),
        "yesterday to 14 days on"
    );
}

impl Fx {
    async fn store_records(&self) -> Result<usize, arbitre_core::StoreError> {
        let view = ModuleStore::new(&self.store, "plan", Author::System, &self.clock);
        Ok(view.records(calsnap::CATEGORY).await?.len())
    }
}

#[test]
fn a_refresh_under_the_max_age_skips_and_force_or_age_runs_it() {
    let f = fx("age", vec![ev("a", 9, 10, None)]);
    let max = [("max_age", Value::Int(60_000))];
    f.refresh(&max);
    let r = f.refresh(&max);
    assert_eq!(field(&r, "ran"), Value::Bool(false));
    assert_eq!(f.fake.events_calls.get(), 1);
    let r = f.refresh(&[("force", Value::Str("yes".into())), max[0].clone()]);
    assert_eq!(field(&r, "ran"), Value::Bool(true));
    assert_eq!(f.fake.events_calls.get(), 2);
    f.clock.advance(60_001);
    f.refresh(&max);
    assert_eq!(f.fake.events_calls.get(), 3);
    f.refresh(&[]);
    assert_eq!(f.fake.events_calls.get(), 3, "the default max age is 120 s");
}

#[test]
fn a_failed_refresh_keeps_the_old_events_and_says_so() {
    let f = fx("fail", vec![ev("a", 9, 10, None)]);
    f.refresh(&[]);
    let before = f.stored().expect("snapshot");
    f.fake.fail.set(true);
    let r = f.refresh(&[("force", Value::Str("yes".into()))]);
    let Value::Str(status) = field(&r, "status") else {
        panic!()
    };
    assert!(status.starts_with("failed:"), "{status}");
    let after = f.stored().expect("snapshot");
    assert_eq!((&after.body, after.version), (&before.body, before.version));
    assert_eq!(after.fetched_at, before.fetched_at);
    assert!(after.status.starts_with("failed:"));
    assert_eq!(f.events_stored().len(), 1);
}

#[test]
fn the_body_holds_only_event_fields_and_never_a_credential() {
    let f = fx("body", vec![ev("a", 9, 10, Some("employer"))]);
    f.refresh(&[]);
    let body = f.stored().expect("snapshot").body;
    let Some(Value::List(rows)) = arbitre_core::decode(&body) else {
        panic!("a list: {body}")
    };
    let allowed = [
        "id",
        "start",
        "end",
        "all_day",
        "response",
        "free",
        "own",
        "title",
        "environment",
    ];
    let Value::Object(o) = &rows[0] else { panic!() };
    assert!(o.keys().all(|k| allowed.contains(&k.as_str())), "{o:?}");
    assert_eq!(o.get("id"), Some(&Value::Str("a".into())));
    // an event whose text carries a token is not stored
    let f = fx("leak", vec![ev("a", 9, 10, None)]);
    f.fake.live.borrow_mut()[0].title = "see ghp_abc123 and Bearer xyz".into();
    let r = f.refresh(&[]);
    let Value::Str(status) = field(&r, "status") else {
        panic!()
    };
    assert!(status.starts_with("failed:"), "{status}");
    assert!(!status.contains("ghp_abc123"));
    assert!(f.stored().is_none_or(|s| !s.body.contains("ghp_")));
}

#[test]
fn the_version_reads_the_store_and_never_the_calendar() {
    let f = fx("version", vec![ev("a", 9, 10, None)]);
    let v = f.call(VERSION, inp(&[]));
    assert_eq!(field(&v, "revision"), Value::Int(0));
    assert_eq!(field(&v, "fetched_at"), Value::Int(0));
    assert_eq!(field(&v, "status"), Value::Str("never".into()));
    assert_eq!(field(&v, "agenda"), Value::Str("empty".into()));
    f.refresh(&[]);
    let v = f.call(VERSION, inp(&[]));
    assert_eq!(field(&v, "revision"), Value::Int(1));
    assert_eq!(field(&v, "fetched_at"), Value::Int(NOW as i64));
    assert_eq!(field(&v, "status"), Value::Str("ok".into()));
    assert_eq!(field(&v, "agenda"), Value::Str("read".into()));
    assert_eq!(f.fake.events_calls.get(), 1, "only the refresh fetched");
    f.fake.live.borrow_mut().push(ev("b", 11, 12, None));
    f.refresh(&[("force", Value::Str("yes".into()))]);
    let v = f.call(VERSION, inp(&[]));
    assert_eq!(
        field(&v, "revision"),
        Value::Int(2),
        "rises when events change"
    );
}

#[test]
fn an_agenda_without_an_account_is_none_and_nothing_is_fetched() {
    let f = fx("none", vec![ev("a", 9, 10, None)]);
    f.fake.connected.set(false);
    let r = f.refresh(&[]);
    assert_eq!(field(&r, "ran"), Value::Bool(false));
    assert_eq!(field(&r, "status"), Value::Str("none".into()));
    assert_eq!(f.fake.events_calls.get(), 0);
    let v = f.call(VERSION, inp(&[]));
    assert_eq!(field(&v, "agenda"), Value::Str("none".into()));
}

#[test]
fn applying_blocks_refreshes_the_calendar_before_answering() {
    let f = fx("apply", vec![ev("a", 9, 10, None)]);
    let window = inp(&[
        ("from", Value::Str("2026-01-16".into())),
        ("span", Value::Int(1)),
    ]);
    assert!(f.stored().is_none());
    let r = f.call_as(Author::UiUser, "plan.blocks.apply", window);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(
        f.fake.events_calls.get(),
        2,
        "the apply reads live to draw, then refreshes"
    );
    assert_eq!(f.events_stored().len(), 1, "the answer is already readable");
    assert_eq!(f.stored().expect("snapshot").status, "ok");
}

#[test]
fn applying_blocks_still_answers_when_the_refresh_fails() {
    let f = fx("apply-fail", vec![]);
    f.fake.fail_from.set(2);
    let window = inp(&[
        ("from", Value::Str("2026-01-16".into())),
        ("span", Value::Int(1)),
    ]);
    let r = f.call_as(Author::UiUser, "plan.blocks.apply", window);
    assert!(r.is_ok(), "{r:?}");
    assert!(f.stored().expect("snapshot").status.starts_with("failed:"));
}

#[test]
fn a_preview_still_reads_the_live_calendar_and_writes_no_snapshot() {
    let f = fx("preview", vec![ev("a", 9, 10, None)]);
    let window = inp(&[
        ("from", Value::Str("2026-01-16".into())),
        ("span", Value::Int(1)),
    ]);
    let r = f.call_as(Author::CliUser, "plan.blocks.preview", window);
    assert!(r.is_ok(), "{r:?}");
    assert!(f.fake.own_calls.get() >= 1, "own blocks are read live");
    assert_eq!(
        f.fake.events_calls.get(),
        1,
        "the capacity too: it must match the apply"
    );
    assert!(f.stored().is_none(), "a preview writes nothing");
}

#[test]
fn the_catalogue_lists_the_two_actions_beside_the_plan_ones() {
    let f = fx("catalogue", vec![]);
    let names: Vec<String> = Module::<SqliteStore>::actions(&f.module)
        .into_iter()
        .map(|a| a.name)
        .collect();
    assert!(names.contains(&REFRESH.to_string()));
    assert!(names.contains(&VERSION.to_string()));
    assert!(names.contains(&"plan.day.timeline".to_string()));
}

#[test]
fn forget_drops_the_snapshot() {
    let f = fx("forget", vec![ev("a", 9, 10, None)]);
    f.refresh(&[]);
    let modules = Vec::new();
    let env = Env {
        store: &f.store,
        clock: &f.clock,
        author: Author::UiUser,
        modules: &modules,
        principal: Principal::Pilot,
    };
    forget(&env).expect("forgotten");
    assert!(f.stored().is_none());
    let v = f.call(VERSION, inp(&[]));
    assert_eq!(field(&v, "status"), Value::Str("never".into()));
}

#[test]
fn the_max_age_comes_from_the_pilot_settings_for_this_action_only() {
    let f = fx("setting", vec![]);
    let read = |name: &str| match with_max_age(name, inp(&[]), &f.store) {
        Value::Object(o) => o.get("max_age").cloned(),
        _ => None,
    };
    assert_eq!(read(REFRESH), Some(Value::Int(120_000)), "the default");
    assert_eq!(read("plan.day"), None, "another action is left alone");
    let view = ModuleStore::new(&f.store, "arbitre", Author::System, &f.clock);
    let set = (
        "settings".to_string(),
        "pilot".to_string(),
        arbitre_core::Change::field("snapshot.max_age", b"30"),
    );
    ready(view.apply(&[set])).expect("written");
    assert_eq!(read(REFRESH), Some(Value::Int(30_000)));
}
