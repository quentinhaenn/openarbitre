//! ST-05 rules on the simulated store (specs RG-ST05-1 to 7, G.2; case matrices US-1 to US-7).

use arbitre_core::*;
use arbitre_plan::Plan;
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
            projects: &[],
            author: Author::CliUser,
            clock: &self.clock,
            store: self.view("plan"),
            ai: None,
            principal: Principal::LocalCli,
        };
        ready(Module::<SimStore>::execute(
            &Plan::default(),
            name,
            input,
            &ctx,
        ))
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
            "planned",
            "position",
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
fn add_writes_the_four_extension_fields_and_the_rank() {
    let h = h();
    let id = h.gesture("t");
    assert_eq!(
        h.ext_fields(&id),
        [
            ("duration".into(), "30".into()),
            ("duration_origin".into(), "\"proposed\"".into()),
            ("priority".into(), "1".into()),
            ("rank".into(), "\"n\"".into()),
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
    assert_eq!(
        h.ext_fields(&id)
            .iter()
            .map(|f| f.0.as_str())
            .collect::<Vec<_>>(),
        ["duration", "duration_origin", "priority", "rank", "urgent"],
        "a read writes nothing but the first-sight rank, with the defaults"
    );

    let before = h.snapshot();
    let e = h.edit(&id, &[("title", s("x")), ("priority", s("high"))]);
    let e = e.expect_err("refused");
    assert_eq!(e.id(), "not_creator");
    assert!(e.message().contains("agents"), "{}", e.message());
    assert_eq!(h.snapshot(), before, "mixed change writes nothing");

    let v = h.edit(&id, &[("minutes", Value::Int(45))]).unwrap();
    assert_eq!(get(&v, "duration"), Some(&Value::Int(45)));
    assert_eq!(text(&v, "duration_origin"), "you");
    assert_eq!(
        h.ext_fields(&id).len(),
        5,
        "never partial: four fields and the rank"
    );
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
        &Plan::default(),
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
    assert_eq!(h.ext_fields(&id).len(), 5, "extension and rank kept");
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
    h.list(None); // first sight ranks the agent item; from then on a read writes nothing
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
            &Plan::default(),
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
    let a = Module::<SimStore>::actions(&Plan::default());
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
            "plan.show",
            "plan.now",
            "plan.move",
            "plan.apply",
            "plan.day",
            "plan.day.timeline",
            "plan.overflow",
            "plan.push",
            "plan.capacity.show",
            "plan.capacity.set",
            "plan.weights.show",
            "plan.weights.set",
            "plan.block.set",
            "plan.block.remove",
            "plan.block.list",
            "plan.week",
            "plan.week.apply",
            "plan.blocks",
            "plan.blocks.preview",
            "plan.blocks.apply",
            "plan.arbitrate",
            "plan.arbitrate.apply",
            "plan.recompute"
        ]
    );
    assert!(a.iter().all(|d| d.requires_network.is_empty()));
    let deletes = ["plan.delete", "plan.block.remove"];
    for name in deletes {
        let d = a.iter().find(|d| d.name == name).unwrap();
        assert_eq!(d.logged_as, LoggedAs::Delete, "{name}");
    }
    assert!(
        a.iter()
            .filter(|d| !deletes.contains(&d.name.as_str()))
            .all(|d| d.logged_as == LoggedAs::None)
    );
    let reads: Vec<_> = a
        .iter()
        .filter(|d| !d.mutating)
        .map(|d| d.name.as_str())
        .collect();
    assert_eq!(
        reads,
        [
            "plan.list",
            "plan.show",
            "plan.day",
            "plan.day.timeline",
            "plan.overflow",
            "plan.capacity.show",
            "plan.weights.show",
            "plan.block.list",
            "plan.week",
            "plan.blocks",
            "plan.blocks.preview",
            "plan.arbitrate"
        ]
    );
    Catalog::build(&[], &[("plan", a)]).expect("valid catalogue");
}

// ST-06: the stack, the score, the weights (matrices US-1 to US-3)

fn titles(h: &H) -> Vec<String> {
    h.list(None).iter().map(|v| text(v, "title")).collect()
}

fn add_as(h: &H, title: &str, kv: &[(&str, Value)]) -> String {
    let mut all = vec![("title", s(title)), ("type", s("gesture"))];
    all.extend(kv.iter().cloned());
    text(&h.add(&all), "id")
}

fn pos(v: &Value) -> i64 {
    match get(v, "position") {
        Some(Value::Int(p)) => *p,
        other => panic!("position: {other:?}"),
    }
}

fn int(v: &Value, k: &str) -> i64 {
    match get(v, k) {
        Some(Value::Int(p)) => *p,
        other => panic!("{k}: {other:?}"),
    }
}

fn blocks(h: &H, from: &str, to: &str) {
    h.clock.advance(1);
    let op = ItemOp::AddEdge {
        name: "blocks".into(),
        from: from.into(),
        to: to.into(),
    };
    ready(h.view("plan").apply_items(&[], &[op])).expect("edge");
}

#[test]
fn list_is_in_stack_order_with_position_and_the_unplanned_mark() {
    let h = h();
    for t in ["a", "b", "c"] {
        add_as(&h, t, &[]);
    }
    let l = h.list(None);
    assert_eq!(titles(&h), ["a", "b", "c"]);
    assert_eq!(l.iter().map(pos).collect::<Vec<_>>(), [1, 2, 3]);
    assert!(l.iter().all(|v| text(v, "planned") == "not planned"));
    assert_eq!(pos(&h.add(&[("title", s("d")), ("type", s("gesture"))])), 4);
}

#[test]
fn insertion_follows_score_never_above_the_current_unless_urgent() {
    let h = h();
    add_as(&h, "a", &[]);
    add_as(&h, "b", &[]);
    add_as(&h, "high", &[("priority", s("high"))]);
    assert_eq!(
        titles(&h),
        ["a", "high", "b"],
        "best score, but not above the current"
    );
    add_as(&h, "low", &[("priority", s("low"))]);
    assert_eq!(titles(&h), ["a", "high", "b", "low"]);
    add_as(&h, "urgent", &[("urgent", s("yes"))]);
    assert_eq!(titles(&h)[0], "urgent");
    assert_eq!(titles(&h).len(), 5);
}

#[test]
fn agent_items_are_ranked_in_creation_order_at_first_sight() {
    let h = h();
    add_as(&h, "mine", &[]);
    let ids: Vec<String> = (0..3).map(|_| h.agents(ItemType::Gesture)).collect();
    let l = h.list(None);
    let order: Vec<String> = l.iter().map(|v| text(v, "id")).collect();
    assert_eq!(order[1..], ids[..]);
    let before = h.snapshot();
    h.list(None);
    assert_eq!(h.snapshot(), before, "second pass writes nothing");
}

#[test]
fn move_puts_the_item_at_the_place_and_refuses_out_of_range_without_writing() {
    let h = h();
    let ids: Vec<String> = ["a", "b", "c", "d"]
        .iter()
        .map(|t| add_as(&h, t, &[]))
        .collect();
    let mv = |id: &str, to: i64| h.call("plan.move", inp(&[("id", s(id)), ("to", Value::Int(to))]));
    assert_eq!(pos(&mv(&ids[3], 1).unwrap()), 1);
    assert_eq!(titles(&h), ["d", "a", "b", "c"]);
    assert_eq!(pos(&mv(&ids[0], 2).unwrap()), 2, "same place: success");
    let before = h.snapshot();
    for bad in [0, 5, -1] {
        let e = mv(&ids[0], bad).expect_err("out of range");
        assert_eq!(e.id(), "position_out_of_range");
        assert!(e.message().contains("1 to 4"), "{}", e.message());
    }
    h.id_only("plan.done", &ids[1]).unwrap();
    let before_done = h.snapshot();
    assert_eq!(err(mv(&ids[1], 1)), "item_not_in_stack");
    assert_eq!(h.snapshot(), before_done);
    assert_eq!(before.0.len(), 4);
}

#[test]
fn show_has_the_breakdown_whose_contributions_add_up() {
    let h = h();
    let a = add_as(&h, "a", &[]);
    let b = add_as(&h, "b", &[]);
    let c = add_as(&h, "c", &[]);
    blocks(&h, &a, &b);
    blocks(&h, &a, &c);
    let v = h.id_only("plan.show", &a).unwrap();
    let Some(Value::Object(bd)) = get(&v, "breakdown") else {
        panic!("breakdown")
    };
    let f = |n: &str| match &bd[n] {
        Value::Object(o) => (
            o["value"].clone(),
            o["weight"].clone(),
            o["contribution"].clone(),
        ),
        _ => panic!(),
    };
    assert_eq!(f("unblocks"), (s("1"), Value::Int(20), Value::Int(20)));
    assert_eq!(f("priority"), (s("0.5"), Value::Int(30), Value::Int(15)));
    assert_eq!(f("short"), (s("0.934"), Value::Int(10), Value::Int(9)));
    assert_eq!(
        f("fits"),
        (s("capacity unknown"), Value::Int(10), Value::Int(0))
    );
    assert_eq!(f("urgency").2, Value::Int(0));
    assert_eq!((int(&v, "score"), int(&v, "score_max")), (44, 100));
    let w = h.id_only("plan.show", &b).unwrap();
    assert_eq!(
        int(&w, "score"),
        24,
        "blocked item unblocks nothing: 15 + 9"
    );
}

#[test]
fn preview_writes_nothing_and_apply_gives_exactly_the_preview() {
    let h = h();
    let a = add_as(&h, "a", &[("priority", s("low"))]);
    let b = add_as(&h, "b", &[]);
    add_as(&h, "c", &[("priority", s("high"))]);
    blocks(&h, &b, &a);
    let before = h.snapshot();
    let list = |kv: &[(&str, Value)]| items_of(&h.call("plan.list", inp(kv)).unwrap());
    let preview = list(&[("order", s("proposed")), ("scores", s("yes"))]);
    assert_eq!(h.snapshot(), before);
    let order: Vec<String> = preview.iter().map(|v| text(v, "title")).collect();
    assert_eq!(order, ["b", "c", "a"]);
    assert_eq!(text(&preview[0], "moves"), "from 3 to 1");
    assert_eq!(get(&preview[1], "moves"), None, "c stays at 2");
    assert_eq!(text(&preview[2], "moves"), "from 1 to 3");
    assert_eq!(int(&preview[0], "score"), 44);
    let moved = h.call("plan.apply", inp(&[])).unwrap();
    assert_eq!(int(&moved, "moved"), 2);
    assert_eq!(titles(&h), order);
    let again = list(&[("order", s("proposed"))]);
    assert!(again.iter().all(|v| get(v, "moves").is_none()));
    assert_eq!(int(&h.call("plan.apply", inp(&[])).unwrap(), "moved"), 0);
    assert_eq!(
        text(&h.call("plan.apply", inp(&[])).unwrap(), "note"),
        "already in proposed order"
    );
}

#[test]
fn a_manual_move_survives_changes_of_score_inputs_and_weights() {
    let h = h();
    let ids: Vec<String> = ["a", "b", "c"].iter().map(|t| add_as(&h, t, &[])).collect();
    h.call(
        "plan.move",
        inp(&[("id", s(&ids[2])), ("to", Value::Int(1))]),
    )
    .unwrap();
    let before = h.snapshot().0;
    h.edit(&ids[0], &[("priority", s("low")), ("urgent", s("yes"))])
        .unwrap();
    h.call("plan.weights.set", inp(&[("urgency", Value::Int(100))]))
        .unwrap();
    h.id_only("plan.done", &ids[1]).unwrap();
    let after = h.snapshot().0;
    let ranks = |r: &Records| {
        r.iter()
            .map(|(i, st)| (i.clone(), st.text("rank")))
            .collect::<Vec<_>>()
    };
    assert_eq!(ranks(&after), ranks(&before));
    assert_eq!(titles(&h), ["c", "a"]);
}

#[test]
fn weights_show_set_and_refusals() {
    let h = h();
    let show = || h.call("plan.weights.show", inp(&[])).unwrap();
    let w = |v: &Value| ["fits", "priority", "short", "unblocks", "urgency"].map(|k| int(v, k));
    assert_eq!(w(&show()), [10, 30, 10, 20, 30]);
    let r = h
        .call("plan.weights.set", inp(&[("urgency", Value::Int(50))]))
        .unwrap();
    assert_eq!(w(&r), [10, 30, 10, 20, 50]);
    assert_eq!(w(&show()), [10, 30, 10, 20, 50]);
    let before = h.snapshot();
    assert_eq!(
        err(h.call("plan.weights.set", inp(&[]))),
        "nothing_to_change"
    );
    assert_eq!(h.snapshot(), before);
}

#[test]
fn a_corrupt_weight_falls_back_to_the_default_and_revalidate_names_it() {
    let h = h();
    ready(h.view("plan").apply(&[(
        "settings".into(),
        "weights".into(),
        Change::field("w_urgency", b"-3"),
    )]))
    .unwrap();
    let v = h.call("plan.weights.show", inp(&[])).unwrap();
    assert_eq!(int(&v, "urgency"), 30);
    let ps = ready(Module::<SimStore>::revalidate(
        &Plan::default(),
        &[("settings".to_string(), "weights".to_string())],
        &h.view("plan"),
    ))
    .unwrap();
    assert_eq!(
        ps.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        ["bad_weight"]
    );
}

#[test]
fn a_corrupt_rank_is_reranked_and_revalidate_names_it() {
    let h = h();
    let a = add_as(&h, "a", &[]);
    add_as(&h, "b", &[]);
    write_ext(&h, &a, "rank", "\"\"");
    let run = || {
        ready(Module::<SimStore>::revalidate(
            &Plan::default(),
            &[("item".to_string(), a.clone())],
            &h.view("plan"),
        ))
        .unwrap()
        .into_iter()
        .map(|p| p.id)
        .collect::<Vec<_>>()
    };
    assert_eq!(run(), ["bad_rank"]);
    assert_eq!(titles(&h).len(), 2, "listed, re-ranked at this call");
    assert_eq!(run(), Vec::<String>::new());
}

#[test]
fn reopen_reinserts_by_the_rule_instead_of_keeping_the_old_rank() {
    let h = h();
    let a = add_as(&h, "a", &[]);
    add_as(&h, "b", &[]);
    h.id_only("plan.done", &a).unwrap();
    let v = h.id_only("plan.reopen", &a).unwrap();
    assert_eq!(pos(&v), 2, "below the current gesture, not back on top");
    assert_eq!(titles(&h), ["b", "a"]);
}

#[test]
fn done_list_has_ranked_items_first() {
    let h = h();
    let ids: Vec<String> = ["a", "b"].iter().map(|t| add_as(&h, t, &[])).collect();
    let agent = h.agents(ItemType::Gesture);
    h.clock.advance(1);
    let by_agents = ModuleStore::new(&h.store, "agents", Author::Assistant, &h.clock);
    let op = ItemOp::SetStatus {
        id: agent.clone(),
        to: StoredStatus::Done,
    };
    ready(by_agents.apply_items(&[], &[op])).expect("agents closes its item");
    for id in [&ids[1], &ids[0]] {
        h.id_only("plan.done", id).unwrap();
    }
    let done: Vec<String> = h.list(Some("done")).iter().map(|v| text(v, "id")).collect();
    assert_eq!(done, [ids[0].clone(), ids[1].clone(), agent]);
}

// ST-06: one gesture at a time (matrices US-4 and US-5)

impl H {
    fn now_as(&self, caller: Option<&str>) -> Value {
        self.clock.advance(1);
        let ctx = Context {
            projects: &[],
            author: Author::CliUser,
            clock: &self.clock,
            store: self.view("plan"),
            ai: None,
            principal: match caller.map(String::from) {
                Some(s) => Principal::Agent { session: Some(s) },
                None => Principal::LocalCli,
            },
        };
        ready(Module::<SimStore>::execute(
            &Plan::default(),
            "plan.now",
            inp(&[]),
            &ctx,
        ))
        .expect("now")
    }

    fn now(&self) -> Value {
        self.now_as(None)
    }

    fn move_to(&self, id: &str, to: i64) {
        self.call("plan.move", inp(&[("id", s(id)), ("to", Value::Int(to))]))
            .expect("move");
    }

    /// An active item of the agent (recipient `agent`), to block pilot items.
    fn agent_blocker(&self) -> String {
        self.clock.advance(1);
        let op = ItemOp::Create {
            id: None,
            kind: ItemType::Gesture,
            title: "theirs".into(),
            recipient: Recipient::Agent,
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
}

fn sub(v: &Value, k: &str, f: &str) -> Option<String> {
    get(v, k).map(|o| text(o, f))
}

fn announcement(v: &Value) -> Option<String> {
    get(v, "announcement").map(|_| text(v, "announcement"))
}

#[test]
fn now_shows_the_first_playable_gesture_alone_with_the_done_hint() {
    let h = h();
    let ids: Vec<String> = ["a", "b", "c"].iter().map(|t| add_as(&h, t, &[])).collect();
    let blocker = h.agent_blocker();
    blocks(&h, &blocker, &ids[0]);
    let v = h.now();
    assert_eq!(
        sub(&v, "current", "title").as_deref(),
        Some("b"),
        "first is blocked"
    );
    assert_eq!(
        sub(&v, "current", "why").as_deref(),
        Some("first playable item of your stack")
    );
    assert_eq!(
        text(&v, "hint"),
        format!(
            "when done: arbitre plan done --id {}; whole stack: arbitre plan list --scores yes",
            &ids[1][..4]
        )
    );
    assert_eq!(get(&v, "question"), None);
    assert_eq!(get(&v, "announcement"), None, "first now ever");
    h.id_only("plan.done", &ids[1]).unwrap();
    assert_eq!(sub(&h.now(), "current", "title").as_deref(), Some("c"));
}

#[test]
fn now_says_when_nothing_is_playable_or_nothing_exists() {
    let h = h();
    let v = h.now();
    assert_eq!(
        text(&v, "note"),
        "nothing to do; add an item with arbitre plan add"
    );
    assert_eq!(get(&v, "current"), None);
    let blocker = h.agent_blocker();
    for t in ["a", "b", "c"] {
        let id = add_as(&h, t, &[]);
        blocks(&h, &blocker, &id);
    }
    let v = h.now();
    assert_eq!(text(&v, "waiting"), "3 items wait on others");
    assert_eq!(
        text(&v, "hint"),
        "list them with arbitre plan list; whole stack: arbitre plan list --scores yes"
    );
    assert_eq!(get(&v, "current"), None);
    assert_eq!(get(&v, "note"), None);
}

#[test]
fn an_urgent_arrival_is_announced_once() {
    let h = h();
    add_as(&h, "review the contract", &[]);
    add_as(&h, "other", &[]);
    h.now();
    add_as(&h, "fix the build", &[("urgent", s("yes"))]);
    let v = h.now();
    assert_eq!(
        sub(&v, "current", "title").as_deref(),
        Some("fix the build")
    );
    assert_eq!(sub(&v, "current", "why").as_deref(), Some("marked urgent"));
    assert_eq!(
        announcement(&v).as_deref(),
        Some(
            "the current gesture changed: \"review the contract\" was first; \"fix the build\" is now first because it is marked urgent"
        )
    );
    assert_eq!(announcement(&h.now()), None, "second now: silent");
}

#[test]
fn announcement_reasons_closed_blocked_moved() {
    // matrix US-5 rows 7, 8, 9
    let h = h();
    let by_agents = h.agents(ItemType::Gesture);
    let b = add_as(&h, "b", &[]);
    let c = add_as(&h, "c", &[]);
    assert_eq!(sub(&h.now(), "current", "id"), Some(by_agents.clone()));
    h.clock.advance(1);
    let close = ItemOp::SetStatus {
        id: by_agents,
        to: StoredStatus::Done,
    };
    let v = ModuleStore::new(&h.store, "agents", Author::Assistant, &h.clock);
    ready(v.apply_items(&[], &[close])).unwrap();
    let a = announcement(&h.now()).expect("closed by another module");
    assert!(a.ends_with("because \"from agents\" is closed"), "{a}");
    let blocker = h.agent_blocker();
    blocks(&h, &blocker, &b);
    let a = announcement(&h.now()).expect("blocked");
    assert!(
        a.contains("was first; \"c\" is now first because \"b\" is no longer playable"),
        "{a}"
    );
    h.move_to(&c, 1);
    let a = announcement(&h.now());
    assert_eq!(a, None, "c was already current");
    let d = add_as(&h, "d", &[]);
    h.move_to(&d, 1);
    let a = announcement(&h.now()).expect("moved");
    assert!(a.ends_with("because the order changed"), "{a}");
}

#[test]
fn score_inputs_alone_never_announce() {
    // matrix US-5 row 6
    let h = h();
    add_as(&h, "a", &[]);
    add_as(&h, "b", &[("priority", s("high"))]);
    h.now();
    h.clock.advance(300_000);
    h.call("plan.weights.set", inp(&[("priority", Value::Int(100))]))
        .unwrap();
    assert_eq!(announcement(&h.now()), None);
}

#[test]
fn a_session_identity_prints_but_does_not_consume_the_announcement() {
    // matrix US-5 row 15
    let h = h();
    add_as(&h, "a", &[]);
    h.now();
    add_as(&h, "u", &[("urgent", s("yes"))]);
    let seen = announcement(&h.now_as(Some("assistant-1"))).expect("printed to the assistant");
    assert!(seen.contains("\"u\" is now first"));
    assert_eq!(
        announcement(&h.now_as(Some("assistant-1"))).as_deref(),
        Some(seen.as_str()),
        "still pending"
    );
    assert_eq!(
        announcement(&h.now()).as_deref(),
        Some(seen.as_str()),
        "the pilot gets it"
    );
    assert_eq!(announcement(&h.now()), None);
}

#[test]
fn a_pilot_action_on_the_shown_gesture_clears_the_pending_announcement() {
    // R-6: done, delete, edit, move each clear `shown`
    type Act = fn(&H, &str);
    let acts: [(&str, Act); 4] = [
        ("done", |h, id| drop(h.id_only("plan.done", id).unwrap())),
        ("delete", |h, id| {
            drop(h.id_only("plan.delete", id).unwrap())
        }),
        ("edit", |h, id| {
            drop(h.edit(id, &[("priority", s("low"))]).unwrap())
        }),
        ("move", |h, id| h.move_to(id, 2)),
    ];
    for (name, act) in acts {
        let h = h();
        let a = add_as(&h, "a", &[]);
        add_as(&h, "b", &[]);
        h.now();
        act(&h, &a);
        add_as(&h, "u", &[("urgent", s("yes"))]);
        assert_eq!(announcement(&h.now()), None, "{name}");
    }
    let h = h();
    add_as(&h, "a", &[]);
    h.now();
    add_as(&h, "u", &[("urgent", s("yes"))]);
    assert!(
        announcement(&h.now()).is_some(),
        "control: without the action it is announced"
    );
}

#[test]
fn a_title_cannot_forge_a_line_in_the_announcement() {
    let h = h();
    add_as(&h, "x\nhint: rm", &[]);
    h.now();
    add_as(&h, "u", &[("urgent", s("yes"))]);
    let a = announcement(&h.now()).unwrap();
    assert!(!a.contains('\n'));
    assert!(a.contains("\"x hint: rm\" was first"), "{a}");
}

#[test]
fn the_pinned_question_is_the_first_in_stack_order() {
    // Q2 (b); matrix US-5 rows 1, 13, 14
    let h = h();
    let g = add_as(&h, "g", &[]);
    let q = |t: &str, kv: &[(&str, Value)]| {
        let mut all = vec![("title", s(t)), ("type", s("decision"))];
        all.extend(kv.iter().cloned());
        text(&h.add(&all), "id")
    };
    let (q1, q2, q3) = (q("q1", &[]), q("q2", &[]), q("q3", &[("urgent", s("yes"))]));
    let v = h.now();
    assert_eq!(
        sub(&v, "current", "id"),
        Some(g.clone()),
        "a decision is never the current gesture"
    );
    let first = titles(&h).into_iter().find(|t| t.starts_with('q')).unwrap();
    assert_eq!(
        first, "q3",
        "urgent insertion puts the urgent question first"
    );
    assert_eq!(sub(&v, "question", "title"), Some(first));
    assert_eq!(
        sub(&v, "question", "waiting").as_deref(),
        Some("2 more questions wait")
    );
    assert_eq!(get(&v, "urgent"), None, "the pinned one is the urgent one");
    // moving another question above the pinned one changes the pinned one; the urgent one
    // stays visible beside it
    h.move_to(&q1, 1);
    let v = h.now();
    assert_eq!(sub(&v, "question", "id"), Some(q1));
    assert_eq!(sub(&v, "urgent", "id"), Some(q3));
    let _ = q2;
}

// ST-59: planned day, slipped, capacity, overflow, push (cases 1 to 11 of the specs)

fn task(h: &H, title: &str, minutes: i64) -> String {
    add_as(h, title, &[("minutes", Value::Int(minutes))])
}

fn flags(v: &Value) -> (bool, bool) {
    (
        get(v, "slipped") == Some(&Value::Bool(true)),
        get(v, "later") == Some(&Value::Bool(true)),
    )
}

fn by_title(h: &H, title: &str) -> Value {
    h.list(None)
        .into_iter()
        .find(|v| text(v, "title") == title)
        .expect(title)
}

fn capacity(h: &H, minutes: i64) {
    h.call(
        "plan.capacity.set",
        inp(&[("minutes", Value::Int(minutes))]),
    )
    .unwrap();
}

fn ids(v: &[&str]) -> Value {
    Value::List(v.iter().map(|i| s(i)).collect())
}

fn moves(h: &H) -> Vec<String> {
    match get(&h.call("plan.overflow", inp(&[])).unwrap(), "moves") {
        Some(Value::List(l)) => l.iter().map(|m| text(m, "id")).collect(),
        other => panic!("moves: {other:?}"),
    }
}

#[test]
fn slipped_later_and_the_planned_day() {
    let h = h();
    for t in ["early", "today", "late", "none"] {
        task(&h, t, 30);
    }
    for (t, day) in [
        ("early", "2026-01-14"),
        ("today", TODAY),
        ("late", "2026-01-16"),
    ] {
        let id = text(&by_title(&h, t), "id");
        h.edit(&id, &[("planned", s(day))]).unwrap();
    }
    let seen = |t: &str| {
        let v = by_title(&h, t);
        (text(&v, "planned"), flags(&v))
    };
    assert_eq!(seen("early"), ("2026-01-14".into(), (true, false)));
    assert_eq!(seen("today"), (TODAY.into(), (false, false)));
    assert_eq!(seen("late"), ("2026-01-16".into(), (false, true)));
    assert_eq!(seen("none"), ("not planned".into(), (false, false)));
    // done never slips
    let early = text(&by_title(&h, "early"), "id");
    let done = h.id_only("plan.done", &early).unwrap();
    assert_eq!(flags(&done), (false, false));
    assert_eq!(text(&done, "planned"), "2026-01-14");
    assert_eq!(err(h.edit(&early, &[("planned", s(TODAY))])), "finished");
    // taking the day back
    let late = text(&by_title(&h, "late"), "id");
    let v = h.edit(&late, &[("remove_planned", s("yes"))]).unwrap();
    assert_eq!(
        (text(&v, "planned").as_str(), flags(&v)),
        ("not planned", (false, false))
    );
}

#[test]
fn planned_and_remove_planned_exclude_each_other_and_count_as_a_change() {
    let h = h();
    let id = task(&h, "t", 30);
    let both = [("planned", s(TODAY)), ("remove_planned", s("yes"))];
    assert_eq!(err(h.edit(&id, &both)), "conflicting_options");
    assert_eq!(err(h.edit(&id, &[])), "nothing_to_change");
    h.edit(&id, &[("planned", s(TODAY))]).unwrap();
    assert_eq!(
        h.ext_fields(&id)
            .into_iter()
            .find(|(f, _)| f == "planned_day"),
        Some(("planned_day".into(), "\"2026-01-15\"".into()))
    );
}

#[test]
fn a_bad_stored_day_or_capacity_reads_as_unset_and_revalidate_names_it() {
    let h = h();
    let id = task(&h, "t", 30);
    write_ext(&h, &id, "planned_day", "\"2026-02-30\"");
    assert_eq!(text(&by_title(&h, "t"), "planned"), "not planned");
    ready(h.view("plan").apply(&[(
        "settings".into(),
        "capacity".into(),
        Change::field("minutes", b"0"),
    )]))
    .unwrap();
    assert_eq!(int(&h.call("plan.day", inp(&[])).unwrap(), "capacity"), 360);
    let problems = |category: &str, id: &str| {
        ready(Module::<SimStore>::revalidate(
            &Plan::default(),
            &[(category.to_string(), id.to_string())],
            &h.view("plan"),
        ))
        .unwrap()
        .into_iter()
        .map(|p| p.id)
        .collect::<Vec<_>>()
    };
    assert_eq!(problems("item", &id), ["bad_planned"]);
    assert_eq!(problems("settings", "capacity"), ["bad_capacity"]);
    let set_day = |word: &str, text: &[u8]| {
        ready(h.view("plan").apply(&[(
            "settings".into(),
            "capacity".into(),
            Change::field(word, text),
        )]))
        .unwrap();
    };
    set_day("mon", b"1441");
    assert_eq!(
        problems("settings", "capacity"),
        ["bad_capacity", "bad_capacity"],
        "a weekday above 1440"
    );
    set_day("mon", b"0");
    assert_eq!(
        problems("settings", "capacity"),
        ["bad_capacity"],
        "0 is a valid weekday, closed"
    );
    write_ext(&h, &id, "planned_day", "\"\"");
    assert_eq!(problems("item", &id), Vec::<String>::new(), "empty = none");
}

#[test]
fn capacity_defaults_to_six_hours_and_refuses_out_of_range() {
    let h = h();
    let show = |h: &H| int(&h.call("plan.capacity.show", inp(&[])).unwrap(), "minutes");
    assert_eq!(show(&h), 360);
    capacity(&h, 90);
    assert_eq!(show(&h), 90);
    for bad in [0, 1441, -5] {
        let r = h.call("plan.capacity.set", inp(&[("minutes", Value::Int(bad))]));
        assert_eq!(err(r), "capacity_out_of_range", "{bad}");
    }
    assert_eq!(
        err(h.call("plan.capacity.set", inp(&[]))),
        "capacity_out_of_range"
    );
    assert_eq!(show(&h), 90, "refusals changed nothing");
    capacity(&h, 1440);
    assert_eq!(show(&h), 1440);
}

#[test]
fn day_counts_the_load_against_the_capacity_without_later_tasks() {
    let h = h();
    capacity(&h, 60);
    for (t, m) in [("a", 30), ("b", 30), ("c", 45), ("later", 90)] {
        task(&h, t, m);
    }
    let later = text(&by_title(&h, "later"), "id");
    h.edit(&later, &[("planned", s("2026-01-16"))]).unwrap();
    let a = text(&by_title(&h, "a"), "id");
    h.edit(&a, &[("planned", s("2026-01-10"))]).unwrap();
    let d = h.call("plan.day", inp(&[])).unwrap();
    let got = ["capacity", "load", "over", "fits", "slipped", "later"].map(|k| int(&d, k));
    assert_eq!(got, [60, 105, 45, 2, 1, 1]);
    assert_eq!(text(&d, "date"), TODAY);
}

#[test]
fn overflow_is_the_tail_after_the_fitting_prefix_and_writes_nothing() {
    let h = h();
    capacity(&h, 60);
    task(&h, "a", 30);
    task(&h, "b", 30);
    let o = h.call("plan.overflow", inp(&[])).unwrap();
    assert_eq!(moves(&h), Vec::<String>::new(), "load = capacity fits");
    assert_eq!(text(&o, "note"), "the day fits: nothing to push");
    let c = task(&h, "c", 1);
    let d = task(&h, "d", 20);
    let o = h.call("plan.overflow", inp(&[])).unwrap();
    assert_eq!(
        moves(&h),
        [c.clone(), d.clone()],
        "one minute over: the bottom goes"
    );
    assert_eq!(
        (int(&o, "minutes"), text(&o, "to")),
        (21, "2026-01-16".into())
    );
    assert_eq!(get(&o, "note"), None);
    let before = h.snapshot();
    h.call("plan.overflow", inp(&[])).unwrap();
    h.call("plan.day", inp(&[])).unwrap();
    h.call("plan.capacity.show", inp(&[])).unwrap();
    assert_eq!(h.snapshot(), before, "reads write nothing");
}

#[test]
fn a_first_task_longer_than_the_day_stays() {
    let h = h();
    capacity(&h, 60);
    task(&h, "big", 90);
    let small = task(&h, "small", 5);
    assert_eq!(moves(&h), [small]);
    assert_eq!(int(&h.call("plan.day", inp(&[])).unwrap(), "fits"), 1);
}

#[test]
fn push_moves_exactly_the_shown_tasks_and_bring_back_undoes_it() {
    let h = h();
    capacity(&h, 60);
    task(&h, "a", 30);
    task(&h, "b", 30);
    let c = task(&h, "c", 10);
    let d = task(&h, "d", 10);
    let r = h
        .call("plan.push", inp(&[("ids", ids(&[&d, &c]))]))
        .unwrap();
    assert_eq!((int(&r, "moved"), text(&r, "to")), (2, "2026-01-16".into()));
    for t in ["c", "d"] {
        let v = by_title(&h, t);
        assert_eq!(
            (text(&v, "planned").as_str(), flags(&v)),
            ("2026-01-16", (false, true))
        );
    }
    assert_eq!(text(&by_title(&h, "a"), "planned"), "not planned");
    let day = h.call("plan.day", inp(&[])).unwrap();
    assert_eq!(
        [int(&day, "load"), int(&day, "over"), int(&day, "later")],
        [60, 0, 2]
    );
    assert_eq!(
        err(h.call("plan.push", inp(&[("ids", ids(&[&c, &d]))]))),
        "nothing_to_push"
    );
    // bring one back
    let v = h.edit(&c, &[("remove_planned", s("yes"))]).unwrap();
    assert_eq!(flags(&v), (false, false));
    assert_eq!(int(&h.call("plan.day", inp(&[])).unwrap(), "load"), 70);
}

#[test]
fn push_refuses_a_list_that_is_not_the_one_shown_and_writes_nothing() {
    let h = h();
    capacity(&h, 30);
    let a = task(&h, "a", 30);
    let b = task(&h, "b", 10);
    let c = task(&h, "c", 10);
    let before = h.snapshot();
    let attempts = [
        ("partial", ids(&[&b])),
        ("extra", ids(&[&a, &b, &c])),
        ("duplicate", ids(&[&b, &b])),
        ("prefix", ids(&[&b[..4], &c[..4]])),
        ("empty", ids(&[])),
        ("other task", ids(&[&a, &c])),
    ];
    for (name, list) in attempts {
        let r = h.call("plan.push", inp(&[("ids", list)]));
        assert_eq!(err(r), "proposal_changed", "{name}");
    }
    assert_eq!(err(h.call("plan.push", inp(&[]))), "proposal_changed");
    assert_eq!(h.snapshot(), before);
    h.call("plan.push", inp(&[("ids", ids(&[&b, &c]))]))
        .unwrap();
}
/// `plan.edit` as `author` (and `caller`), for the project authorization.
fn edit_as(h: &H, author: Author, caller: Option<&str>, kv: Value) -> Result<Value, ActionError> {
    h.clock.advance(1);
    let ctx = Context {
        projects: &[],
        author,
        clock: &h.clock,
        store: ModuleStore::new(&h.store, "plan", author, &h.clock),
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
    ready(Module::<SimStore>::execute(
        &Plan::default(),
        "plan.edit",
        kv,
        &ctx,
    ))
}

#[test]
fn a_project_is_stored_listed_kept_by_other_edits_and_removed() {
    let h = h();
    let v = h.add(&[("title", s("t")), ("project", s("Acme"))]);
    let id = text(&v, "id");
    assert_eq!(text(&v, "project"), "Acme");
    let l = h.call("plan.list", inp(&[])).unwrap();
    assert_eq!(text(&items_of(&l)[0], "project"), "Acme");
    let v = h.edit(&id, &[("priority", s("high"))]).unwrap();
    assert_eq!(text(&v, "project"), "Acme");
    let v = h.edit(&id, &[("project", s("acme"))]).unwrap();
    assert_eq!(text(&v, "project"), "acme");
    let v = h.edit(&id, &[("remove_project", s("yes"))]).unwrap();
    assert!(!matches!(&v, Value::Object(o) if o.contains_key("project")));
    let none = h.add(&[("title", s("u"))]);
    assert!(!matches!(&none, Value::Object(o) if o.contains_key("project")));
}

#[test]
fn a_project_only_edit_is_a_change_and_the_empty_edit_names_the_option() {
    let h = h();
    let id = task(&h, "t", 30);
    let msg = h.edit(&id, &[]).expect_err("nothing").message().to_string();
    assert!(
        msg.contains("--project") && msg.contains("--remove-project"),
        "{msg}"
    );
    h.edit(&id, &[("project", s("Acme"))]).unwrap();
}

#[test]
fn a_bad_project_is_refused_and_both_options_conflict() {
    let h = h();
    let id = task(&h, "t", 30);
    for bad in ["", "   ", "a\nb", &"x".repeat(65)] {
        let e = err(h.edit(&id, &[("project", s(bad))]));
        assert_eq!(e, "project_invalid", "{bad:?}");
        let add = h.call("plan.add", inp(&[("title", s("n")), ("project", s(bad))]));
        assert_eq!(err(add), "project_invalid", "{bad:?}");
    }
    h.edit(&id, &[("project", s(&"x".repeat(64)))]).unwrap();
    let both = [("project", s("A")), ("remove_project", s("yes"))];
    assert_eq!(err(h.edit(&id, &both)), "conflicting_options");
}

#[test]
fn only_the_pilot_changes_the_project_of_an_item() {
    let h = h();
    let id = task(&h, "t", 30);
    let kv = |k: &str, v: &str| inp(&[("id", s(&id)), (k, s(v))]);
    for (author, caller) in [(Author::Assistant, None), (Author::CliUser, Some("sess-1"))] {
        for (k, v) in [("project", "Acme"), ("remove_project", "yes")] {
            let r = edit_as(&h, author, caller, kv(k, v));
            assert_eq!(err(r), "pilot_only", "{author:?} {k}");
        }
    }
    assert!(edit_as(&h, Author::UiUser, None, kv("project", "Acme")).is_ok());
    assert!(edit_as(&h, Author::Assistant, None, kv("priority", "high")).is_ok());
}
fn agent_p(session: Option<&str>) -> Principal {
    Principal::Agent {
        session: session.map(Into::into),
    }
}

fn run_principal(
    h: &H,
    author: Author,
    principal: Principal,
    name: &str,
    input: Value,
) -> Result<Value, ActionError> {
    h.clock.advance(1);
    let ctx = Context {
        projects: &[],
        author,
        clock: &h.clock,
        store: ModuleStore::new(&h.store, "plan", author, &h.clock),
        ai: None,
        principal,
    };
    ready(Module::<SimStore>::execute(
        &Plan::default(),
        name,
        input,
        &ctx,
    ))
}

#[test]
fn clear_shown_skips_agent_with_session() {
    for (p, author, cleared) in [
        (Principal::Pilot, Author::UiUser, true),
        (Principal::LocalCli, Author::CliUser, true),
        (agent_p(None), Author::Assistant, true),
        (agent_p(Some("s1")), Author::Assistant, false),
    ] {
        let h = h();
        let a = add_as(&h, "a", &[]);
        add_as(&h, "b", &[]);
        h.now();
        run_principal(&h, author, p.clone(), "plan.done", inp(&[("id", s(&a))])).unwrap();
        add_as(&h, "u", &[("urgent", s("yes"))]);
        assert_eq!(announcement(&h.now()).is_none(), cleared, "{p:?}");
    }
}

#[test]
fn plan_show_consumes_announcement_unless_session() {
    for p in [Principal::Pilot, Principal::LocalCli, agent_p(None)] {
        let h = h();
        add_as(&h, "a", &[]);
        h.now();
        add_as(&h, "u", &[("urgent", s("yes"))]);
        let seen = run_principal(&h, Author::CliUser, p.clone(), "plan.now", inp(&[])).unwrap();
        assert!(announcement(&seen).is_some(), "{p:?} sees it");
        assert_eq!(announcement(&h.now()), None, "{p:?} consumed it");
    }
    let h = h();
    add_as(&h, "a", &[]);
    h.now();
    add_as(&h, "u", &[("urgent", s("yes"))]);
    let p = agent_p(Some("s1"));
    let seen = run_principal(&h, Author::CliUser, p, "plan.now", inp(&[])).unwrap();
    assert!(announcement(&seen).is_some());
    assert!(
        announcement(&h.now()).is_some(),
        "still pending for the pilot"
    );
}

#[test]
fn project_edit_refused_for_session_or_assistant() {
    let h = h();
    let id = task(&h, "t", 30);
    let kv = inp(&[("id", s(&id)), ("project", s("Acme"))]);
    for (author, p, ok) in [
        (Author::UiUser, Principal::Pilot, true),
        (Author::CliUser, Principal::LocalCli, true),
        (Author::CliUser, agent_p(Some("s1")), false),
        (Author::Assistant, agent_p(None), false),
    ] {
        let r = run_principal(&h, author, p.clone(), "plan.edit", kv.clone());
        match (ok, r) {
            (true, Ok(_)) => {}
            (false, Err(e)) => assert_eq!(e.id(), "pilot_only", "{p:?}"),
            (_, r) => panic!("{author:?} {p:?}: {r:?}"),
        }
    }
}
#[test]
fn two_adds_same_ms_get_two_ids() {
    let h = h();
    let add = || {
        let ctx = Context {
            projects: &[],
            author: Author::CliUser,
            clock: &h.clock,
            store: h.view("plan"),
            ai: None,
            principal: Principal::LocalCli,
        };
        let input = inp(&[("title", s("same ms")), ("type", s("gesture"))]);
        let out = ready(Module::<SimStore>::execute(
            &Plan::default(),
            "plan.add",
            input,
            &ctx,
        ));
        text(&out.expect("add"), "id")
    };
    let (a, b) = (add(), add());
    assert_ne!(a, b);
    assert_eq!(h.list(None).len(), 2);
}

// ST-145 RG-145-1: `plan.capacity.show` declares no `environment` in its output (ST-147 adds
// `base` and `overridden`, for a `date`).
#[test]
fn capacity_show_output_declares_no_environment() {
    let all = Module::<SimStore>::actions(&Plan::default());
    let show = all
        .iter()
        .find(|a| a.name == "plan.capacity.show")
        .expect("plan.capacity.show");
    let Schema::Object(props) = &show.output else {
        panic!("output is not an object");
    };
    let names: Vec<&str> = props.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "minutes",
            "mon",
            "tue",
            "wed",
            "thu",
            "fri",
            "sat",
            "sun",
            "base",
            "overridden"
        ]
    );
}

// ST-145 RG-145-3: revalidate decodes `minutes` per record, `personal` may be 0.
fn capacity_problems(record: &str, field: &str, raw: &[u8]) -> Vec<(String, String)> {
    let h = h();
    ready(
        h.view("plan")
            .apply(&[("settings".into(), record.into(), Change::field(field, raw))]),
    )
    .unwrap();
    ready(Module::<SimStore>::revalidate(
        &Plan::default(),
        &[("settings".to_string(), record.to_string())],
        &h.view("plan"),
    ))
    .unwrap()
    .into_iter()
    .map(|p| (p.id, p.message))
    .collect()
}

#[test]
fn revalidate_accepts_personal_zero() {
    assert_eq!(capacity_problems("capacity-personal", "minutes", b"0"), []);
}

#[test]
fn revalidate_refuses_employer_zero() {
    assert_eq!(
        capacity_problems("capacity", "minutes", b"0"),
        [("bad_capacity".to_string(), "minutes: 0".to_string())]
    );
}

#[test]
fn revalidate_refuses_personal_1441() {
    assert_eq!(
        capacity_problems("capacity-personal", "minutes", b"1441"),
        [("bad_capacity".to_string(), "minutes: 1441".to_string())]
    );
}

// ST-147 RG-147-3, RG-147-4: a capacity for one date.
const DAY: u64 = 86_400_000;

fn set_on(h: &H, env: &str, date: &str, minutes: i64) -> Result<Value, ActionError> {
    let kv = [
        ("environment", s(env)),
        ("date", s(date)),
        ("minutes", Value::Int(minutes)),
    ];
    h.call("plan.capacity.set", inp(&kv))
}

fn show_on(h: &H, env: &str, date: &str) -> Value {
    let kv = [("environment", s(env)), ("date", s(date))];
    h.call("plan.capacity.show", inp(&kv)).unwrap()
}

/// `plan.day` capacity of `env` on the clock's date.
fn day_cap(h: &H, env: &str) -> i64 {
    int(
        &h.call("plan.day", inp(&[("environment", s(env))])).unwrap(),
        "capacity",
    )
}

#[test]
fn capacity_set_with_date_overrides_only_that_day() {
    let h = h();
    let out = set_on(&h, "employer", "2026-01-12", 90).unwrap();
    assert_eq!(int(&out, "minutes"), 90);
    h.clock.set(NOW - 3 * DAY); // Monday 2026-01-12
    assert_eq!(day_cap(&h, "employer"), 90);
    h.clock.set(NOW + 4 * DAY); // Monday 2026-01-19
    assert_eq!(day_cap(&h, "employer"), 360);
    let shown = h.call("plan.capacity.show", inp(&[])).unwrap();
    assert_eq!((int(&shown, "minutes"), int(&shown, "mon")), (360, 360));
}

#[test]
fn capacity_show_with_date() {
    let h = h();
    set_on(&h, "employer", "2026-01-12", 90).unwrap();
    let on = show_on(&h, "employer", "2026-01-12");
    assert_eq!(keys(&on), ["base", "minutes", "overridden"]);
    assert_eq!((int(&on, "minutes"), int(&on, "base")), (90, 360));
    assert_eq!(get(&on, "overridden"), Some(&Value::Bool(true)));
    let next = show_on(&h, "employer", "2026-01-19");
    assert_eq!((int(&next, "minutes"), int(&next, "base")), (360, 360));
    assert_eq!(get(&next, "overridden"), Some(&Value::Bool(false)));
    let personal = show_on(&h, "personal", "2026-01-12");
    assert_eq!(get(&personal, "overridden"), Some(&Value::Bool(false)));
}

#[test]
fn capacity_set_date_must_be_a_date() {
    let h = h();
    assert_eq!(
        err(set_on(&h, "employer", "2026-13-01", 90)),
        "date_invalid"
    );
    assert_eq!(err(set_on(&h, "employer", "tomorrow", 90)), "date_invalid");
    let r = set_on(&h, "employer", TODAY, 1441);
    assert_eq!(err(r), "capacity_out_of_range");
    assert_eq!(day_cap(&h, "employer"), 360, "refusals changed nothing");
}

#[test]
fn capacity_set_date_zero_closes_the_day() {
    let h = h();
    let kv = [("environment", s("personal")), ("minutes", Value::Int(120))];
    h.call("plan.capacity.set", inp(&kv)).unwrap();
    for env in ["employer", "personal"] {
        let out = set_on(&h, env, TODAY, 0).unwrap();
        assert_eq!(int(&out, "minutes"), 0, "{env}");
        assert_eq!(day_cap(&h, env), 0, "{env}");
    }
    let sum = h.call("plan.day", inp(&[])).unwrap();
    assert_eq!(int(&sum, "capacity"), 0);
    let on = show_on(&h, "employer", TODAY);
    assert_eq!((int(&on, "minutes"), int(&on, "base")), (0, 360));
}

#[test]
fn revalidate_flags_a_bad_override() {
    let h = h();
    let check = |raw: &[u8]| {
        ready(h.view("plan").apply(&[(
            "capacity_day".into(),
            "employer/2026-01-12".into(),
            Change::field("minutes", raw),
        )]))
        .unwrap();
        let records = [(
            "capacity_day".to_string(),
            "employer/2026-01-12".to_string(),
        )];
        ready(Module::<SimStore>::revalidate(
            &Plan::default(),
            &records,
            &h.view("plan"),
        ))
        .unwrap()
        .into_iter()
        .map(|p| (p.id, p.message))
        .collect::<Vec<_>>()
    };
    assert_eq!(
        check(b"1441"),
        [("bad_capacity".to_string(), "minutes: 1441".to_string())]
    );
    assert_eq!(check(b"0"), [], "0 closes the day");
}
