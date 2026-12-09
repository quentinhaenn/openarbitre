//! ST-A1 T-2: item shape, validity, derived status, closing and edit rules, record decoding
//! (specs RG-STA1-1.1 to 1.9, 4.1, 6.1, 6.2; matrices US-1, US-4, US-6).
mod support;

use arbitre_core::*;
use support::items::*;
use support::stamp;

fn module(m: &str) -> Creator {
    Creator::Module(m.into())
}

#[test]
fn names_round_trip_with_literal_texts() {
    for (t, s) in [
        (ItemType::Gesture, "gesture"),
        (ItemType::PendingDecision, "pending_decision"),
        (ItemType::DatedCommitment, "dated_commitment"),
        (ItemType::Knowledge, "knowledge"),
    ] {
        assert_eq!((t.as_str(), ItemType::parse(s)), (s, Some(t)));
    }
    for (t, s) in [
        (StoredStatus::Active, "active"),
        (StoredStatus::Done, "done"),
        (StoredStatus::Deleted, "deleted"),
    ] {
        assert_eq!((t.as_str(), StoredStatus::parse(s)), (s, Some(t)));
    }
    for (t, s) in [(Recipient::Pilot, "pilot"), (Recipient::Agent, "agent")] {
        assert_eq!((t.as_str(), Recipient::parse(s)), (s, Some(t)));
    }
    assert_eq!(ItemType::parse("Gesture"), None);
    assert_eq!(StoredStatus::parse("unknown"), None);
    assert_eq!(Recipient::parse(""), None);
}

#[test]
fn creator_texts() {
    for (c, s) in [
        (module("plan"), "plan"),
        (Creator::User, "user"),
        (Creator::Foundation, "arbitre"),
        (Creator::Source("jira".into()), "source:jira"),
    ] {
        assert_eq!((c.as_text().as_str(), Creator::parse(s)), (s, Some(c)));
    }
    assert_eq!(Creator::parse(""), None);
    assert_eq!(Creator::parse("source:"), None);
}

#[test]
fn validity_matrix_rows_2_3_and_the_good_cases() {
    assert_eq!(valid(&plan("a")), Ok(()));
    let blank = with(plan("a"), |i| i.title = "  \t".into());
    assert_eq!(err_id(valid(&blank)), "item_invalid");
    let dated = with(plan("a"), |i| i.kind = ItemType::DatedCommitment);
    assert_eq!(err_id(valid(&dated)), "item_invalid");
    let dated_ok = with(dated, |i| i.due = Some("2026-12-31".into()));
    assert_eq!(valid(&dated_ok), Ok(()));
    let blank_due = with(dated_ok, |i| i.due = Some(String::new()));
    assert_eq!(err_id(valid(&blank_due)), "item_invalid");
}

#[test]
fn work_predicate() {
    assert!(is_work(&plan("a")));
    for k in [ItemType::PendingDecision, ItemType::DatedCommitment] {
        assert!(is_work(&with(plan("a"), |i| i.kind = k)));
    }
    assert!(!is_work(&with(plan("a"), |i| i.kind = ItemType::Knowledge)));
}

fn src(id: &str) -> Item {
    it(id, Creator::Source("s".into()))
}

fn fresh(last_ok: Option<u64>) -> SourceFreshness {
    SourceFreshness {
        last_ok,
        last_attempt_failed: false,
        max_age: 600_000,
        removed: false,
    }
}

#[test]
fn derived_status_matrix() {
    use ItemStatus::*;
    let (now, active) = (10_000_000, Stored(StoredStatus::Active));
    // 1 fresh, 3 exactly max (stored), 2 one ms too old (unknown)
    assert_eq!(
        status(&src("a"), Some(&fresh(Some(now - 60_000))), now),
        active
    );
    assert_eq!(
        status(&src("a"), Some(&fresh(Some(now - 600_000))), now),
        active
    );
    assert_eq!(
        status(&src("a"), Some(&fresh(Some(now - 600_001))), now),
        Unknown
    );
    // 4 failed, 5 removed, no last_ok
    let failed = SourceFreshness {
        last_attempt_failed: true,
        ..fresh(Some(now))
    };
    let removed = SourceFreshness {
        removed: true,
        ..fresh(Some(now))
    };
    assert_eq!(status(&src("a"), Some(&failed), now), Unknown);
    assert_eq!(status(&src("a"), Some(&removed), now), Unknown);
    assert_eq!(status(&src("a"), Some(&fresh(None)), now), Unknown);
    // last_ok in the future: not stale
    assert_eq!(status(&src("a"), Some(&fresh(Some(now + 5))), now), active);
    // no freshness given for a source item: unknown; for a plain item: stored
    assert_eq!(status(&src("a"), None, now), Unknown);
    assert_eq!(status(&plan("a"), None, now), active);
    assert_eq!(status(&plan("a"), Some(&failed), now), active);
    // 6 done source item, stale: done
    let done_src = with(src("a"), |i| i.stored = StoredStatus::Done);
    assert_eq!(
        status(&done_src, Some(&failed), now),
        Stored(StoredStatus::Done)
    );
    let deleted_src = with(src("a"), |i| i.stored = StoredStatus::Deleted);
    assert_eq!(
        status(&deleted_src, None, now),
        Stored(StoredStatus::Deleted)
    );
}

#[test]
fn closing_rule_matrix() {
    use Actor::*;
    let agents = it("g", module("agents"));
    let user = it("u", Creator::User);
    let source = src("s1");
    let own = it("f", Creator::Foundation);
    // 1 creator, 2 another module, 3 any module on a user item, 4 its source, 5 another source
    assert!(may_set_status(&agents, Module("agents")));
    assert!(!may_set_status(&agents, Module("plan")));
    assert!(may_set_status(&user, Module("agents")));
    assert!(may_set_status(&source, Source("s")));
    assert!(!may_set_status(&source, Source("other")));
    assert!(!may_set_status(&source, Module("s")));
    // 6 the pilot closes anything; the foundation only its own
    for i in [&agents, &user, &source, &own] {
        assert!(may_set_status(i, Pilot), "{}", i.id);
    }
    assert!(may_set_status(&own, Foundation));
    assert!(!may_set_status(&agents, Foundation));
    assert!(!may_set_status(&user, Foundation));
    assert!(!may_set_status(&own, Module("agents")));
    assert!(!may_set_status(&agents, Source("agents")));
}

#[test]
fn edit_rule_matrix() {
    use Actor::*;
    let agents = it("g", module("agents"));
    let user = with(it("u", Creator::User), |i| i.via = Some("plan".into()));
    let bare_user = it("u2", Creator::User);
    let source = src("s1");
    let own = it("f", Creator::Foundation);
    assert!(may_edit(&agents, Module("agents")));
    assert!(!may_edit(&agents, Module("plan"))); // row 8
    // rows 10, 10b: only the module that created it for the user
    assert!(may_edit(&user, Module("plan")));
    assert!(!may_edit(&user, Module("agents")));
    assert!(!may_edit(&bare_user, Module("agents")));
    assert!(may_edit(&source, Source("s")));
    assert!(!may_edit(&source, Source("t")));
    assert!(!may_edit(&source, Module("s")));
    assert!(may_edit(&own, Foundation));
    assert!(!may_edit(&agents, Foundation));
    for i in [&agents, &user, &bare_user, &source, &own] {
        assert!(may_edit(i, Pilot));
    }
}

fn one(fields: &[(&str, &str)]) -> (Vec<Item>, Vec<BadRecord>) {
    decode_items(&[stored("item", "x", 5, fields)])
}

#[test]
fn decodes_a_good_record_field_by_field() {
    let fields = [
        ("title", "\"T\\\"x\""),
        ("type", "\"dated_commitment\""),
        ("status", "\"done\""),
        ("creator", "\"user\""),
        ("via", "\"plan\""),
        ("recipient", "\"agent\""),
        ("origin_object", "\"o1\""),
        ("parent", "\"p\""),
        ("due", "\"2026-12-31\""),
        ("options", "[[\"a\",\"Alpha\"],[\"b\",\"Beta\"]]"),
        ("chosen", "\"a\""),
    ];
    let (items, bad) = one(&fields);
    assert_eq!(bad, vec![]);
    assert_eq!(
        items,
        vec![Item {
            id: "x".into(),
            created: stamp(5, 0, 1),
            via: Some("plan".into()),
            title: "T\"x".into(),
            kind: ItemType::DatedCommitment,
            stored: StoredStatus::Done,
            creator: Creator::User,
            origin_object: Some("o1".into()),
            recipient: Recipient::Agent,
            parent: Some("p".into()),
            due: Some("2026-12-31".into()),
            options: vec![("a".into(), "Alpha".into()), ("b".into(), "Beta".into())],
            chosen: Some("a".into()),
        }]
    );
}

#[test]
fn minimal_record_has_absent_optionals_and_empty_text_means_none() {
    let (items, bad) = one(&GOOD);
    assert_eq!(bad, vec![]);
    let i = &items[0];
    assert_eq!(
        (&i.via, &i.origin_object, &i.parent, &i.due),
        (&None, &None, &None, &None)
    );
    assert_eq!((i.options.len(), &i.chosen), (0, &None));
    let cleared = good_with("due", "\"\"");
    assert_eq!(one(&cleared).0[0].due, None);
    // `via` only means something with creator `user`
    let via = good_with("via", "\"plan\"");
    assert_eq!(one(&via).0[0].via, None);
}

#[test]
fn bad_records_are_listed_with_a_reason_and_skipped() {
    // matrix US-1 row 10 and the other cases of RG-STA1-1.6
    let cases: Vec<(&str, Vec<(&str, &str)>)> = vec![
        ("blank title", good_with("title", "\" \"")),
        ("unknown type", good_with("type", "\"thing\"")),
        ("unknown status", good_with("status", "\"gone\"")),
        ("unknown recipient", good_with("recipient", "\"all\"")),
        ("not JSON", good_with("title", "plain")),
        ("title not a string", good_with("title", "3")),
        ("bad creator", good_with("creator", "\"source:\"")),
        ("bad options", good_with("options", "[[\"a\"]]")),
        (
            "missing status",
            GOOD.iter()
                .copied()
                .filter(|(n, _)| *n != "status")
                .collect(),
        ),
        (
            "missing creator",
            GOOD.iter()
                .copied()
                .filter(|(n, _)| *n != "creator")
                .collect(),
        ),
    ];
    for (what, fields) in cases {
        let good = stored("item", "ok", 1, &GOOD);
        let bad = stored("item", "bad", 2, &fields);
        let (items, listed) = decode_items(&[bad, good]);
        assert_eq!(items.len(), 1, "{what}");
        assert_eq!(items[0].id, "ok", "{what}");
        assert_eq!(listed.len(), 1, "{what}");
        assert_eq!(listed[0].record, rec("item", "bad"), "{what}");
        assert!(!listed[0].reason.is_empty(), "{what}");
    }
}

#[test]
fn a_deleted_record_is_neither_item_nor_bad() {
    let (r, mut st) = stored("item", "x", 1, &GOOD);
    st.status = Status::Deleted(st.fields.values().next().unwrap().clone());
    assert_eq!(decode_items(&[(r, st)]), (vec![], vec![]));
}

#[test]
fn items_come_in_creation_order_then_id() {
    // D-4: created = stamp of the creator field
    let recs = [
        stored("item", "b", 7, &GOOD),
        stored("item", "c", 3, &GOOD),
        stored("item", "a", 7, &GOOD),
    ];
    let ids: Vec<_> = decode_items(&recs).0.into_iter().map(|i| i.id).collect();
    assert_eq!(ids, ["c", "a", "b"]);
    // later edits of other fields do not move it
    let (r, mut st) = stored("item", "z", 1, &GOOD);
    let title = st.fields.get_mut(&Field("title".into())).unwrap();
    title.stamp = stamp(99, 0, 1);
    let late = decode_items(&[(r, st), stored("item", "m", 5, &GOOD)]);
    assert_eq!(late.0[0].id, "z");
    assert_eq!(late.0[0].created, stamp(1, 0, 1));
}

#[test]
fn decodes_edges() {
    let e = |id: &str, fields: &[(&str, &str)]| stored("edge", id, 1, fields);
    let full = [
        ("name", "\"blocks\""),
        ("from", "\"a\""),
        ("to", "\"b\""),
        ("retired", "1"),
        ("retired_by", "\"pilot\""),
    ];
    let fresh = [("name", "\"blocks\""), ("from", "\"a\""), ("to", "\"c\"")];
    let no_to = [("name", "\"blocks\""), ("from", "\"a\"")];
    let blank_from = [("name", "\"blocks\""), ("from", "\"\""), ("to", "\"c\"")];
    let bad_retired = [
        ("name", "\"blocks\""),
        ("from", "\"a\""),
        ("to", "\"c\""),
        ("retired", "2"),
    ];
    let (edges, bad) = decode_edges(&[
        e("e2", &fresh),
        e("e1", &full),
        e("e3", &no_to),
        e("e4", &blank_from),
        e("e5", &bad_retired),
    ]);
    assert_eq!(
        edges,
        vec![
            Edge {
                id: "e1".into(),
                name: "blocks".into(),
                from: "a".into(),
                to: "b".into(),
                retired: true,
                retired_by: Some("pilot".into()),
            },
            Edge {
                id: "e2".into(),
                name: "blocks".into(),
                from: "a".into(),
                to: "c".into(),
                retired: false,
                retired_by: None,
            },
        ]
    );
    let listed: Vec<_> = bad.iter().map(|b| b.record.id.as_str()).collect();
    assert_eq!(listed, ["e3", "e4", "e5"]);
}

#[test]
fn edge_id_is_the_canonical_list() {
    assert_eq!(edge_id("blocks", "a", "b"), "[\"blocks\",\"a\",\"b\"]");
    assert_ne!(edge_id("blocks", "a-b", "c"), edge_id("blocks", "a", "b-c"));
}
fn dated(due: Option<&str>) -> Vec<(&'static str, &'static str)> {
    let mut f = good_with("type", "\"dated_commitment\"");
    if let Some(d) = due {
        f.push(("due", Box::leak(format!("\"{d}\"").into_boxed_str())));
    }
    f
}

#[test]
fn decode_dated_commitment_without_due_is_bad() {
    let (items, bad) = one(&dated(None));
    assert_eq!(items, vec![]);
    assert_eq!(bad.len(), 1);
    assert_eq!(bad[0].record, rec("item", "x"));
    assert_eq!(bad[0].reason, "a dated commitment needs a due date");
}

#[test]
fn decode_rejects_bad_due() {
    for due in [
        "2026-02-30",
        "2026-2-3",
        " 2026-12-09",
        "2026-12-09T10:00",
        "0000-01-01",
        "2026-13-01",
    ] {
        let (items, bad) = one(&dated(Some(due)));
        assert_eq!(items, vec![], "{due:?}");
        assert_eq!(bad.len(), 1, "{due:?}");
    }
}

#[test]
fn decode_accepts_good_due() {
    let (items, bad) = one(&dated(Some("2026-12-09")));
    assert_eq!(bad, vec![]);
    assert_eq!(items[0].due.as_deref(), Some("2026-12-09"));
    assert_eq!(one(&dated(Some("2024-02-29"))).1, vec![]);
    assert_eq!(one(&GOOD).1, vec![]);
}

#[test]
fn decode_gesture_due_soon_is_bad() {
    let (items, bad) = one(&good_with("due", "\"soon\""));
    assert_eq!(items, vec![]);
    assert_eq!(bad.len(), 1);
}

#[test]
fn valid_refuses_a_bad_due_on_any_type() {
    let i = with(plan("a"), |i| i.due = Some("2026-02-30".into()));
    assert_eq!(err_id(valid(&i)), "item_invalid");
    let ok = with(plan("a"), |i| i.due = Some("2026-12-09".into()));
    assert!(valid(&ok).is_ok());
}
