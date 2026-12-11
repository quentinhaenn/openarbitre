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
            projects: &[],
            author: Author::CliUser,
            clock: &self.clock,
            store: self.view(),
            ai: None,
            principal: Principal::LocalCli,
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
fn the_actions_are_declared_and_only_the_gestures_are_pilot_only() {
    let a = Module::<SimStore>::actions(&Inbox);
    let named: Vec<(&str, bool, bool)> = a
        .iter()
        .map(|d| (d.name.as_str(), d.mutating, d.pilot_only))
        .collect();
    assert_eq!(
        named,
        vec![
            ("inbox.add", true, false),
            ("inbox.list", false, false),
            ("inbox.edit", true, true),
            ("inbox.triage", true, true),
            ("inbox.propose", true, false),
            ("inbox.accept", true, true),
            ("inbox.dismiss", true, true),
            ("inbox.delete", true, true),
        ]
    );
}

fn num(v: &Value, k: &str) -> i64 {
    match get(v, k) {
        Some(Value::Int(n)) => *n,
        other => panic!("{k}: {other:?}"),
    }
}

fn names(v: &Value, k: &str) -> Vec<String> {
    match get(v, k) {
        Some(Value::List(l)) => l
            .iter()
            .map(|x| match x {
                Value::Str(s) => s.clone(),
                Value::Object(_) => format!("{}:{}", text(x, "id"), text(x, "why")),
                other => panic!("{other:?}"),
            })
            .collect(),
        other => panic!("{k}: {other:?}"),
    }
}

fn items(h: &H, pairs: &[(&str, i64)]) -> Value {
    let _ = h;
    let ids = pairs
        .iter()
        .map(|(i, _)| Value::Str(i.to_string()))
        .collect();
    let at = pairs.iter().map(|(_, a)| Value::Int(*a)).collect();
    Value::Object(
        [
            ("ids".to_string(), Value::List(ids)),
            ("stamps".to_string(), Value::List(at)),
        ]
        .into(),
    )
}

fn id_list(ids: &[&str]) -> Value {
    let l = ids.iter().map(|i| Value::Str(i.to_string())).collect();
    Value::Object([("ids".to_string(), Value::List(l))].into())
}

#[test]
fn propose_stores_the_proposal_and_never_the_status_text_or_ref() {
    let h = h();
    let id = text(&h.add(&[("text", "slow search"), ("ref", "ST-1")]), "id");
    let out = h
        .call(
            "inbox.propose",
            inp(&[
                ("id", &id),
                ("to", "backlog"),
                ("text", "  Search is slow\u{7} "),
                ("ref", "grp-1"),
            ]),
        )
        .expect("propose");
    assert_eq!(text(&out, "proposal_to"), "backlog");
    assert_eq!(text(&out, "proposal_text"), "Search is slow");
    assert_eq!(text(&out, "proposal_ref"), "grp-1");
    assert_eq!(text(&out, "proposal_by"), "pilot");
    assert_eq!(num(&out, "proposal_at"), NOW as i64 + 1);
    let row = &rows(&h.list("new"))[0];
    assert_eq!(*row, out);
    assert_eq!(text(row, "status"), "new");
    assert_eq!(text(row, "text"), "slow search");
    assert_eq!(text(row, "ref"), "ST-1");
}

#[test]
fn propose_refuses_bad_input_and_non_new_items_and_writes_nothing() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    let p = |kv: &[(&str, &str)]| {
        let mut all = vec![("id", id.as_str())];
        all.extend_from_slice(kv);
        refusal(h.call("inbox.propose", inp(&all)))
    };
    assert_eq!(p(&[("to", "story"), ("text", "   ")]), "proposal_invalid");
    assert_eq!(p(&[]), "proposal_invalid");
    assert_eq!(p(&[("text", &"a".repeat(501))]), "proposal_invalid");
    assert_eq!(p(&[("ref", &"a".repeat(201))]), "proposal_invalid");
    assert_eq!(p(&[("to", "done")]), "proposal_invalid");
    assert_eq!(
        refusal(h.call("inbox.propose", inp(&[("id", "nope"), ("to", "drop")]))),
        "friction_unknown"
    );
    assert_eq!(get(&rows(&h.list("new"))[0], "proposal_to"), None);
    h.call("inbox.triage", inp(&[("id", &id), ("to", "drop")]))
        .expect("drop");
    assert_eq!(p(&[("to", "story")]), "friction_triaged");
    assert_eq!(get(&rows(&h.list("drop"))[0], "proposal_to"), None);
}

#[test]
fn a_second_proposal_replaces_given_fields_keeps_the_others_and_moves_the_stamp() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    let first = h
        .call(
            "inbox.propose",
            inp(&[("id", &id), ("to", "story"), ("ref", "g")]),
        )
        .expect("first");
    let second = h
        .call("inbox.propose", inp(&[("id", &id), ("to", "drop")]))
        .expect("second");
    assert_eq!(text(&second, "proposal_to"), "drop");
    assert_eq!(text(&second, "proposal_ref"), "g");
    assert_eq!(num(&second, "proposal_at"), num(&first, "proposal_at") + 1);
}

#[test]
fn accept_applies_text_ref_and_target_and_clears_the_proposal() {
    let h = h();
    let x = text(&h.add(&[("text", "x")]), "id");
    let y = text(&h.add(&[("text", "y")]), "id");
    let z = text(&h.add(&[("text", "z")]), "id");
    let px = h
        .call(
            "inbox.propose",
            inp(&[
                ("id", &x),
                ("to", "backlog"),
                ("text", "X refined"),
                ("ref", "g"),
            ]),
        )
        .expect("px");
    let py = h
        .call("inbox.propose", inp(&[("id", &y), ("to", "drop")]))
        .expect("py");
    let out = h
        .call(
            "inbox.accept",
            items(
                &h,
                &[
                    (&x, num(&px, "proposal_at")),
                    (&y, num(&py, "proposal_at")),
                    (&z, 1),
                ],
            ),
        )
        .expect("accept");
    assert_eq!(names(&out, "accepted"), vec![x.clone(), y.clone()]);
    assert_eq!(names(&out, "skipped"), vec![format!("{z}:proposal_none")]);
    let row = rows(&h.list("backlog"))
        .into_iter()
        .find(|r| text(r, "id") == x)
        .unwrap();
    assert_eq!(text(&row, "status"), "backlog");
    assert_eq!(text(&row, "text"), "X refined");
    assert_eq!(text(&row, "ref"), "g");
    for k in [
        "proposal_to",
        "proposal_text",
        "proposal_ref",
        "proposal_by",
        "proposal_at",
    ] {
        assert_eq!(get(&row, k), None, "{k}");
    }
    let again = h
        .call("inbox.accept", items(&h, &[(&x, num(&px, "proposal_at"))]))
        .expect("again");
    assert_eq!(
        names(&again, "skipped"),
        vec![format!("{x}:friction_triaged")]
    );
    assert_eq!(
        refusal(h.call("inbox.accept", items(&h, &[]))),
        "proposal_invalid"
    );
}

// ST-145 RG-145-4: accept applies the proposed target as the status, like inbox.triage.
fn accept_one(h: &H, id: &str, to: Option<&str>) -> Value {
    let mut kv = vec![("id", id)];
    if let Some(to) = to {
        kv.push(("to", to));
    }
    let p = h.call("inbox.propose", inp(&kv)).expect("propose");
    h.call("inbox.accept", items(h, &[(id, num(&p, "proposal_at"))]))
        .expect("accept")
}

fn status_of(h: &H, list: &str, id: &str) -> Option<String> {
    rows(&h.list(list))
        .into_iter()
        .find(|r| text(r, "id") == id)
        .map(|r| text(&r, "status"))
}

#[test]
fn accept_sets_status_story() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    accept_one(&h, &id, Some("story"));
    assert_eq!(status_of(&h, "story", &id).as_deref(), Some("story"));
    assert_eq!(status_of(&h, "new", &id), None);
}

#[test]
fn accept_drop_closes_the_item() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    accept_one(&h, &id, Some("drop"));
    assert_eq!(status_of(&h, "drop", &id).as_deref(), Some("drop"));
    assert_eq!(status_of(&h, "new", &id), None);
}

#[test]
fn accept_without_target_keeps_new() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    let p = h
        .call("inbox.propose", inp(&[("id", &id), ("text", "refined")]))
        .expect("propose");
    h.call("inbox.accept", items(&h, &[(&id, num(&p, "proposal_at"))]))
        .expect("accept");
    assert_eq!(status_of(&h, "new", &id).as_deref(), Some("new"));
}

#[test]
fn accept_with_a_stale_stamp_skips_the_item_and_writes_nothing() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    let first = h
        .call("inbox.propose", inp(&[("id", &id), ("text", "one")]))
        .expect("first");
    h.call("inbox.propose", inp(&[("id", &id), ("text", "two")]))
        .expect("second");
    let out = h
        .call(
            "inbox.accept",
            items(&h, &[(&id, num(&first, "proposal_at"))]),
        )
        .expect("accept");
    assert_eq!(names(&out, "accepted"), Vec::<String>::new());
    assert_eq!(
        names(&out, "skipped"),
        vec![format!("{id}:proposal_changed")]
    );
    let row = &rows(&h.list("new"))[0];
    assert_eq!(text(row, "text"), "x");
    assert_eq!(text(row, "proposal_text"), "two");
}

#[test]
fn accept_skips_an_item_that_was_triaged_or_is_unknown() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    let p = h
        .call("inbox.propose", inp(&[("id", &id), ("to", "story")]))
        .expect("p");
    h.call("inbox.triage", inp(&[("id", &id), ("to", "story")]))
        .expect("triage");
    let out = h
        .call(
            "inbox.accept",
            items(&h, &[(&id, num(&p, "proposal_at")), ("nope", 1)]),
        )
        .expect("accept");
    assert_eq!(
        names(&out, "skipped"),
        vec![
            format!("{id}:friction_triaged"),
            "nope:friction_unknown".to_string()
        ]
    );
}

#[test]
fn dismiss_clears_the_proposal_only_and_skips_what_has_none() {
    let h = h();
    let a = text(&h.add(&[("text", "a")]), "id");
    let b = text(&h.add(&[("text", "b")]), "id");
    h.call(
        "inbox.propose",
        inp(&[("id", &a), ("to", "drop"), ("text", "sharp")]),
    )
    .expect("p");
    let out = h
        .call("inbox.dismiss", id_list(&[&a, &b, "nope"]))
        .expect("dismiss");
    assert_eq!(names(&out, "dismissed"), vec![a.clone()]);
    assert_eq!(
        names(&out, "skipped"),
        vec![
            format!("{b}:proposal_none"),
            "nope:friction_unknown".to_string()
        ]
    );
    let row = &rows(&h.list("new"))[0];
    assert_eq!(
        (text(row, "status"), text(row, "text")),
        ("new".into(), "a".into())
    );
    assert_eq!(get(row, "proposal_to"), None);
    assert_eq!(
        refusal(h.call("inbox.dismiss", id_list(&[]))),
        "proposal_invalid"
    );
}

#[test]
fn delete_removes_items_of_any_status_and_a_second_delete_is_skipped() {
    let h = h();
    let a = text(&h.add(&[("text", "a")]), "id");
    let b = text(&h.add(&[("text", "b")]), "id");
    let c = text(&h.add(&[("text", "c")]), "id");
    h.call("inbox.triage", inp(&[("id", &b), ("to", "done")]))
        .expect("done");
    let out = h
        .call("inbox.delete", id_list(&[&a, &b, &a, "nope"]))
        .expect("delete");
    assert_eq!(names(&out, "deleted"), vec![a.clone(), b.clone()]);
    assert_eq!(
        names(&out, "skipped"),
        vec![
            format!("{a}:friction_unknown"),
            "nope:friction_unknown".to_string()
        ]
    );
    assert_eq!(ids(&h.list("all")), vec![c]);
    assert_eq!(
        refusal(h.call("inbox.delete", id_list(&[]))),
        "proposal_invalid"
    );
}

#[test]
fn the_proposer_is_the_caller_when_a_session_proposes() {
    let h = h();
    let id = text(&h.add(&[("text", "x")]), "id");
    let ctx = Context {
        projects: &[],
        author: Author::Assistant,
        clock: &h.clock,
        store: ModuleStore::new(&h.store, "inbox", Author::Assistant, &h.clock),
        ai: None,
        principal: Principal::Agent {
            session: Some("s-abc".into()),
        },
    };
    let out = ready(Module::<SimStore>::execute(
        &Inbox,
        "inbox.propose",
        inp(&[("id", &id), ("to", "drop")]),
        &ctx,
    ))
    .expect("propose");
    assert_eq!(text(&out, "proposal_by"), "s-abc");
}
#[test]
fn by_is_pilot_or_session() {
    for (principal, want) in [
        (Principal::Pilot, "pilot"),
        (Principal::LocalCli, "pilot"),
        (Principal::Agent { session: None }, "pilot"),
        (
            Principal::Agent {
                session: Some("s1".into()),
            },
            "s1",
        ),
    ] {
        let h = h();
        let id = text(&h.add(&[("text", "x")]), "id");
        let ctx = Context {
            projects: &[],
            author: Author::Assistant,
            clock: &h.clock,
            store: ModuleStore::new(&h.store, "inbox", Author::Assistant, &h.clock),
            ai: None,
            principal: principal.clone(),
        };
        let out = ready(Module::<SimStore>::execute(
            &Inbox,
            "inbox.propose",
            inp(&[("id", &id), ("to", "drop")]),
            &ctx,
        ))
        .expect("propose");
        assert_eq!(text(&out, "proposal_by"), want, "{principal:?}");
    }
}
