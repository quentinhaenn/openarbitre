//! ST-A1 T-4: `plan_ops` matrices, `apply_items` atomicity, view reads
//! (specs RG-STA1-1.2, 1.5, 1.7, 1.8, 2.3, 2.4, 3.1, 5.2, 6.1, 6.2, 7.1, 7.2; matrices US-1 to US-7).
mod support;

use arbitre_core::*;
use support::items::*;

const BUILD: [&str; 3] = ["agents", "plan", "fake-a"];

/// `(category/id, field, value)` of every change, sorted.
type Out = Vec<(String, String, String)>;

fn run(
    items: &[Item],
    edges: &[Edge],
    actor: Actor<'_>,
    ops: &[ItemOp],
) -> Result<Out, ActionError> {
    let mut out: Out = plan_ops(items, edges, actor, ops, &BUILD, "S")?
        .into_iter()
        .map(|(r, c)| {
            assert_eq!(r.module, "arbitre");
            let Change::Field { name, value } = c else {
                panic!("a field write")
            };
            (
                format!("{}/{}", r.category, r.id),
                name.0,
                String::from_utf8(value.0).unwrap(),
            )
        })
        .collect();
    out.sort();
    Ok(out)
}

fn t(rec: &str, field: &str, value: &str) -> (String, String, String) {
    (rec.into(), field.into(), value.into())
}

fn create(id: Option<&str>, kind: ItemType, title: &str) -> ItemOp {
    ItemOp::Create {
        id: id.map(Into::into),
        kind,
        title: title.into(),
        recipient: Recipient::Pilot,
        origin_object: None,
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: vec![],
    }
}

fn status(id: &str, to: StoredStatus) -> ItemOp {
    ItemOp::SetStatus { id: id.into(), to }
}

fn update(id: &str, title: Option<&str>, due: Option<Option<&str>>) -> ItemOp {
    ItemOp::Update {
        id: id.into(),
        title: title.map(Into::into),
        kind: None,
        due: due.map(|d| d.map(Into::into)),
    }
}

fn add(from: &str, to: &str) -> ItemOp {
    ItemOp::AddEdge {
        name: "blocks".into(),
        from: from.into(),
        to: to.into(),
    }
}

fn agents(id: &str) -> Item {
    it(id, Creator::Module("agents".into()))
}

fn id_of(e: ActionError) -> String {
    e.id().to_string()
}

const ACTIVE: &str = "\"active\"";
const DONE: &str = "\"done\"";

#[test]
fn create_writes_every_field_in_the_creators_name() {
    // US-1 row 1
    let out = run(
        &[],
        &[],
        Actor::Module("agents"),
        &[create(Some("i1"), ItemType::Gesture, "T")],
    )
    .unwrap();
    assert_eq!(
        out,
        vec![
            t("item/i1", "creator", "\"agents\""),
            t("item/i1", "recipient", "\"pilot\""),
            t("item/i1", "status", ACTIVE),
            t("item/i1", "title", "\"T\""),
            t("item/i1", "type", "\"gesture\""),
        ]
    );
}

#[test]
fn create_with_every_option_and_other_creators() {
    let full = ItemOp::Create {
        id: Some("i".into()),
        kind: ItemType::DatedCommitment,
        title: "T".into(),
        recipient: Recipient::Agent,
        origin_object: Some("o".into()),
        parent: Some("P".into()),
        due: Some("2026-12-31".into()),
        on_behalf_of_user: false,
        options: vec![("a".into(), "Alpha".into())],
    };
    let out = run(&[plan("P")], &[], Actor::Source("jira"), &[full]).unwrap();
    assert_eq!(
        out,
        vec![
            t("item/i", "creator", "\"source:jira\""),
            t("item/i", "due", "\"2026-12-31\""),
            t("item/i", "options", "[[\"a\",\"Alpha\"]]"),
            t("item/i", "origin_object", "\"o\""),
            t("item/i", "parent", "\"P\""),
            t("item/i", "recipient", "\"agent\""),
            t("item/i", "status", ACTIVE),
            t("item/i", "title", "\"T\""),
            t("item/i", "type", "\"dated_commitment\""),
        ]
    );
    for actor in [Actor::Foundation, Actor::Pilot] {
        let out = run(
            &[],
            &[],
            actor,
            &[create(Some("i"), ItemType::Gesture, "T")],
        )
        .unwrap();
        assert!(out.contains(&t("item/i", "creator", "\"arbitre\"")));
    }
}

#[test]
fn create_on_behalf_of_the_user_records_via() {
    // US-1 row 6
    let mut op = create(Some("i"), ItemType::Gesture, "T");
    let ItemOp::Create {
        on_behalf_of_user, ..
    } = &mut op
    else {
        unreachable!()
    };
    *on_behalf_of_user = true;
    let out = run(&[], &[], Actor::Module("plan"), std::slice::from_ref(&op)).unwrap();
    assert!(out.contains(&t("item/i", "creator", "\"user\"")));
    assert!(out.contains(&t("item/i", "via", "\"plan\"")));
    // only a module can create for the user
    assert_eq!(
        id_of(run(&[], &[], Actor::Pilot, &[op]).unwrap_err()),
        "item_invalid"
    );
}

#[test]
fn generated_ids_follow_the_seed_and_the_op_index() {
    let ops = [
        create(None, ItemType::Gesture, "a"),
        create(None, ItemType::Gesture, "b"),
    ];
    let out = run(&[], &[], Actor::Module("plan"), &ops).unwrap();
    let recs: Vec<_> = out.iter().map(|(r, _, _)| r.as_str()).collect();
    assert!(recs.contains(&"item/9785fb19-S-0") && recs.contains(&"item/9785fa19-S-1"));
    // an explicit id keeps the counter of the op, not of the creates
    let ops = [
        create(Some("x"), ItemType::Gesture, "a"),
        create(None, ItemType::Gesture, "b"),
    ];
    let out = run(&[], &[], Actor::Module("plan"), &ops).unwrap();
    assert!(out.iter().any(|(r, _, _)| r == "item/9785fa19-S-1"));
}

#[test]
fn create_refusals() {
    let m = Actor::Module("plan");
    let refused = |items: &[Item], actor, op| id_of(run(items, &[], actor, &[op]).unwrap_err());
    // rows 2, 3
    assert_eq!(
        refused(&[], m, create(Some("i"), ItemType::Gesture, "  ")),
        "item_invalid"
    );
    assert_eq!(
        refused(&[], m, create(Some("i"), ItemType::DatedCommitment, "T")),
        "item_invalid"
    );
    assert_eq!(
        refused(&[], m, create(Some(""), ItemType::Gesture, "T")),
        "item_invalid"
    );
    // row 5: creator outside the build
    assert_eq!(
        refused(
            &[],
            Actor::Module("ghost"),
            create(Some("i"), ItemType::Gesture, "T")
        ),
        "creator_invalid"
    );
    assert_eq!(
        refused(
            &[],
            Actor::Source(""),
            create(Some("i"), ItemType::Gesture, "T")
        ),
        "creator_invalid"
    );
    // the id is taken
    assert_eq!(
        refused(&[plan("i")], m, create(Some("i"), ItemType::Gesture, "T")),
        "item_invalid"
    );
    // parent rules apply at creation
    let mut op = create(Some("c"), ItemType::Gesture, "T");
    let ItemOp::Create { parent, .. } = &mut op else {
        unreachable!()
    };
    *parent = Some("P".into());
    assert_eq!(refused(&[], m, op.clone()), "parent_invalid");
    let grand = with(plan("P"), |i| i.parent = Some("G".into()));
    assert_eq!(refused(&[plan("G"), grand], m, op), "parent_invalid");
}

#[test]
fn closing_rule_through_set_status() {
    use StoredStatus::*;
    let g = agents("g");
    let ok = |items: &[Item], actor, to| run(items, &[], actor, &[status(&items[0].id, to)]);
    // 1 creator; 2 other module; 3 user item; 4 source; 5 other source; 6 pilot
    assert_eq!(
        ok(std::slice::from_ref(&g), Actor::Module("agents"), Done).unwrap(),
        vec![t("item/g", "status", DONE)]
    );
    assert_eq!(
        id_of(ok(std::slice::from_ref(&g), Actor::Module("plan"), Done).unwrap_err()),
        "actor_forbidden"
    );
    let u = it("u", Creator::User);
    assert_eq!(
        ok(&[u], Actor::Module("agents"), Done).unwrap(),
        vec![t("item/u", "status", DONE)]
    );
    let s = it("s", Creator::Source("x".into()));
    assert_eq!(
        ok(std::slice::from_ref(&s), Actor::Source("x"), Done).unwrap(),
        vec![t("item/s", "status", DONE)]
    );
    assert_eq!(
        id_of(ok(std::slice::from_ref(&s), Actor::Source("y"), Done).unwrap_err()),
        "actor_forbidden"
    );
    assert_eq!(
        ok(&[s], Actor::Pilot, Done).unwrap(),
        vec![t("item/s", "status", DONE)]
    );
    // active to deleted
    assert_eq!(
        ok(std::slice::from_ref(&g), Actor::Module("agents"), Deleted).unwrap(),
        vec![t("item/g", "status", "\"deleted\"")]
    );
    // 7 reopen
    let d = with(g.clone(), |i| i.stored = Done);
    assert_eq!(
        ok(std::slice::from_ref(&d), Actor::Module("agents"), Active).unwrap(),
        vec![t("item/g", "status", ACTIVE)]
    );
    assert_eq!(
        ok(std::slice::from_ref(&d), Actor::Pilot, Active).unwrap(),
        vec![t("item/g", "status", ACTIVE)]
    );
    // done to deleted (D-7)
    assert_eq!(
        ok(std::slice::from_ref(&d), Actor::Module("agents"), Deleted).unwrap(),
        vec![t("item/g", "status", "\"deleted\"")]
    );
    assert_eq!(
        id_of(ok(std::slice::from_ref(&d), Actor::Module("plan"), Deleted).unwrap_err()),
        "actor_forbidden"
    );
    // 7b deleted is final, pilot included; same status is not a transition
    let x = with(g.clone(), |i| i.stored = Deleted);
    for a in [Actor::Module("agents"), Actor::Pilot] {
        assert_eq!(
            id_of(ok(std::slice::from_ref(&x), a, Active).unwrap_err()),
            "status_final"
        );
        assert_eq!(
            id_of(ok(std::slice::from_ref(&x), a, Done).unwrap_err()),
            "status_final"
        );
    }
    assert_eq!(
        ok(std::slice::from_ref(&x), Actor::Pilot, Deleted).unwrap(),
        vec![]
    );
    assert_eq!(
        id_of(ok(&[x], Actor::Module("plan"), Active).unwrap_err()),
        "actor_forbidden"
    );
    // same status: success, no write
    assert_eq!(
        ok(std::slice::from_ref(&g), Actor::Module("agents"), Active).unwrap(),
        vec![]
    );
    assert_eq!(ok(&[d], Actor::Module("agents"), Done).unwrap(), vec![]);
    assert_eq!(
        id_of(ok(&[g], Actor::Module("plan"), Active).unwrap_err()),
        "actor_forbidden"
    );
    // 9 unknown id
    let e = run(&[], &[], Actor::Pilot, &[status("zz", Done)]).unwrap_err();
    assert_eq!(id_of(e), "item_not_found");
}

#[test]
fn edit_rule_through_update() {
    let g = agents("g");
    // 8 other module; 9 creator; 10 user item by another module; 10b by its via module
    let e = run(
        std::slice::from_ref(&g),
        &[],
        Actor::Module("plan"),
        &[update("g", Some("n"), None)],
    )
    .unwrap_err();
    assert_eq!(id_of(e), "actor_forbidden");
    let out = run(
        std::slice::from_ref(&g),
        &[],
        Actor::Module("agents"),
        &[update("g", Some("n"), None)],
    )
    .unwrap();
    assert_eq!(out, vec![t("item/g", "title", "\"n\"")]);
    let u = with(it("u", Creator::User), |i| i.via = Some("plan".into()));
    let e = run(
        std::slice::from_ref(&u),
        &[],
        Actor::Module("agents"),
        &[update("u", Some("n"), None)],
    )
    .unwrap_err();
    assert_eq!(id_of(e), "actor_forbidden");
    let out = run(
        std::slice::from_ref(&u),
        &[],
        Actor::Module("plan"),
        &[update("u", None, Some(Some("2026-01-02")))],
    )
    .unwrap();
    assert_eq!(out, vec![t("item/u", "due", "\"2026-01-02\"")]);
    assert_eq!(
        run(&[u], &[], Actor::Pilot, &[update("u", Some("p"), None)])
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn update_validates_the_result_and_skips_no_change() {
    let m = Actor::Module("agents");
    let dated = with(agents("g"), |i| {
        i.kind = ItemType::DatedCommitment;
        i.due = Some("2026-01-01".into());
    });
    // row 4: clearing the due date of a dated item
    let e = run(
        std::slice::from_ref(&dated),
        &[],
        m,
        &[update("g", None, Some(None))],
    )
    .unwrap_err();
    assert_eq!(id_of(e), "item_invalid");
    let e = run(&[agents("g")], &[], m, &[update("g", Some(" "), None)]).unwrap_err();
    assert_eq!(id_of(e), "item_invalid");
    // type change to dated without due
    let to_dated = ItemOp::Update {
        id: "g".into(),
        title: None,
        kind: Some(ItemType::DatedCommitment),
        due: None,
    };
    assert_eq!(
        id_of(run(&[agents("g")], &[], m, &[to_dated]).unwrap_err()),
        "item_invalid"
    );
    // type change with due in the same op
    let both = ItemOp::Update {
        id: "g".into(),
        title: None,
        kind: Some(ItemType::DatedCommitment),
        due: Some(Some("2026-02-02".into())),
    };
    let out = run(&[agents("g")], &[], m, &[both]).unwrap();
    assert_eq!(
        out,
        vec![
            t("item/g", "due", "\"2026-02-02\""),
            t("item/g", "type", "\"dated_commitment\"")
        ]
    );
    // clearing a due date of a non-dated item writes an empty text
    let with_due = with(agents("g"), |i| i.due = Some("2026-01-01".into()));
    let out = run(&[with_due], &[], m, &[update("g", None, Some(None))]).unwrap();
    assert_eq!(out, vec![t("item/g", "due", "\"\"")]);
    // same values: nothing
    let out = run(
        &[dated],
        &[],
        m,
        &[update("g", Some("t"), Some(Some("2026-01-01")))],
    )
    .unwrap();
    assert_eq!(out, vec![]);
    assert_eq!(
        id_of(run(&[], &[], m, &[update("g", Some("x"), None)]).unwrap_err()),
        "item_not_found"
    );
}

#[test]
fn recipient_and_parent_follow_the_edit_rule() {
    let m = Actor::Module("agents");
    let set = |to| ItemOp::SetRecipient { id: "g".into(), to };
    let out = run(&[agents("g")], &[], m, &[set(Recipient::Agent)]).unwrap();
    assert_eq!(out, vec![t("item/g", "recipient", "\"agent\"")]);
    assert_eq!(
        run(&[agents("g")], &[], m, &[set(Recipient::Pilot)]).unwrap(),
        vec![]
    );
    let e = run(
        &[agents("g")],
        &[],
        Actor::Module("plan"),
        &[set(Recipient::Agent)],
    )
    .unwrap_err();
    assert_eq!(id_of(e), "actor_forbidden");
    let parent = |p: Option<&str>| ItemOp::SetParent {
        id: "g".into(),
        parent: p.map(Into::into),
    };
    let items = [agents("g"), agents("P")];
    assert_eq!(
        run(&items, &[], m, &[parent(Some("P"))]).unwrap(),
        vec![t("item/g", "parent", "\"P\"")]
    );
    assert_eq!(
        id_of(run(&items, &[], Actor::Module("plan"), &[parent(Some("P"))]).unwrap_err()),
        "actor_forbidden"
    );
    // clearing
    let child = with(agents("g"), |i| i.parent = Some("P".into()));
    assert_eq!(
        run(&[child.clone(), agents("P")], &[], m, &[parent(None)]).unwrap(),
        vec![t("item/g", "parent", "\"\"")]
    );
    assert_eq!(run(&items, &[], m, &[parent(None)]).unwrap(), vec![]);
    assert_eq!(
        run(&[child.clone(), agents("P")], &[], m, &[parent(Some("P"))]).unwrap(),
        vec![]
    );
    // matrix US-3: grandparent, parent of a parent, self, missing parent
    let l = agents("g");
    let p = with(agents("P"), |i| i.parent = Some("G".into()));
    for (its, who) in [
        (vec![l.clone(), p, agents("G")], "grandparent"),
        (
            vec![
                with(agents("g"), |i| i.parent = None),
                agents("P"),
                with(agents("k"), |i| i.parent = Some("g".into())),
            ],
            "parent of a parent",
        ),
        (vec![l.clone()], "missing"),
    ] {
        let e = run(&its, &[], m, &[parent(Some("P"))]).unwrap_err();
        assert_eq!(id_of(e), "parent_invalid", "{who}");
    }
    assert_eq!(
        id_of(run(&[l], &[], m, &[parent(Some("g"))]).unwrap_err()),
        "parent_invalid"
    );
    assert_eq!(
        id_of(run(&[], &[], m, &[parent(Some("P"))]).unwrap_err()),
        "item_not_found"
    );
}

fn edge_changes(from: &str, to: &str, retired: &str) -> Out {
    let r = format!("edge/{}", edge_id("blocks", from, to));
    vec![
        t(&r, "from", &format!("\"{from}\"")),
        t(&r, "name", "\"blocks\""),
        t(&r, "retired", retired),
        t(&r, "to", &format!("\"{to}\"")),
    ]
}

#[test]
fn add_edge_matrix() {
    let its = [plan("A"), plan("B"), plan("C")];
    let m = Actor::Module("plan");
    assert_eq!(
        run(&its, &[], m, &[add("A", "B")]).unwrap(),
        edge_changes("A", "B", "0")
    );
    // same edge twice in one call, and already stored: one record, no second write
    assert_eq!(
        run(&its, &[], m, &[add("A", "B"), add("A", "B")]).unwrap(),
        edge_changes("A", "B", "0")
    );
    assert_eq!(
        run(&its, &[edge("A", "B")], m, &[add("A", "B")]).unwrap(),
        vec![]
    );
    let loops = |items: &[Item], es: &[Edge], from, to| {
        id_of(run(items, es, m, &[add(from, to)]).unwrap_err())
    };
    // rows 5, 6, and an op in the same call closing a loop
    assert_eq!(loops(&its, &[edge("A", "B")], "B", "A"), "edge_loop");
    assert_eq!(loops(&its, &[], "A", "A"), "edge_loop");
    let e = run(&its, &[], m, &[add("A", "B"), add("B", "C"), add("C", "A")]).unwrap_err();
    assert_eq!(id_of(e), "edge_loop");
    // row 9 knowledge end, unknown ends, other name
    let k = with(plan("K"), |i| i.kind = ItemType::Knowledge);
    let with_k = [plan("A"), k];
    assert_eq!(loops(&with_k, &[], "K", "A"), "edge_invalid");
    assert_eq!(loops(&with_k, &[], "A", "K"), "edge_invalid");
    assert_eq!(loops(&its, &[], "A", "Z"), "item_not_found");
    assert_eq!(loops(&its, &[], "Z", "A"), "item_not_found");
    let named = ItemOp::AddEdge {
        name: "relates".into(),
        from: "A".into(),
        to: "B".into(),
    };
    assert_eq!(
        id_of(run(&its, &[], m, &[named]).unwrap_err()),
        "edge_invalid"
    );
}

#[test]
fn source_actor_accepts_loops_and_cannot_unretire() {
    let its = [plan("A"), plan("B")];
    let s = Actor::Source("x");
    // a received loop is reported, not refused
    assert_eq!(
        run(&its, &[edge("A", "B")], s, &[add("B", "A")]).unwrap(),
        edge_changes("B", "A", "0")
    );
    // PROP-STA1-2: reasserting a retired edge changes nothing
    assert_eq!(
        run(&its, &[retired("A", "B")], s, &[add("A", "B")]).unwrap(),
        vec![]
    );
    // any other actor adding it back un-retires it
    let out = run(
        &its,
        &[retired("A", "B")],
        Actor::Module("plan"),
        &[add("A", "B")],
    )
    .unwrap();
    assert_eq!(
        out,
        vec![t(
            &format!("edge/{}", edge_id("blocks", "A", "B")),
            "retired",
            "0"
        )]
    );
    // and the loop check still applies to that actor
    let e = run(
        &its,
        &[retired("B", "A"), edge("A", "B")],
        Actor::Module("plan"),
        &[add("B", "A")],
    )
    .unwrap_err();
    assert_eq!(id_of(e), "edge_loop");
}

#[test]
fn retire_and_restore() {
    let its = [plan("A"), plan("B")];
    let id = edge_id("blocks", "A", "B");
    let retire = ItemOp::RetireEdge { id: id.clone() };
    let restore = ItemOp::RestoreEdge { id: id.clone() };
    let rec = format!("edge/{id}");
    for (actor, who) in [
        (Actor::Module("plan"), "module:plan"),
        (Actor::Pilot, "pilot"),
        (Actor::Foundation, "arbitre"),
        (Actor::Source("x"), "source:x"),
    ] {
        let out = run(
            &its,
            &[edge("A", "B")],
            actor,
            std::slice::from_ref(&retire),
        )
        .unwrap();
        assert_eq!(
            out,
            vec![
                t(&rec, "retired", "1"),
                t(&rec, "retired_by", &format!("\"{who}\""))
            ]
        );
    }
    // already retired / not retired: nothing
    assert_eq!(
        run(
            &its,
            &[retired("A", "B")],
            Actor::Pilot,
            std::slice::from_ref(&retire)
        )
        .unwrap(),
        vec![]
    );
    assert_eq!(
        run(
            &its,
            &[edge("A", "B")],
            Actor::Pilot,
            std::slice::from_ref(&restore)
        )
        .unwrap(),
        vec![]
    );
    // restore
    let out = run(
        &its,
        &[retired("A", "B")],
        Actor::Foundation,
        std::slice::from_ref(&restore),
    )
    .unwrap();
    assert_eq!(out, vec![t(&rec, "retired", "0")]);
    let e = run(
        &its,
        &[retired("A", "B")],
        Actor::Source("x"),
        std::slice::from_ref(&restore),
    )
    .unwrap_err();
    assert_eq!(id_of(e), "actor_forbidden");
    // row 12: restore closes a loop
    let es = [edge("B", "A"), retired("A", "B")];
    assert_eq!(
        id_of(run(&its, &es, Actor::Foundation, &[restore]).unwrap_err()),
        "edge_loop"
    );
    // unknown edge
    for op in [
        ItemOp::RetireEdge { id: "nope".into() },
        ItemOp::RestoreEdge { id: "nope".into() },
    ] {
        assert_eq!(
            id_of(run(&its, &[], Actor::Pilot, &[op]).unwrap_err()),
            "edge_not_found"
        );
    }
}

#[test]
fn choose_is_the_pilots() {
    let d = with(agents("d"), |i| {
        i.kind = ItemType::PendingDecision;
        i.options = vec![("a".into(), "Alpha".into()), ("b".into(), "Beta".into())];
    });
    let choose = |o: &str| ItemOp::Choose {
        id: "d".into(),
        option: o.into(),
    };
    let out = run(std::slice::from_ref(&d), &[], Actor::Pilot, &[choose("b")]).unwrap();
    assert_eq!(
        out,
        vec![t("item/d", "chosen", "\"b\""), t("item/d", "status", DONE)]
    );
    // row 11
    for a in [
        Actor::Module("agents"),
        Actor::Foundation,
        Actor::Source("x"),
    ] {
        assert_eq!(
            id_of(run(std::slice::from_ref(&d), &[], a, &[choose("a")]).unwrap_err()),
            "actor_forbidden"
        );
    }
    assert_eq!(
        id_of(run(std::slice::from_ref(&d), &[], Actor::Pilot, &[choose("zz")]).unwrap_err()),
        "option_invalid"
    );
    assert_eq!(
        id_of(run(&[], &[], Actor::Pilot, &[choose("a")]).unwrap_err()),
        "item_not_found"
    );
    let gone = with(d, |i| i.stored = StoredStatus::Deleted);
    assert_eq!(
        id_of(run(&[gone], &[], Actor::Pilot, &[choose("a")]).unwrap_err()),
        "status_final"
    );
}

#[test]
fn an_op_sees_the_ones_before_it() {
    let m = Actor::Module("plan");
    let ops = [
        create(Some("a"), ItemType::Gesture, "A"),
        create(Some("b"), ItemType::Gesture, "B"),
        add("a", "b"),
        status("a", StoredStatus::Done),
    ];
    let out = run(&[], &[], m, &ops).unwrap();
    assert!(
        out.iter()
            .any(|(r, f, v)| r == "item/a" && f == "status" && v == DONE)
    );
    assert!(out.contains(&edge_changes("a", "b", "0")[0]));
    // a loop made of two ops of one call
    let ops = [
        create(Some("a"), ItemType::Gesture, "A"),
        create(Some("b"), ItemType::Gesture, "B"),
        add("a", "b"),
        add("b", "a"),
    ];
    assert_eq!(id_of(run(&[], &[], m, &ops).unwrap_err()), "edge_loop");
}

// --- apply_items on a simulated store ---

const D: u128 = 7;

fn store() -> SimStore {
    SimStore::new(DeviceId::from_u128(D))
}

fn view<'a>(s: &'a SimStore, m: &'static str, c: &'a SimClock) -> ModuleStore<'a, SimStore> {
    ModuleStore::new(s, m, Author::CliUser, c)
}

fn note(k: &str) -> (String, String, Change) {
    ("note".into(), k.into(), Change::field("v", k.as_bytes()))
}

fn put(v: &ModuleStore<'_, SimStore>, id: &str) -> Result<Vec<Write>, ItemApplyError> {
    ready(v.apply_items(&[note(id)], &[create(Some(id), ItemType::Gesture, "T")]))
}

fn all_writes(s: &SimStore) -> usize {
    ready(s.writes_since(Position::START)).unwrap().len()
}

#[test]
fn item_and_extension_are_written_together() {
    // US-7 row 1
    let (s, c) = (store(), SimClock::new(5_000));
    let a = view(&s, "agents", &c);
    let writes = put(&a, "i1").unwrap();
    assert_eq!(writes.len(), 6); // 1 note + 5 item fields
    assert_eq!(writes[0].record.module, "agents");
    let i = ready(a.item("i1")).unwrap().unwrap();
    assert_eq!(
        (&i.creator, i.title.as_str(), i.stored),
        (&Creator::Module("agents".into()), "T", StoredStatus::Active)
    );
    assert_eq!(ready(a.records("note")).unwrap().len(), 1);
    assert_eq!(ready(a.item("nope")).unwrap(), None);
    // every module sees the same item
    let p = view(&s, "plan", &c);
    assert_eq!(ready(p.item("i1")).unwrap(), Some(i.clone()));
    assert_eq!(ready(p.items()).unwrap(), (vec![i], vec![]));
    // the author of the view stamps the writes
    assert!(writes.iter().all(|w| w.author == Author::CliUser));
}

#[test]
fn a_refused_second_op_writes_nothing() {
    // US-7 row 2
    let (s, c) = (store(), SimClock::new(5_000));
    let a = view(&s, "agents", &c);
    let ops = [
        create(Some("i1"), ItemType::Gesture, "T"),
        status("zz", StoredStatus::Done),
    ];
    let e = ready(a.apply_items(&[note("k")], &ops)).unwrap_err();
    let ItemApplyError::Refused(e) = e else {
        panic!("{e:?}")
    };
    assert_eq!(e.id(), "item_not_found");
    assert_eq!(all_writes(&s), 0);
}

#[test]
fn a_crash_leaves_both_or_none() {
    // US-7 row 3, PROP-STA1-3
    let (s, c) = (store(), SimClock::new(5_000));
    let a = view(&s, "agents", &c);
    s.crash_next_write();
    let e = put(&a, "i1").unwrap_err();
    assert!(
        matches!(
            e,
            ItemApplyError::Apply(ApplyError::Store(StoreError::Unavailable(_)))
        ),
        "{e:?}"
    );
    s.reopen();
    assert_eq!(all_writes(&s), 0);
    put(&a, "i1").unwrap();
    assert_eq!(all_writes(&s), 6);
}

#[test]
fn a_full_store_takes_both_or_none() {
    // A split into two applies would keep the note: 1 write + 1 commit fit in 6 units
    let (s, c) = (store(), SimClock::new(5_000));
    let a = view(&s, "agents", &c);
    s.full_after(6);
    let e = put(&a, "i1").unwrap_err();
    assert!(
        matches!(
            e,
            ItemApplyError::Apply(ApplyError::Store(StoreError::StorageFull))
        ),
        "{e:?}"
    );
    assert_eq!(all_writes(&s), 0);
    s.full_after(7);
    put(&a, "i1").unwrap();
    assert_eq!(all_writes(&s), 6);
}

#[test]
fn a_module_acts_as_itself() {
    let (s, c) = (store(), SimClock::new(5_000));
    put(&view(&s, "agents", &c), "g").unwrap();
    let plan = view(&s, "plan", &c);
    let e = ready(plan.apply_items(&[], &[status("g", StoredStatus::Done)])).unwrap_err();
    assert!(
        matches!(&e, ItemApplyError::Refused(x) if x.id() == "actor_forbidden"),
        "{e:?}"
    );
    assert_eq!(all_writes(&s), 6);
    // for the user, with `via`
    let mut op = create(Some("u"), ItemType::Gesture, "U");
    let ItemOp::Create {
        on_behalf_of_user, ..
    } = &mut op
    else {
        unreachable!()
    };
    *on_behalf_of_user = true;
    ready(plan.apply_items(&[], &[op])).unwrap();
    let u = ready(plan.item("u")).unwrap().unwrap();
    assert_eq!((u.creator, u.via.as_deref()), (Creator::User, Some("plan")));
    // another module closes the user item
    ready(view(&s, "agents", &c).apply_items(&[], &[status("u", StoredStatus::Done)])).unwrap();
}

#[test]
fn generated_ids_are_stable_across_copies() {
    // D-3
    let ids: Vec<_> = (0..2)
        .map(|_| {
            let (s, c) = (store(), SimClock::new(5_000));
            let v = view(&s, "agents", &c);
            ready(v.apply_items(&[], &[create(None, ItemType::Gesture, "T")])).unwrap();
            ready(v.items()).unwrap().0.remove(0).id
        })
        .collect();
    assert_eq!(ids[0], ids[1]);
    // fresh clock, instant 5000: the reserved stamp is (5000, 0) (ST-106 RG-106-1.2)
    let seed = format!("{}-5000-0", DeviceId::from_u128(D).hex());
    assert!(ids[0].ends_with(&format!("-{seed}-0")), "{}", ids[0]);
}

#[test]
fn generated_ids_differ_from_their_first_characters() {
    // D-8: the ids of two creations at the same device, different instants or indexes.
    let ids: Vec<_> = (0..40)
        .map(|k| {
            let (s, c) = (store(), SimClock::new(5_000 + k));
            let v = view(&s, "agents", &c);
            ready(v.apply_items(&[], &[create(None, ItemType::Gesture, "T")])).unwrap();
            ready(v.items()).unwrap().0.remove(0).id
        })
        .collect();
    let heads: std::collections::BTreeSet<_> = ids.iter().map(|i| &i[..6]).collect();
    assert_eq!(heads.len(), ids.len(), "{ids:?}");
}

#[test]
fn update_does_not_look_at_the_status() {
    // D-9: the module owns "a finished item is not edited"; core checks who and validity.
    let d = with(agents("g"), |i| i.stored = StoredStatus::Done);
    let out = run(
        &[d],
        &[],
        Actor::Module("agents"),
        &[update("g", Some("T2"), None)],
    )
    .unwrap();
    assert_eq!(out, vec![t("item/g", "title", "\"T2\"")]);
}

#[test]
fn whole_store_apply_with_pilot_and_source_actors() {
    let (s, c) = (store(), SimClock::new(5_000));
    put(&view(&s, "agents", &c), "g").unwrap();
    let user_op = |o| {
        ready(apply_items(
            &s,
            &c,
            Author::UiUser,
            Actor::Pilot,
            vec![],
            &[o],
            &BUILD,
        ))
    };
    // the pilot closes it
    let w = user_op(status("g", StoredStatus::Done)).unwrap();
    assert_eq!((w.len(), w[0].author), (1, Author::UiUser));
    // a source reasserting a retired edge: no write at all
    put(&view(&s, "agents", &c), "h").unwrap();
    let on = |a, o| ready(apply_items(&s, &c, Author::System, a, vec![], &[o], &BUILD));
    on(Actor::Foundation, add("g", "h")).unwrap();
    let id = edge_id("blocks", "g", "h");
    on(Actor::Foundation, ItemOp::RetireEdge { id }).unwrap();
    let before = all_writes(&s);
    assert_eq!(on(Actor::Source("x"), add("g", "h")).unwrap(), vec![]);
    assert_eq!(all_writes(&s), before);
    let (edges, bad) = ready(read_edges(&s)).unwrap();
    assert_eq!((edges.len(), bad.len(), edges[0].retired), (1, 0, true));
    assert_eq!(edges[0].retired_by.as_deref(), Some("arbitre"));
}

#[test]
fn bad_stored_records_are_listed_by_the_view() {
    let (s, c) = (store(), SimClock::new(5_000));
    let bad = LocalChange {
        record: rec("item", "bad"),
        change: Change::field("title", b"\"\""),
        author: Author::System,
    };
    ready(s.apply_local(1, &[bad])).unwrap();
    let v = view(&s, "agents", &c);
    put(&v, "ok").unwrap();
    let (items, listed) = ready(v.items()).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].record, rec("item", "bad"));
    assert_eq!(ready(v.item("bad")).unwrap(), None);
    let (edges, bad_edges) = ready(v.edges()).unwrap();
    assert_eq!((edges, bad_edges), (vec![], vec![]));
}

#[test]
fn view_reads_edges() {
    let (s, c) = (store(), SimClock::new(5_000));
    let v = view(&s, "agents", &c);
    ready(v.apply_items(
        &[],
        &[
            create(Some("a"), ItemType::Gesture, "A"),
            create(Some("b"), ItemType::Gesture, "B"),
            add("a", "b"),
        ],
    ))
    .unwrap();
    let (edges, bad) = ready(v.edges()).unwrap();
    assert_eq!(bad, vec![]);
    assert_eq!(edges, vec![edge("a", "b")]);
}
#[test]
fn two_creates_same_now_get_two_ids() {
    let (s, c) = (store(), SimClock::new(5_000));
    let v = view(&s, "agents", &c);
    for title in ["A", "B"] {
        ready(v.apply_items(&[], &[create(None, ItemType::Gesture, title)])).unwrap();
    }
    let ids: Vec<_> = ready(v.items())
        .unwrap()
        .0
        .into_iter()
        .map(|i| i.id)
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
}

#[test]
fn same_seed_same_id() {
    let seed = seed(DeviceId::from_u128(D), support::stamp(5_000, 3, D));
    assert_eq!(seed, format!("{}-5000-3", DeviceId::from_u128(D).hex()));
    assert_eq!(item_id(&seed, 0), item_id(&seed, 0));
    assert_ne!(item_id(&seed, 0), item_id(&seed, 1));
    assert!(item_id(&seed, 1).ends_with(&format!("-{seed}-1")));
}
