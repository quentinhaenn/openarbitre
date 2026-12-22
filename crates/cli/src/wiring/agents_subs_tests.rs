//! `why` on the deposit and the sub-steps of a request (ST-60, ST-56).

use anvil_core::{Author, LocalBoxFuture, ModuleStore, SimClock, SimForge, SimRepo};

use super::*;
use crate::store::block_on;

struct Fx {
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
    dir: std::path::PathBuf,
}

fn fx(tag: &str) -> Fx {
    let dir = std::env::temp_dir().join(format!("anvil-subs-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Fx {
        store: crate::store::open(&dir.join("s.db")).expect("store"),
        clock: SimClock::new(1_000),
        dir,
    }
}

fn args(kv: &[(&str, &str)], lists: &[(&str, &[&str])]) -> Value {
    let strs = kv.iter().map(|(k, v)| (*k, Value::Str((*v).into())));
    let lists = lists.iter().map(|(k, v)| {
        let items = v.iter().map(|x| Value::Str((*x).into())).collect();
        (*k, Value::List(items))
    });
    object(strs.chain(lists))
}

fn get(v: &Value, k: &str) -> Option<Value> {
    match v {
        Value::Object(o) => o.get(k).cloned(),
        _ => None,
    }
}

fn txt(v: &Value, k: &str) -> String {
    input_text(v, k).unwrap_or_default().to_string()
}

fn rows(v: &Value) -> Vec<(String, bool)> {
    let Some(Value::List(l)) = get(v, "subs") else {
        return Vec::new();
    };
    l.iter()
        .map(|r| (txt(r, "text"), get(r, "done") == Some(Value::Bool(true))))
        .collect()
}

impl Fx {
    fn call(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let repo = SimRepo::default();
        repo.add("/w", "main", "h1");
        repo.set_clean("/w", true);
        let ctx = Context {
            projects: &[],
            author: Author::UiUser,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock),
            ai: None,
            principal: anvil_core::Principal::Pilot,
        };
        let agents = Agents::new(repo, SimForge::default()).with_data(self.dir.clone());
        let run: LocalBoxFuture<'_, _> = agents.execute(name, input, &ctx);
        block_on(run).expect("ready")
    }

    fn deposit(&self, extra: &[(&str, &str)], sub: &[&str]) -> Result<Value, ActionError> {
        let mut kv = vec![
            ("title", "Merge PR 33 of repo X"),
            ("tool", "t"),
            ("repo", "r"),
            ("copy", "/w"),
            ("command", "git push"),
            ("scope", "draft"),
        ];
        kv.extend_from_slice(extra);
        let lists = [("unblocks", &[][..]), ("object", &[][..]), ("sub", sub)];
        self.call("agents.gesture.authorize", args(&kv, &lists))
    }

    fn show(&self, id: &str) -> Value {
        self.call("agents.gesture.show", args(&[("id", id)], &[]))
            .unwrap()
    }

    fn field(&self, id: &str, k: &str) -> String {
        let view = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
        let st = block_on(view.state("gesture", id))
            .unwrap()
            .unwrap()
            .unwrap();
        st.text(k).unwrap_or_default()
    }

    fn put(&self, id: &str, k: &str, v: &str) {
        let view = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
        block_on(view.apply(&record("gesture", id, vec![(k, v.into())])))
            .unwrap()
            .unwrap();
    }

    fn tick(&self, id: &str, index: i64, untick: bool) -> Result<Value, ActionError> {
        let v = [
            ("id", Value::Str(id.into())),
            ("index", Value::Int(index)),
            ("untick", Value::Bool(untick)),
        ];
        self.call(TICK, object(v))
    }

    fn add(&self, id: &str, text: &str) -> Result<Value, ActionError> {
        self.call(SUB_ADD, args(&[("id", id), ("text", text)], &[]))
    }
}

fn refused(r: Result<Value, ActionError>) -> String {
    r.expect_err("a refusal").id().to_string()
}

#[test]
fn why_is_stored_shown_and_not_part_of_the_key() {
    let f = fx("why");
    let first = f
        .deposit(&[("why", "  Needs main merged first ")], &[])
        .unwrap();
    let id = txt(&first, "id");
    assert_eq!(txt(&f.show(&id), "why"), "Needs main merged first");
    let again = f.deposit(&[("why", "another reason")], &[]).unwrap();
    assert_eq!(txt(&again, "result"), "already deposited");
    assert_eq!(txt(&again, "id"), id);
    assert_eq!(txt(&f.show(&id), "why"), "Needs main merged first");
    let none = f.deposit(&[], &[]).unwrap();
    assert_eq!(txt(&none, "id"), id, "same key with and without why");
}

#[test]
fn a_request_without_why_has_no_why_field() {
    let f = fx("nowhy");
    let id = txt(&f.deposit(&[("why", " \t ")], &[]).unwrap(), "id");
    assert!(get(&f.show(&id), "why").is_none());
    assert_eq!(f.field(&id, "why"), "");
}

#[test]
fn why_is_bounded_at_300_characters_and_a_refusal_stores_nothing() {
    let f = fx("why-max");
    let ok = "a".repeat(300);
    let id = txt(&f.deposit(&[("why", &ok)], &[]).unwrap(), "id");
    assert_eq!(txt(&f.show(&id), "why").len(), 300);
    let g = fx("why-over");
    let over = "a".repeat(301);
    assert_eq!(
        refused(g.deposit(&[("why", &over)], &[])),
        "gesture_form_invalid"
    );
    let list = g.call("agents.gesture.list", args(&[], &[])).unwrap();
    assert_eq!(get(&list, "gestures"), Some(Value::List(vec![])));
    let refusals = g.call("agents.refusal.list", args(&[], &[])).unwrap();
    let Some(Value::List(r)) = get(&refusals, "refusals") else {
        panic!("list")
    };
    assert_eq!((r.len(), txt(&r[0], "field")), (1, "why".to_string()));
}

#[test]
fn sub_steps_are_deposited_shown_and_read_by_the_session() {
    let f = fx("deposit");
    let id = txt(
        &f.deposit(&[], &["Open the console", " Paste the key "])
            .unwrap(),
        "id",
    );
    assert_eq!(
        rows(&f.show(&id)),
        [
            ("Open the console".into(), false),
            ("Paste the key".into(), false)
        ]
    );
    let reply = f.call(
        "agents.reply",
        args(&[("gesture", &id), ("tool", "t"), ("copy", "/w")], &[]),
    );
    assert_eq!(rows(&reply.unwrap()).len(), 2);
    let g = fx("none");
    let gid = txt(&g.deposit(&[], &[]).unwrap(), "id");
    assert!(get(&g.show(&gid), "subs").is_none());
}

#[test]
fn deposit_bounds_on_sub_steps() {
    let f = fx("deposit-bounds");
    let twelve = ["s"; 12];
    assert_eq!(
        rows(&f.show(&txt(&f.deposit(&[], &twelve).unwrap(), "id"))).len(),
        12
    );
    let g = fx("deposit-13");
    assert_eq!(refused(g.deposit(&[], &["s"; 13])), "gesture_form_invalid");
    assert_eq!(refused(g.deposit(&[], &[" "])), "gesture_form_invalid");
}

#[test]
fn tick_survives_and_untick_clears() {
    let f = fx("tick");
    let id = txt(&f.deposit(&[], &["a", "b", "c"]).unwrap(), "id");
    let r = f.tick(&id, 1, false).unwrap();
    assert_eq!(
        (get(&r, "ticked"), get(&r, "total")),
        (Some(Value::Int(1)), Some(Value::Int(3)))
    );
    assert_eq!(
        rows(&f.show(&id)),
        [("a".into(), false), ("b".into(), true), ("c".into(), false)]
    );
    f.tick(&id, 1, true).unwrap();
    assert!(rows(&f.show(&id)).iter().all(|(_, d)| !d));
}

#[test]
fn adding_keeps_the_ticks_and_stops_at_twelve() {
    let f = fx("add");
    let id = txt(&f.deposit(&[], &["a"]).unwrap(), "id");
    f.tick(&id, 0, false).unwrap();
    f.add(&id, " b ").unwrap();
    assert_eq!(
        rows(&f.show(&id)),
        [("a".into(), true), ("b".into(), false)]
    );
    for _ in 0..10 {
        f.add(&id, "x").unwrap();
    }
    assert_eq!(refused(f.add(&id, "one too many")), "gesture_form_invalid");
    assert_eq!(rows(&f.show(&id)).len(), 12);
}

#[test]
fn tick_and_add_refuse_bad_input_and_closed_requests() {
    let f = fx("refuse");
    let id = txt(&f.deposit(&[], &["a", "b", "c"]).unwrap(), "id");
    assert_eq!(refused(f.tick(&id, 3, false)), "gesture_form_invalid");
    assert_eq!(
        refused(f.add(&id, &"a".repeat(201))),
        "gesture_form_invalid"
    );
    f.add(&id, &"a".repeat(200)).unwrap();
    assert_eq!(refused(f.tick("g-nope", 0, false)), "gesture_unknown");
    f.call(pilot::DONE, args(&[("id", &id)], &[])).unwrap();
    assert_eq!(refused(f.tick(&id, 0, false)), "gesture_not_authorizable");
    assert_eq!(refused(f.add(&id, "late")), "gesture_not_authorizable");
}

#[test]
fn tick_and_add_never_touch_the_go_nor_modified_at() {
    let f = fx("go");
    let id = txt(&f.deposit(&[], &["a", "b"]).unwrap(), "id");
    let fp = f.field(&id, "fingerprint");
    f.call(
        pilot::GRANT,
        args(&[("id", &id), ("fingerprint", &fp)], &[]),
    )
    .unwrap();
    f.put(
        &id,
        "last_outcome",
        r#"{"at":5,"cause":"exited","code":1,"copy_changed":false,"result":"failure"}"#,
    );
    f.put(&id, "executing", r#"{"pgid":42,"started":900}"#);
    let keys = [
        "executing",
        "last_outcome",
        "authorized",
        "fingerprint",
        "revision",
        "stale",
        "modified_at",
        "key",
    ];
    let before: Vec<String> = keys.iter().map(|k| f.field(&id, k)).collect();
    assert!(
        before[..3].iter().all(|v| !v.is_empty()),
        "a go, a run and an outcome are held"
    );
    let state = txt(&f.show(&id), "state");
    f.tick(&id, 0, false).unwrap();
    f.add(&id, "c").unwrap();
    f.tick(&id, 2, false).unwrap();
    let after: Vec<String> = keys.iter().map(|k| f.field(&id, k)).collect();
    assert_eq!(after, before);
    assert_eq!(txt(&f.show(&id), "state"), state);
}

#[test]
fn a_redeposit_keeps_sub_steps_and_ticks() {
    let f = fx("redeposit");
    let id = txt(&f.deposit(&[], &["a", "b"]).unwrap(), "id");
    f.tick(&id, 0, false).unwrap();
    let again = f.deposit(&[], &["other"]).unwrap();
    assert_eq!(txt(&again, "id"), id);
    assert_eq!(
        rows(&f.show(&id)),
        [("a".into(), true), ("b".into(), false)]
    );
}

#[test]
fn the_new_actions_are_pilot_only_and_the_deposit_gets_two_inputs() {
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&Agents::new(
        SimRepo::default(),
        SimForge::default(),
    ));
    for n in NAMES {
        let a = all.iter().find(|a| a.name == n).expect("registered");
        assert_eq!((a.pilot_only, a.mutating), (true, true), "{n}");
    }
    let deposit = all
        .iter()
        .find(|a| a.name == "agents.gesture.decide")
        .unwrap();
    let Schema::Object(props) = &deposit.input else {
        panic!("object")
    };
    let why = props.iter().find(|p| p.name == "why").expect("why");
    assert!(!why.required, "why is optional");
    // a repeatable flag, encoded like `object` and `step`: the CLI and the MCP default it to empty
    let sub = props.iter().find(|p| p.name == "sub").expect("sub");
    assert!(matches!(sub.schema, Schema::List(_)));
}
