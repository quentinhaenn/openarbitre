//! ST-54 acceptance on the simulated store (story AC-1 to AC-5).

use arbitre_core::*;
use arbitre_inbox::Inbox;

/// 2026-01-15 14:05 UTC.
const NOW: u64 = 1_768_485_900_000;

struct H {
    store: SimStore,
    clock: SimClock,
}

fn h() -> H {
    H {
        store: SimStore::new(DeviceId::from_u128(1)),
        clock: SimClock::new(NOW),
    }
}

fn inp(kv: &[(&str, &str)]) -> Value {
    Value::Object(
        kv.iter()
            .map(|(k, v)| (k.to_string(), Value::Str(v.to_string())))
            .collect(),
    )
}

fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(k),
        _ => panic!("not an object"),
    }
}

fn text(v: &Value, k: &str) -> String {
    match get(v, k) {
        Some(Value::Str(t)) => t.clone(),
        other => panic!("{k}: {other:?}"),
    }
}

fn rows(v: &Value) -> Vec<Value> {
    match get(v, "frictions") {
        Some(Value::List(l)) => l.clone(),
        other => panic!("frictions: {other:?}"),
    }
}

fn ids(v: &Value) -> Vec<String> {
    rows(v).iter().map(|r| text(r, "id")).collect()
}

impl H {
    fn view(&self) -> ModuleStore<'_, SimStore> {
        ModuleStore::new(&self.store, "inbox", Author::CliUser, &self.clock)
    }

    fn call(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        let ctx = Context {
            author: Author::CliUser,
            clock: &self.clock,
            store: self.view(),
            ai: None,
            caller: None,
        };
        ready(Module::<SimStore>::execute(&Inbox, name, input, &ctx))
    }

    fn add(&self, kv: &[(&str, &str)]) -> Value {
        self.clock.advance(1);
        self.call("inbox.add", inp(kv)).expect("add")
    }

    fn list(&self, status: &str) -> Value {
        self.call("inbox.list", inp(&[("status", status)]))
            .expect("list")
    }
}

fn refusal(r: Result<Value, ActionError>) -> String {
    r.expect_err("refusal").id().to_string()
}

#[test]
fn add_returns_the_entry_with_its_context_and_stores_it() {
    let h = h();
    let e = h.add(&[
        ("text", "  Today is slow to open  "),
        ("project", "arbitre"),
        ("screen", "today"),
        ("ref", "ST-59"),
    ]);
    assert_eq!(text(&e, "text"), "Today is slow to open");
    assert_eq!(text(&e, "status"), "new");
    assert_eq!(get(&e, "at"), Some(&Value::Int(NOW as i64 + 1)));
    assert_eq!(
        text(&e, "id"),
        format!("{}-{}", NOW + 1, DeviceId::from_u128(1).hex())
    );
    // Read back through a fresh call: stored, not held by the caller.
    let listed = rows(&h.list("new"));
    assert_eq!(listed, vec![e]);
    assert_eq!(text(&listed[0], "project"), "arbitre");
    assert_eq!(text(&listed[0], "screen"), "today");
    assert_eq!(text(&listed[0], "ref"), "ST-59");
    assert_eq!(get(&listed[0], "screenshot"), None);
}

#[test]
fn a_need_is_kept_as_a_need_and_the_default_is_a_friction() {
    let h = h();
    assert_eq!(text(&h.add(&[("text", "a")]), "kind"), "friction");
    let need = h.add(&[("text", "I need a dark theme"), ("kind", "need")]);
    assert_eq!(text(&need, "kind"), "need");
    let kinds: Vec<String> = rows(&h.list("new"))
        .iter()
        .map(|r| text(r, "kind"))
        .collect();
    assert_eq!(kinds, vec!["friction", "need"]);
}

#[test]
fn whitespace_only_text_is_refused_and_nothing_is_stored() {
    let h = h();
    assert_eq!(
        refusal(h.call("inbox.add", inp(&[("text", "   ")]))),
        "friction_empty"
    );
    assert!(rows(&h.list("all")).is_empty());
}

#[test]
fn a_screenshot_is_kept_as_a_local_path_and_a_url_is_refused() {
    let h = h();
    let e = h.add(&[
        ("text", "layout broken"),
        ("screenshot", "/Users/me/Desktop/shot.png"),
    ]);
    assert_eq!(text(&e, "screenshot"), "/Users/me/Desktop/shot.png");
    let url = inp(&[
        ("text", "layout broken"),
        ("screenshot", "https://example.test/shot.png"),
    ]);
    assert_eq!(refusal(h.call("inbox.add", url)), "screenshot_not_local");
    let file = inp(&[("text", "x"), ("screenshot", "file:///Users/me/shot.png")]);
    assert_eq!(refusal(h.call("inbox.add", file)), "screenshot_not_local");
    assert_eq!(rows(&h.list("all")).len(), 1);
}

#[test]
fn two_frictions_in_the_same_millisecond_get_two_ids() {
    let h = h();
    let a = text(
        &h.call("inbox.add", inp(&[("text", "a")])).expect("a"),
        "id",
    );
    let b = text(
        &h.call("inbox.add", inp(&[("text", "b")])).expect("b"),
        "id",
    );
    assert_ne!(a, b);
    assert_eq!(ids(&h.list("new")), vec![a, b]);
}

#[test]
fn list_is_oldest_first_and_new_by_default() {
    let h = h();
    let a = text(&h.add(&[("text", "first")]), "id");
    let b = text(&h.add(&[("text", "second")]), "id");
    let c = text(&h.add(&[("text", "third")]), "id");
    h.call("inbox.triage", inp(&[("id", &b), ("to", "backlog")]))
        .expect("triage");
    assert_eq!(
        ids(&h.call("inbox.list", inp(&[])).expect("default")),
        vec![a.clone(), c.clone()]
    );
    assert_eq!(ids(&h.list("backlog")), vec![b.clone()]);
    assert_eq!(ids(&h.list("story")), Vec::<String>::new());
    assert_eq!(ids(&h.list("all")), vec![a, b, c]);
}

#[test]
fn story_is_provisional_and_drop_or_done_are_final() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    let tri = |to: &str| h.call("inbox.triage", inp(&[("id", &id), ("to", to)]));
    assert_eq!(text(&tri("story").expect("story"), "status"), "story");
    assert_eq!(text(&rows(&h.list("story"))[0], "id"), id);
    assert_eq!(refusal(tri("story")), "friction_triaged");
    assert_eq!(
        text(&tri("backlog").expect("re-triage"), "status"),
        "backlog"
    );
    assert_eq!(text(&tri("done").expect("done"), "status"), "done");
    assert_eq!(refusal(tri("story")), "friction_triaged");
    assert_eq!(text(&rows(&h.list("done"))[0], "status"), "done");
}

#[test]
fn edit_refines_text_and_links_a_story_until_the_item_is_closed() {
    let h = h();
    let id = text(&h.add(&[("text", "x"), ("ref", "ST-1")]), "id");
    let ed = |kv: &[(&str, &str)]| {
        let mut all = vec![("id", id.as_str())];
        all.extend_from_slice(kv);
        h.call("inbox.edit", inp(&all))
    };
    let out = ed(&[("text", "  sharper  "), ("ref", "ST-90")]).expect("edit");
    assert_eq!(text(&out, "text"), "sharper");
    assert_eq!(text(&out, "ref"), "ST-90");
    let stored = &rows(&h.list("all"))[0];
    assert_eq!(
        (text(stored, "text"), text(stored, "ref")),
        ("sharper".into(), "ST-90".into())
    );
    assert_eq!(refusal(ed(&[("ref", "  ")])), "friction_empty");
    assert_eq!(text(&rows(&h.list("all"))[0], "ref"), "ST-90");
    h.call("inbox.triage", inp(&[("id", &id), ("to", "done")]))
        .expect("done");
    assert_eq!(refusal(ed(&[("text", "late")])), "friction_closed");
    assert_eq!(text(&rows(&h.list("all"))[0], "text"), "sharper");
    assert_eq!(
        refusal(h.call("inbox.edit", inp(&[("id", "nope"), ("ref", "ST-2")]))),
        "friction_unknown"
    );
}

#[test]
fn triage_drop_is_kept_with_status_drop() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    h.call("inbox.triage", inp(&[("id", &id), ("to", "drop")]))
        .expect("triage");
    assert_eq!(text(&rows(&h.list("drop"))[0], "status"), "drop");
}

#[test]
fn triage_of_an_unknown_id_is_refused() {
    let h = h();
    h.add(&[("text", "x")]);
    assert_eq!(
        refusal(h.call("inbox.triage", inp(&[("id", "nope"), ("to", "drop")]))),
        "friction_unknown"
    );
}

#[test]
fn an_unreadable_record_is_skipped_by_list_and_reported_by_revalidate() {
    let h = h();
    let good = text(&h.add(&[("text", "fine")]), "id");
    let bad = vec![(
        "friction".to_string(),
        "bad".to_string(),
        Change::field("text", b"no time"),
    )];
    ready(h.view().apply(&bad)).expect("write");
    let odd = |f: &str, v: &[u8]| {
        (
            "friction".to_string(),
            "odd".to_string(),
            Change::field(f, v),
        )
    };
    ready(
        h.view()
            .apply(&[odd("text", b"x"), odd("at", b"5"), odd("status", b"weird")]),
    )
    .expect("write");
    assert_eq!(ids(&h.list("all")), vec![good]);
    let records = vec![("friction".to_string(), "bad".to_string())];
    let view = h.view();
    let problems =
        ready(Module::<SimStore>::revalidate(&Inbox, &records, &view)).expect("revalidate");
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].id, "friction_unreadable");
    assert_eq!(problems[0].record.id, "bad");
    let odd_ids = vec![("friction".to_string(), "odd".to_string())];
    let odd_problems =
        ready(Module::<SimStore>::revalidate(&Inbox, &odd_ids, &view)).expect("revalidate");
    assert_eq!(odd_problems[0].message, "status is unknown");
    ready(h.view().apply(&[
        (
            "friction".to_string(),
            "k".to_string(),
            Change::field("text", b"x"),
        ),
        (
            "friction".to_string(),
            "k".to_string(),
            Change::field("at", b"5"),
        ),
        (
            "friction".to_string(),
            "k".to_string(),
            Change::field("kind", b"idea"),
        ),
    ]))
    .expect("write");
    let k = vec![("friction".to_string(), "k".to_string())];
    let kp = ready(Module::<SimStore>::revalidate(&Inbox, &k, &view)).expect("revalidate");
    assert_eq!(kp[0].message, "kind is unknown");
    let ok = vec![("friction".to_string(), text(&rows(&h.list("all"))[0], "id"))];
    assert!(
        ready(Module::<SimStore>::revalidate(&Inbox, &ok, &view))
            .expect("revalidate")
            .is_empty()
    );
}

#[test]
fn the_four_actions_are_declared_and_only_the_reads_do_not_mutate() {
    let a = Module::<SimStore>::actions(&Inbox);
    let named: Vec<(&str, bool)> = a.iter().map(|d| (d.name.as_str(), d.mutating)).collect();
    assert_eq!(
        named,
        vec![
            ("inbox.add", true),
            ("inbox.list", false),
            ("inbox.edit", true),
            ("inbox.triage", true)
        ]
    );
}
