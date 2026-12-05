//! ST-05 rules on the simulated store (specs RG-ST05-1 to 7, G.2; case matrices US-1 to US-7).

use arbitre_core::*;
use arbitre_plan::*;

/// 2026-01-15 14:05 UTC.
const NOW: u64 = 1_768_485_900_000;
const TODAY: &str = "2026-01-15";

type Records = Vec<(String, RecordState)>;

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

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn inp(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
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

fn keys(v: &Value) -> Vec<&str> {
    match v {
        Value::Object(o) => o.keys().map(String::as_str).collect(),
        _ => panic!("not an object"),
    }
}

fn items_of(v: &Value) -> Vec<Value> {
    match get(v, "items") {
        Some(Value::List(l)) => l.clone(),
        other => panic!("items: {other:?}"),
    }
}

fn err<T: std::fmt::Debug>(r: Result<T, ActionError>) -> String {
    r.expect_err("refusal").id().to_string()
}

impl H {
    fn view(&self, module: &'static str) -> ModuleStore<'_, SimStore> {
        ModuleStore::new(&self.store, module, Author::CliUser, &self.clock)
    }

    fn call(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let ctx = Context {
            author: Author::CliUser,
            clock: &self.clock,
            store: self.view("plan"),
            ai: None,
            caller: None,
        };
        ready(Module::<SimStore>::execute(&Plan, name, input, &ctx))
    }

    fn add(&self, kv: &[(&str, Value)]) -> Value {
        self.call("plan.add", inp(kv)).expect("add")
    }

    fn gesture(&self, title: &str) -> String {
        text(
            &self.add(&[("title", s(title)), ("type", s("gesture"))]),
            "id",
        )
    }

    /// An item of module `agents` (kind `kind`), no extension record.
    fn agents(&self, kind: ItemType) -> String {
        self.clock.advance(1);
        let op = ItemOp::Create {
            id: None,
            kind,
            title: "from agents".into(),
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

    fn id_only(&self, name: &str, id: &str) -> Result<Value, ActionError> {
        self.call(name, inp(&[("id", s(id))]))
    }

    fn edit(&self, id: &str, kv: &[(&str, Value)]) -> Result<Value, ActionError> {
        let mut all = vec![("id", s(id))];
        all.extend(kv.iter().cloned());
        self.call("plan.edit", inp(&all))
    }

    fn list(&self, status: Option<&str>) -> Vec<Value> {
        let input = status.map_or(inp(&[]), |t| inp(&[("status", s(t))]));
        items_of(&self.call("plan.list", input).expect("list"))
    }

    /// Everything stored by the item layout and the extension, to compare before and after.
    fn snapshot(&self) -> (Records, Records) {
        let rec = |m| ready(self.view(m).records("item")).expect("records");
        (rec("plan"), rec("arbitre"))
    }

    fn ext_fields(&self, id: &str) -> Vec<(String, String)> {
        let st = ready(self.view("plan").state("item", id)).expect("state");
        st.map(|st| {
            st.fields
                .keys()
                .map(|f| (f.0.clone(), st.text(&f.0).expect("text")))
                .collect()
        })
        .unwrap_or_default()
    }
}

// US-1

#[test]
fn add_gesture_has_defaults_and_only_true_keys() {
    let h = h();
    let v = h.add(&[("title", s("send it")), ("type", s("gesture"))]);
    assert_eq!(
        keys(&v),
        [
            "creator",
            "duration",
            "duration_origin",
            "id",
            "priority",
            "title",
            "type"
        ]
    );
    assert_eq!(text(&v, "creator"), "plan");
    assert_eq!(get(&v, "duration"), Some(&Value::Int(30)));
    assert_eq!(text(&v, "duration_origin"), "proposed");
    assert_eq!(text(&v, "priority"), "normal");
    assert_eq!(text(&v, "type"), "gesture");
}

#[test]
fn add_writes_the_four_extension_fields() {
    let h = h();
    let id = h.gesture("t");
    assert_eq!(
        h.ext_fields(&id),
        [
            ("duration".into(), "30".into()),
            ("duration_origin".into(), "\"proposed\"".into()),
            ("priority".into(), "1".into()),
            ("urgent".into(), "false".into()),
        ]
    );
}

#[test]
fn proposed_duration_per_type() {
    let h = h();
    let d = h.add(&[("title", s("t")), ("type", s("decision"))]);
    assert_eq!(get(&d, "duration"), Some(&Value::Int(15)));
    assert_eq!(text(&d, "type"), "decision");
    let c = h.add(&[
        ("title", s("t")),
        ("type", s("commitment")),
        ("due", s("2026-01-20")),
    ]);
    assert_eq!(get(&c, "duration"), Some(&Value::Int(60)));
    assert_eq!(text(&c, "due"), "2026-01-20");
    assert_eq!(text(&c, "type"), "commitment");
}

#[test]
fn given_minutes_are_fixed_and_shown_as_you() {
    let h = h();
    let v = h.add(&[
        ("title", s("t")),
        ("type", s("gesture")),
        ("minutes", Value::Int(90)),
        ("priority", s("high")),
        ("urgent", s("yes")),
    ]);
    assert_eq!(get(&v, "duration"), Some(&Value::Int(90)));
    assert_eq!(text(&v, "duration_origin"), "you");
    assert_eq!(text(&v, "priority"), "high");
    assert_eq!(get(&v, "urgent"), Some(&Value::Bool(true)));
    let id = text(&v, "id");
    assert_eq!(h.ext_fields(&id)[2], ("priority".into(), "0".into()));
}

#[test]
fn commitment_without_due_and_blank_title_are_refused_and_write_nothing() {
    let h = h();
    let before = h.snapshot();
    assert_eq!(
        err(h.call(
            "plan.add",
            inp(&[("title", s("t")), ("type", s("commitment"))])
        )),
        "due_required"
    );
    assert_eq!(
        err(h.call(
            "plan.add",
            inp(&[("title", s("   ")), ("type", s("gesture"))])
        )),
        "empty_title"
    );
    assert_eq!(h.snapshot(), before);
}

#[test]
fn overdue_boundaries() {
    let h = h();
    let at = |due: &str| {
        h.add(&[
            ("title", s("t")),
            ("type", s("commitment")),
            ("due", s(due)),
        ])
    };
    assert_eq!(get(&at("2026-01-14"), "overdue"), Some(&Value::Bool(true)));
    assert_eq!(get(&at(TODAY), "overdue"), None);
}

#[test]
fn overdue_uses_the_clock_time_zone() {
    let h = h();
    h.clock
        .set_timezone(jiff::tz::TimeZone::get("Pacific/Auckland").unwrap());
    // 2026-01-16 03:05 in Auckland (UTC+13).
    let v = h.add(&[
        ("title", s("t")),
        ("type", s("commitment")),
        ("due", s("2026-01-15")),
    ]);
    assert_eq!(get(&v, "overdue"), Some(&Value::Bool(true)));
}

#[test]
fn failed_store_leaves_neither_item_nor_extension() {
    let h = h();
    h.store.full_after(0);
    let e = h.call(
        "plan.add",
        inp(&[("title", s("t")), ("type", s("gesture"))]),
    );
    assert_eq!(err(e), "storage_full");
    assert_eq!(h.snapshot(), (vec![], vec![]));
}

// US-4

#[test]
fn edit_priority_only_changes_priority() {
    let h = h();
    let id = h.gesture("t");
    let v = h.edit(&id, &[("priority", s("high"))]).unwrap();
    assert_eq!(text(&v, "priority"), "high");
    assert_eq!(text(&v, "title"), "t");
    assert_eq!(get(&v, "duration"), Some(&Value::Int(30)));
    assert_eq!(text(&v, "duration_origin"), "proposed");
}

#[test]
fn edit_to_commitment_needs_a_due_date() {
    let h = h();
    let id = h.gesture("t");
    let before = h.snapshot();
    assert_eq!(
        err(h.edit(&id, &[("type", s("commitment"))])),
        "due_required"
    );
    assert_eq!(h.snapshot(), before);
    let v = h
        .edit(&id, &[("type", s("commitment")), ("due", s("2026-02-01"))])
        .unwrap();
    assert_eq!(
        get(&v, "duration"),
        Some(&Value::Int(60)),
        "proposed follows the type"
    );
    assert_eq!(text(&v, "due"), "2026-02-01");
    assert_eq!(
        err(h.edit(&id, &[("remove_due", s("yes"))])),
        "due_required"
    );
    let v = h
        .edit(&id, &[("type", s("gesture")), ("remove_due", s("yes"))])
        .unwrap();
    assert_eq!(get(&v, "due"), None);
    assert_eq!(get(&v, "duration"), Some(&Value::Int(30)));
}

#[test]
fn fixed_duration_survives_a_type_change() {
    let h = h();
    let id = text(
        &h.add(&[
            ("title", s("t")),
            ("type", s("gesture")),
            ("minutes", Value::Int(90)),
        ]),
        "id",
    );
    let v = h.edit(&id, &[("type", s("decision"))]).unwrap();
    assert_eq!(get(&v, "duration"), Some(&Value::Int(90)));
    assert_eq!(text(&v, "duration_origin"), "you");
    let v = h.edit(&id, &[("minutes", Value::Int(10))]).unwrap();
    assert_eq!(get(&v, "duration"), Some(&Value::Int(10)));
}

#[test]
fn edit_refusals() {
    let h = h();
    let id = h.gesture("t");
    assert_eq!(err(h.edit(&id, &[])), "nothing_to_change");
    assert_eq!(
        err(h.edit(&id, &[("due", s("2026-02-01")), ("remove_due", s("yes"))])),
        "conflicting_options"
    );
    assert_eq!(err(h.edit(&id, &[("title", s("  "))])), "empty_title");
    assert_eq!(err(h.edit("zzzz", &[("priority", s("low"))])), "not_found");
    h.id_only("plan.done", &id).unwrap();
    assert_eq!(err(h.edit(&id, &[("priority", s("low"))])), "finished");
}

#[test]
fn edit_title_and_due_reach_the_item() {
    let h = h();
    let id = h.gesture("old");
    let v = h
        .edit(&id, &[("title", s("new")), ("due", s("2026-03-01"))])
        .unwrap();
    assert_eq!(
        (text(&v, "title"), text(&v, "due")),
        ("new".into(), "2026-03-01".into())
    );
    let again = h.id_only("plan.show", &id).unwrap();
    assert_eq!(text(&again, "title"), "new");
}

// Items of another creator (US-4 rows 6-8, US-5 row 2, US-7 row 11)

#[test]
fn extension_fields_of_an_agents_gesture_are_free_the_rest_is_not() {
    let h = h();
    let id = h.agents(ItemType::Gesture);
    let v = h.id_only("plan.show", &id).unwrap();
    assert_eq!(text(&v, "creator"), "agents");
    assert_eq!(get(&v, "duration"), Some(&Value::Int(30)));
    assert_eq!(text(&v, "duration_origin"), "proposed");
    assert_eq!(h.ext_fields(&id), vec![], "a read writes nothing");

    let before = h.snapshot();
    let e = h.edit(&id, &[("title", s("x")), ("priority", s("high"))]);
    let e = e.expect_err("refused");
    assert_eq!(e.id(), "not_creator");
    assert!(e.message().contains("agents"), "{}", e.message());
    assert_eq!(h.snapshot(), before, "mixed change writes nothing");

    let v = h.edit(&id, &[("minutes", Value::Int(45))]).unwrap();
    assert_eq!(get(&v, "duration"), Some(&Value::Int(45)));
    assert_eq!(text(&v, "duration_origin"), "you");
    assert_eq!(h.ext_fields(&id).len(), 4, "a record is never partial");
}

#[test]
fn first_extension_write_on_an_agents_gesture_keeps_defaults() {
    let h = h();
    let id = h.agents(ItemType::Gesture);
    let v = h.edit(&id, &[("priority", s("high"))]).unwrap();
    assert_eq!(get(&v, "duration"), Some(&Value::Int(30)));
    assert_eq!(text(&v, "duration_origin"), "proposed");
    assert_eq!(get(&v, "urgent"), None);
    let recs = ready(h.view("plan").records("item")).unwrap();
    let problems = ready(Module::<SimStore>::revalidate(
        &Plan,
        &[("item".to_string(), id)],
        &h.view("plan"),
    ))
    .unwrap();
    assert_eq!((recs.len(), problems), (1, vec![]));
}

#[test]
fn agents_item_cannot_be_closed_deleted_or_reopened_from_plan() {
    let h = h();
    let id = h.agents(ItemType::Gesture);
    assert_eq!(err(h.id_only("plan.done", &id)), "not_creator");
    assert_eq!(err(h.id_only("plan.delete", &id)), "not_creator");
    assert_eq!(h.list(None).len(), 1, "still active");
}

#[test]
fn knowledge_items_are_not_plan_items() {
    let h = h();
    let id = h.agents(ItemType::Knowledge);
    assert_eq!(err(h.id_only("plan.show", &id)), "not_found");
    assert_eq!(h.list(None), vec![]);
}

// US-5, US-6

#[test]
fn done_moves_the_item_to_the_done_list() {
    let h = h();
    let id = h.gesture("t");
    let v = h.id_only("plan.done", &id).unwrap();
    assert_eq!(text(&v, "status"), "done");
    assert_eq!(h.list(None), vec![]);
    assert_eq!(text(&h.list(Some("done"))[0], "id"), id);
    assert_eq!(h.ext_fields(&id).len(), 4, "extension kept");
}

#[test]
fn done_twice_writes_nothing() {
    let h = h();
    let id = h.gesture("t");
    h.id_only("plan.done", &id).unwrap();
    let before = h.snapshot();
    h.id_only("plan.done", &id).unwrap();
    assert_eq!(h.snapshot(), before);
}

#[test]
fn done_item_is_not_overdue() {
    let h = h();
    let id = text(
        &h.add(&[
            ("title", s("t")),
            ("type", s("commitment")),
            ("due", s("2026-01-01")),
        ]),
        "id",
    );
    h.id_only("plan.done", &id).unwrap();
    assert_eq!(get(&h.list(Some("done"))[0], "overdue"), None);
}

#[test]
fn delete_removes_the_item_for_good() {
    let h = h();
    let id = h.gesture("t");
    h.id_only("plan.delete", &id).unwrap();
    assert_eq!(h.list(None), vec![]);
    assert_eq!(h.list(Some("done")), vec![]);
    for a in ["plan.show", "plan.delete", "plan.done", "plan.reopen"] {
        assert_eq!(err(h.id_only(a, &id)), "not_found", "{a}");
    }
}

#[test]
fn delete_of_a_done_item_is_allowed() {
    let h = h();
    let id = h.gesture("t");
    h.id_only("plan.done", &id).unwrap();
    h.id_only("plan.delete", &id).unwrap();
    assert_eq!(h.list(Some("done")), vec![]);
}

#[test]
fn reopen_puts_a_done_item_back() {
    let h = h();
    let id = h.gesture("t");
    assert_eq!(err(h.id_only("plan.reopen", &id)), "not_done");
    h.id_only("plan.done", &id).unwrap();
    let v = h.id_only("plan.reopen", &id).unwrap();
    assert_eq!(text(&v, "status"), "active");
    assert_eq!(h.list(None).len(), 1);
    assert_eq!(h.list(Some("done")), vec![]);
}

// US-7

#[test]
fn list_is_in_creation_order_and_empty_lists_carry_a_note() {
    let h = h();
    let r = h.call("plan.list", inp(&[])).unwrap();
    assert_eq!(items_of(&r), vec![]);
    assert!(text(&r, "note").contains("plan add"));
    let r = h.call("plan.list", inp(&[("status", s("done"))])).unwrap();
    assert_eq!(text(&r, "note"), "nothing done yet");
    let ids: Vec<String> = ["b", "a", "c"].iter().map(|t| h.gesture(t)).collect();
    let r = h.call("plan.list", inp(&[])).unwrap();
    assert_eq!(get(&r, "note"), None);
    let listed: Vec<String> = h.list(None).iter().map(|v| text(v, "id")).collect();
    assert_eq!(listed, ids);
}

#[test]
fn show_resolves_a_unique_prefix_and_refuses_an_ambiguous_one() {
    let h = h();
    let id = h.gesture("t");
    let v = h.id_only("plan.show", &id[..4]).unwrap();
    assert_eq!(text(&v, "id"), id);
    let it = |id: &str, title: &str| Item {
        id: id.into(),
        created: Stamp {
            l: 1,
            c: 0,
            a: DeviceId::from_u128(1),
        },
        via: None,
        title: title.into(),
        kind: ItemType::Gesture,
        stored: StoredStatus::Active,
        creator: Creator::Module("plan".into()),
        origin_object: None,
        recipient: Recipient::Pilot,
        parent: None,
        due: None,
        options: vec![],
        chosen: None,
    };
    let items = [
        it("3fa9bb", "second"),
        it("3fa9aa", "first"),
        it("81bb04", "x"),
    ];
    assert_eq!(resolve("81bb", &items).unwrap().id, "81bb04");
    assert_eq!(resolve("3fa9aa", &items).unwrap().id, "3fa9aa");
    assert_eq!(err(resolve("zzzz", &items)), "not_found");
    let e = resolve("3fa9", &items).expect_err("ambiguous");
    assert_eq!(e.id(), "ambiguous_id");
    let Some(Value::List(c)) = e.data().and_then(|d| get(d, "candidates")) else {
        panic!("candidates")
    };
    assert_eq!(
        c.iter().map(|v| text(v, "id")).collect::<Vec<_>>(),
        ["3fa9aa", "3fa9bb"]
    );
    assert_eq!(text(&c[0], "title"), "first");
}

#[test]
fn reads_write_nothing() {
    let h = h();
    let id = h.gesture("t");
    h.agents(ItemType::Gesture);
    let before = h.snapshot();
    h.list(None);
    h.list(Some("done"));
    h.id_only("plan.show", &id).unwrap();
    assert_eq!(h.snapshot(), before);
}

// Pure rules

#[test]
fn overdue_rule() {
    assert!(overdue(Some("2026-01-14"), true, TODAY));
    assert!(!overdue(Some(TODAY), true, TODAY));
    assert!(!overdue(Some("2026-01-14"), false, TODAY));
    assert!(!overdue(None, true, TODAY));
}

#[test]
fn words_and_numbers() {
    assert_eq!(
        [Priority::High, Priority::Normal, Priority::Low].map(|p| (p.word(), p.number())),
        [("high", 0), ("normal", 1), ("low", 2)]
    );
    assert_eq!(Priority::from_word("low"), Some(Priority::Low));
    assert_eq!(Priority::from_word("2"), None);
    assert_eq!(kind_from_word("decision"), Some(ItemType::PendingDecision));
    assert_eq!(kind_from_word("pending_decision"), None);
    assert_eq!(kind_word(ItemType::DatedCommitment), "commitment");
    assert_eq!(
        [
            ItemType::Gesture,
            ItemType::PendingDecision,
            ItemType::DatedCommitment
        ]
        .map(default_duration),
        [30, 15, 60]
    );
}

// G.2 and descriptors

fn write_ext(h: &H, id: &str, field: &str, raw: &str) {
    ready(h.view("plan").apply(&[(
        "item".into(),
        id.into(),
        Change::field(field, raw.as_bytes()),
    )]))
    .unwrap();
}

#[test]
fn revalidate_names_each_bad_field_and_ignores_orphans() {
    let h = h();
    let id = h.gesture("t");
    let run = |id: &str| {
        ready(Module::<SimStore>::revalidate(
            &Plan,
            &[("item".to_string(), id.to_string())],
            &h.view("plan"),
        ))
        .unwrap()
        .into_iter()
        .map(|p| p.id)
        .collect::<Vec<_>>()
    };
    assert_eq!(run(&id), Vec::<String>::new());
    for (field, raw, problem) in [
        ("priority", "3", "bad_priority"),
        ("duration", "0", "bad_duration"),
        ("duration", "2401", "bad_duration"),
        ("duration_origin", "\"you\"", "bad_origin"),
        ("urgent", "1", "bad_urgent"),
    ] {
        write_ext(&h, &id, field, raw);
        assert_eq!(run(&id), [problem], "{field}={raw}");
        h.clock.advance(1);
        let ok = Extension::default_for(ItemType::Gesture).changes();
        let (name, change) = ok.iter().find(|(n, _)| n == field).unwrap();
        ready(
            h.view("plan")
                .apply(&[("item".into(), id.clone(), change.clone())]),
        )
        .unwrap();
        assert_eq!(run(&id), Vec::<String>::new(), "restored {name}");
    }
    write_ext(&h, "orphan", "priority", "9");
    assert_eq!(run("orphan"), Vec::<String>::new());
}

#[test]
fn descriptors_are_offline_and_delete_is_logged_as_delete() {
    let a = Module::<SimStore>::actions(&Plan);
    let names: Vec<&str> = a.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "plan.add",
            "plan.edit",
            "plan.done",
            "plan.delete",
            "plan.reopen",
            "plan.list",
            "plan.show"
        ]
    );
    assert!(a.iter().all(|d| d.requires_network.is_empty()));
    let delete = a.iter().find(|d| d.name == "plan.delete").unwrap();
    assert_eq!(delete.logged_as, LoggedAs::Delete);
    assert!(
        a.iter()
            .filter(|d| d.name != "plan.delete")
            .all(|d| d.logged_as == LoggedAs::None)
    );
    let reads: Vec<_> = a
        .iter()
        .filter(|d| !d.mutating)
        .map(|d| d.name.as_str())
        .collect();
    assert_eq!(reads, ["plan.list", "plan.show"]);
    Catalog::build(&[], &[("plan", a)]).expect("valid catalogue");
}
