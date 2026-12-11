//! ST-15b PR B: `plan.blocks.preview` and `plan.blocks.apply` on the simulated agenda.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use arbitre_core::*;
use arbitre_plan::Plan;
use arbitre_plan::agenda::{Agenda, AgendaError, Block, OwnBlock, SimAgenda};

/// 2026-01-15 (a Thursday) 14:05 UTC.
const NOW: u64 = 1_768_485_900_000;
/// 2026-01-16 (a Friday) 00:00 UTC.
const FRI: i64 = 1_768_521_600_000;
const H: i64 = 3_600_000;
const FRI_D: &str = "2026-01-16";

type Envs = Rc<RefCell<BTreeMap<String, String>>>;

struct W {
    store: SimStore,
    clock: SimClock,
    plan: Plan,
    sim: Rc<SimAgenda>,
    envs: Envs,
}

fn w(connected: bool) -> W {
    let sim = Rc::new(SimAgenda::default());
    let envs = Envs::default();
    let seen = envs.clone();
    let plan = if connected {
        Plan::with_agenda(Box::new(sim.clone()))
    } else {
        Plan::default()
    };
    W {
        store: SimStore::new(DeviceId::from_u128(1)),
        clock: SimClock::new(NOW),
        plan: plan.with_environments(Box::new(move |_| Some(seen.borrow().clone()))),
        sim,
        envs,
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

fn count(v: &Value, k: &str) -> i64 {
    int(field(v, "counts"), k)
}

fn err(r: Result<Value, ActionError>) -> String {
    r.expect_err("refusal").id().to_string()
}

impl W {
    fn run(
        &self,
        author: Author,
        caller: Option<&str>,
        name: &str,
        input: Value,
    ) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let ctx = Context {
            projects: &[],
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "plan", author, &self.clock),
            ai: None,
            principal: match caller.map(String::from) {
                Some(s) => Principal::Agent { session: Some(s) },
                None => match author {
                    Author::UiUser => Principal::Pilot,
                    Author::CliUser => Principal::LocalCli,
                    _ => Principal::Agent { session: None },
                },
            },
        };
        ready(Module::<SimStore>::execute(&self.plan, name, input, &ctx))
    }

    fn window() -> Value {
        inp(&[("from", s(FRI_D)), ("span", Value::Int(1))])
    }

    fn call_as(
        &self,
        author: Author,
        caller: Option<&str>,
        name: &str,
    ) -> Result<Value, ActionError> {
        self.run(author, caller, name, W::window())
    }

    fn preview(&self) -> Value {
        let r = self.call_as(Author::UiUser, None, "plan.blocks.preview");
        r.unwrap()
    }

    fn apply(&self) -> Result<Value, ActionError> {
        self.call_as(Author::UiUser, None, "plan.blocks.apply")
    }

    fn plan_call(&self, name: &str, input: Value) -> Value {
        self.run(Author::CliUser, None, name, input).unwrap()
    }

    /// An item of `minutes` planned on Friday, in `environment` (empty: unknown).
    fn task(&self, title: &str, minutes: i64, environment: &str) -> String {
        let kv = [("title", s(title)), ("minutes", Value::Int(minutes))];
        let id = text(&self.plan_call("plan.add", inp(&kv)), "id");
        let kv = [("id", s(&id)), ("planned", s(FRI_D))];
        self.plan_call("plan.edit", inp(&kv));
        if !environment.is_empty() {
            let mut m = self.envs.borrow_mut();
            m.insert(id.clone(), environment.into());
        }
        id
    }

    fn own(&self) -> Vec<OwnBlock> {
        ready(self.sim.own_blocks(FRI, FRI + 24 * H)).unwrap()
    }

    fn descriptor(&self, name: &str) -> ActionDescriptor {
        let all = Module::<SimStore>::actions(&self.plan);
        all.into_iter().find(|d| d.name == name).unwrap()
    }
}

#[test]
fn a_preview_lists_the_operations_and_writes_nothing() {
    let w = w(true);
    w.task("deep work", 60, "employer");
    w.task("home", 60, "personal");
    let v = w.preview();
    assert_eq!(count(&v, "create"), 2);
    assert_eq!(count(&v, "applied"), 0);
    let ops = list(&v, "operations");
    let mut got: Vec<(String, String, String)> = ops
        .iter()
        .map(|o| (text(o, "op"), text(o, "environment"), text(o, "kind")))
        .collect();
    got.sort();
    let want = |e: &str| ("create".to_string(), e.to_string(), "focusTime".to_string());
    assert_eq!(got, [want("employer"), want("personal")]);
    assert_eq!(text(&ops[0], "result"), "planned");
    assert!(w.own().is_empty());
}

#[test]
fn an_apply_writes_each_block_to_its_environment_and_a_second_one_does_nothing() {
    let w = w(true);
    w.task("deep work", 60, "employer");
    w.task("home", 60, "personal");
    let v = w.apply().unwrap();
    assert_eq!((count(&v, "applied"), count(&v, "skipped")), (2, 0));
    let mut env: Vec<_> = (w.own().into_iter())
        .map(|o| o.environment.unwrap())
        .collect();
    env.sort();
    assert_eq!(env, ["employer", "personal"]);
    let again = w.apply().unwrap();
    let n = |k| count(&again, k);
    assert_eq!((n("create"), n("update"), n("delete")), (0, 0, 0));
    assert_eq!(w.own().len(), 2);
}

#[test]
fn small_items_of_two_environments_give_one_daily_block_each() {
    // ST-146 RG-146-2: one daily block per (date, environment), never a mixed one.
    let w = w(true);
    w.task("a", 10, "employer");
    w.task("b", 10, "personal");
    let v = w.apply().unwrap();
    assert_eq!((count(&v, "unresolved"), count(&v, "applied")), (0, 2));
    let mut got: Vec<(String, String)> = (w.own().into_iter())
        .map(|o| (o.key, o.environment.unwrap()))
        .collect();
    got.sort();
    assert_eq!(
        got,
        [
            (format!("{FRI_D}/daily/employer"), "employer".to_string()),
            (format!("{FRI_D}/daily/personal"), "personal".to_string()),
        ]
    );
}

#[test]
fn an_item_without_environment_is_refused_and_named() {
    let w = w(true);
    w.task("c", 60, "");
    let v = w.apply().unwrap();
    let reason = text(&list(&v, "unresolved")[0], "reason");
    assert_eq!(reason, "unknown_environment");
    assert!(w.own().is_empty());
}

#[test]
fn every_block_key_ends_with_its_environment() {
    let w = w(true);
    w.task("deep work", 60, "employer");
    w.task("home", 60, "personal");
    w.apply().unwrap();
    let own = w.own();
    assert_eq!(own.len(), 2);
    for o in own {
        let env = o.environment.clone().unwrap();
        assert!(o.key.ends_with(&format!("/{env}")), "{o:?}");
        assert!(o.key.starts_with(&format!("{FRI_D}/")), "{o:?}");
    }
}

#[test]
fn an_item_moved_to_the_other_environment_moves_its_block() {
    // ST-146 RG-146-5, CASE-146-1.
    let w = w(true);
    let id = w.task("deep work", 60, "employer");
    w.apply().unwrap();
    w.envs.borrow_mut().insert(id, "personal".into());
    let v = w.apply().unwrap();
    let n = |k| count(&v, k);
    assert_eq!((n("delete"), n("create"), n("update")), (1, 1, 0));
    let own = w.own();
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].environment.as_deref(), Some("personal"));
    assert!(own[0].key.ends_with("/personal"), "{:?}", own[0]);
}

#[test]
fn a_legacy_key_without_environment_is_replaced_once() {
    let w = w(true);
    w.task("a", 10, "employer");
    let legacy = Block {
        key: format!("{FRI_D}/daily"),
        title: "Small tasks".into(),
        start: FRI + 9 * H,
        end: FRI + 9 * H + 30 * 60_000,
        environment: Some("employer".into()),
    };
    ready(w.sim.create(&legacy)).unwrap();
    let v = w.apply().unwrap();
    let n = |k| count(&v, k);
    assert_eq!((n("delete"), n("create")), (1, 1));
    let keys: Vec<String> = w.own().into_iter().map(|o| o.key).collect();
    assert_eq!(keys, [format!("{FRI_D}/daily/employer")]);
    let again = w.apply().unwrap();
    let n = |k| count(&again, k);
    assert_eq!((n("create"), n("update"), n("delete")), (0, 0, 0));
}

#[test]
fn an_unresolved_block_already_on_the_calendar_is_left_alone() {
    let w = w(true);
    w.task("deep work", 60, "employer");
    w.apply().unwrap();
    w.envs.borrow_mut().clear();
    let v = w.preview();
    assert_eq!((count(&v, "unresolved"), count(&v, "delete")), (1, 0));
    assert!(list(&v, "operations").is_empty());
    assert_eq!(w.own().len(), 1);
}

#[test]
fn only_the_pilot_applies() {
    let w = w(true);
    w.task("deep work", 60, "employer");
    for (author, caller) in [
        (Author::Assistant, None),
        (Author::CliUser, Some("sess-1")),
        (Author::CliUser, None),
    ] {
        let r = w.call_as(author, caller, "plan.blocks.apply");
        assert_eq!(err(r), "pilot_only", "{author:?} {caller:?}");
    }
    assert!(w.own().is_empty());
    let d = w.descriptor("plan.blocks.apply");
    assert!(d.pilot_only && d.mutating);
    assert_eq!(
        check_pilot(&d, Author::Assistant).unwrap_err().id(),
        "pilot_only"
    );
    let p = w.descriptor("plan.blocks.preview");
    assert!(!p.pilot_only && !p.mutating);
}

#[test]
fn a_preview_for_a_session_has_counts_and_no_title() {
    let w = w(true);
    w.task("deep work", 60, "employer");
    let v = w.call_as(Author::CliUser, Some("sess-1"), "plan.blocks.preview");
    let v = v.unwrap();
    assert_eq!(count(&v, "create"), 1);
    assert!(!has(&v, "operations") && !has(&v, "unresolved"));
    let v = w.call_as(Author::Assistant, None, "plan.blocks.preview");
    let v = v.unwrap();
    assert!(!has(&v, "operations"));
    assert!(!format!("{v:?}").contains("Focus"));
}

#[test]
fn a_hand_moved_block_and_a_pinned_block_stay_where_they_are() {
    let w = w(true);
    w.task("a", 60, "employer");
    w.apply().unwrap();
    let before = w.own()[0].clone();
    // a new item moved to the top ranks first: without the pin it would take a's slot
    let n = w.task("n", 60, "employer");
    w.plan_call("plan.move", inp(&[("id", s(&n)), ("to", Value::Int(1))]));
    let v = w.preview();
    let ops: Vec<String> = (list(&v, "operations").iter())
        .map(|o| text(o, "op"))
        .collect();
    assert_eq!(ops, ["create"], "the pinned block is not moved");
    w.apply().unwrap();
    let after = w.own().into_iter().find(|o| o.id == before.id).unwrap();
    assert_eq!((after.start, after.end), (before.start, before.end));
    // a hand-moved block is not moved back either
    assert!(
        w.sim
            .touch(&before.id, before.start + 4 * H, before.end + 4 * H)
    );
    let v = w.preview();
    assert_eq!((count(&v, "update"), count(&v, "delete")), (0, 0));
}

#[test]
fn no_bound_account_for_the_environment_writes_nothing() {
    let w = w(true);
    w.task("deep work", 60, "employer");
    w.task("home", 60, "personal");
    w.sim.bind_only(&["personal"]);
    let e = w.apply().expect_err("refusal");
    assert_eq!(e.id(), "calendar_not_ready");
    assert!(e.message().contains("employer"), "{e:?}");
    assert!(w.own().is_empty());
    w.sim.bind_only(&[]);
    assert_eq!(err(w.apply()), "calendar_not_ready");
    let r = w.call_as(Author::UiUser, None, "plan.blocks.preview");
    assert_eq!(err(r), "calendar_not_ready");
}

#[test]
fn no_account_gives_calendar_not_ready() {
    let w = w(false);
    w.task("deep work", 60, "employer");
    assert_eq!(err(w.apply()), "calendar_not_ready");
}

#[test]
fn a_failed_read_writes_nothing_and_returns_the_refusal() {
    let w = w(true);
    w.task("deep work", 60, "employer");
    w.sim.set_failure(Some(AgendaError::Unreachable));
    assert_eq!(err(w.apply()), "agenda_unreachable");
    w.sim.set_failure(None);
    assert!(w.own().is_empty());
}

#[test]
fn unreadable_projects_stop_the_run() {
    let mut w = w(true);
    w.plan = Plan::with_agenda(Box::new(w.sim.clone())).with_environments(Box::new(|_| None));
    w.task("deep work", 60, "");
    assert_eq!(err(w.apply()), "environment_unavailable");
    assert!(w.own().is_empty());
}
#[test]
fn pilot_requires_no_session_and_non_assistant() {
    let w = w(true);
    w.task("deep work", 60, "employer");
    let agent = |s: Option<&str>| Principal::Agent {
        session: s.map(Into::into),
    };
    for (author, principal, sees) in [
        (Author::UiUser, Principal::Pilot, true),
        (Author::CliUser, Principal::LocalCli, true),
        (Author::CliUser, agent(Some("s1")), false),
        (Author::Assistant, agent(None), false),
    ] {
        w.clock.advance(1);
        let ctx = Context {
            projects: &[],
            author,
            clock: &w.clock,
            store: ModuleStore::new(&w.store, "plan", author, &w.clock),
            ai: None,
            principal: principal.clone(),
        };
        let v = ready(Module::<SimStore>::execute(
            &w.plan,
            "plan.blocks.preview",
            W::window(),
            &ctx,
        ))
        .unwrap();
        assert_eq!(has(&v, "operations"), sees, "{principal:?}");
    }
}
