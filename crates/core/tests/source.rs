//! ST-34 T-1, T-2: reconciliation with the forge, unknown, candidates, the grouped question
//! (specs RG-ST34-1 to 6; matrix rows quoted in each test).
mod support;

use std::collections::BTreeMap;

use anvil_core::*;
use support::items::*;

const PR: &str = "code_review:o/r#1";
const PR2: &str = "code_review:o/r#2";
const RUN: &str = "ci_run:o/r/runs/9";
const NOW: u64 = 1_000_000;

fn s() -> Settings {
    Settings::default()
}

fn gesture(id: &str, main: Option<&str>) -> Item {
    with(it(id, Creator::Module("agents".into())), |i| {
        i.origin_object = main.map(Into::into);
    })
}

fn cite(id: &str, main: Option<&str>, others: &[&str]) -> Citation {
    Citation {
        item: id.into(),
        main: main.map(Into::into),
        others: others.iter().map(|o| o.to_string()).collect(),
        authorize: false,
        taken: false,
    }
}

fn fo(state: ForgeState, version: u64, passed: bool) -> ForgeObject {
    ForgeObject {
        state,
        version,
        head: None,
        base: None,
        passed,
    }
}

fn read(at: u64, state: ForgeState, version: u64) -> Reading {
    Reading {
        at,
        result: Ok(fo(state, version, false)),
    }
}

fn facts(r: &[(&str, Reading)]) -> Facts {
    Facts {
        readings: r.iter().map(|(k, v)| (k.to_string(), v.clone())).collect(),
        gestures: BTreeMap::new(),
    }
}

fn run(items: &[Item], cites: &[Citation], f: &Facts) -> Plan {
    reconcile_source(true, items, cites, f, &s())
}

/// What the glue does with a plan.
fn apply(items: &mut [Item], f: &mut Facts, p: &Plan) {
    for op in &p.ops {
        if let ItemOp::SetStatus { id, to } = op {
            items.iter_mut().find(|i| &i.id == id).expect("item").stored = *to;
        }
    }
    f.gestures.extend(p.facts.clone());
}

fn status_ops(p: &Plan) -> Vec<(String, StoredStatus)> {
    p.ops
        .iter()
        .map(|o| match o {
            ItemOp::SetStatus { id, to } => (id.clone(), *to),
            other => panic!("unexpected {other:?}"),
        })
        .collect()
}

#[test]
fn a_merged_main_object_closes_the_gesture_and_an_open_one_does_not() {
    // Matrix 1, 2.
    let items = [gesture("a", Some(PR)), gesture("b", Some(PR2))];
    let cites = [cite("a", Some(PR), &[]), cite("b", Some(PR2), &[])];
    let f = facts(&[
        (PR, read(NOW, ForgeState::Merged, 7)),
        (PR2, read(NOW, ForgeState::Open, 1)),
    ]);
    let p = run(&items, &cites, &f);
    assert_eq!(status_ops(&p), vec![("a".into(), StoredStatus::Done)]);
    assert_eq!(p.facts["a"].closed_by, Some(7));
    assert!(!p.facts.contains_key("b"));
}

#[test]
fn a_ci_run_is_done_only_if_it_passed() {
    // Matrix 26 (Q2 (b)).
    let items = [gesture("a", Some(RUN))];
    let cites = [cite("a", Some(RUN), &[])];
    let failed = |passed| Reading {
        at: NOW,
        result: Ok(fo(ForgeState::Closed, 3, passed)),
    };
    let p = run(&items, &cites, &facts(&[(RUN, failed(false))]));
    assert_eq!(p, Plan::default());
    let p = run(&items, &cites, &facts(&[(RUN, failed(true))]));
    assert_eq!(status_ops(&p), vec![("a".into(), StoredStatus::Done)]);
}

#[test]
fn a_closed_secondary_object_flags_and_never_closes() {
    // Matrix 3, 4.
    let items = [gesture("a", Some(PR)), gesture("b", Some(PR2))];
    let cites = [cite("a", Some(PR), &[PR2]), cite("b", Some(PR2), &[PR])];
    let f = facts(&[
        (PR, read(NOW, ForgeState::Open, 1)),
        (PR2, read(NOW, ForgeState::Merged, 2)),
    ]);
    let p = run(&items, &cites, &f);
    assert_eq!(p.facts["a"].flags, vec![PR2.to_string()]);
    assert_eq!(status_ops(&p), vec![("b".into(), StoredStatus::Done)]);
    let mut f = f;
    f.gestures.extend(p.facts);
    assert!(flagged(&f, "a") && !flagged(&f, "b"));
    // The flag clears when the object reads open again.
    f.readings
        .insert(PR2.into(), read(NOW + 1, ForgeState::Open, 3));
    let p = run(&items[..1], &cites[..1], &f);
    assert!(p.facts["a"].flags.is_empty());
}

#[test]
fn not_found_flags_and_never_closes() {
    // Matrix 9.
    let items = [gesture("a", Some(PR))];
    let f = facts(&[(
        PR,
        Reading {
            at: NOW,
            result: Err(PortError::NotFound),
        },
    )]);
    let p = run(&items, &[cite("a", Some(PR), &[])], &f);
    assert!(p.ops.is_empty());
    assert_eq!(p.facts["a"].flags.len(), 1);
}

#[test]
fn an_agent_written_source_never_closes_a_pilot_gesture() {
    // Matrix 14, INV-ST34-1.
    let mut items = vec![gesture("a", Some(PR)), gesture("b", Some(PR2))];
    items[1].recipient = Recipient::Agent;
    let cites = [cite("a", Some(PR), &[]), cite("b", Some(PR2), &[])];
    let f = facts(&[
        (PR, read(NOW, ForgeState::Merged, 1)),
        (PR2, read(NOW, ForgeState::Merged, 1)),
    ]);
    let p = reconcile_source(false, &items, &cites, &f, &s());
    assert_eq!(
        status_ops(&p),
        vec![
            ("a".into(), StoredStatus::Deleted),
            ("b".into(), StoredStatus::Done)
        ]
    );
    assert!(
        p.alerts
            .iter()
            .any(|a| a.contains("withdrawn by the agent"))
    );
}

#[test]
fn a_reopened_object_reopens_a_gesture_the_source_closed_only() {
    // Matrix 7, 8.
    let mut items = vec![
        with(gesture("a", Some(PR)), |i| i.stored = StoredStatus::Done),
        with(gesture("b", Some(PR2)), |i| i.stored = StoredStatus::Done),
    ];
    let cites = [cite("a", Some(PR), &[]), cite("b", Some(PR2), &[])];
    let mut f = facts(&[
        (PR, read(NOW, ForgeState::Open, 5)),
        (PR2, read(NOW, ForgeState::Open, 5)),
    ]);
    f.gestures.insert(
        "a".into(),
        GestureFact {
            closed_by: Some(4),
            ..Default::default()
        },
    );
    let p = run(&items, &cites, &f);
    assert_eq!(status_ops(&p), vec![("a".into(), StoredStatus::Active)]);
    assert!(p.alerts.iter().any(|a| a.contains("reopened at the forge")));
    assert_eq!(p.facts["a"].closed_by, None);
    assert!(p.facts["b"].noted && p.alerts.len() == 2);
    // Said once.
    apply(&mut items, &mut f, &p);
    assert_eq!(run(&items, &cites, &f), Plan::default());
}

#[test]
fn reconciling_twice_changes_nothing_the_second_time() {
    // INV-ST34-2.
    let mut items = vec![gesture("a", Some(PR)), gesture("b", Some(PR2))];
    let cites = [cite("a", Some(PR), &[PR2]), cite("b", Some(PR2), &[])];
    let mut f = facts(&[
        (PR, read(NOW, ForgeState::Open, 1)),
        (PR2, read(NOW, ForgeState::Merged, 2)),
    ]);
    let p = run(&items, &cites, &f);
    assert!(!p.ops.is_empty());
    apply(&mut items, &mut f, &p);
    assert_eq!(run(&items, &cites, &f), Plan::default());
}

#[test]
fn a_malformed_object_is_listed_and_the_others_processed() {
    // Matrix 10, INV-ST34-3.
    let items = [
        gesture("a", Some(PR)),
        gesture("bad", Some("code_review:x")),
    ];
    let cites = [
        cite("a", Some(PR), &[]),
        cite("bad", Some("code_review:x"), &[]),
    ];
    let f = facts(&[(PR, read(NOW, ForgeState::Merged, 1))]);
    let p = run(&items, &cites, &f);
    assert_eq!(p.invalid, vec!["bad".to_string()]);
    assert_eq!(status_ops(&p), vec![("a".into(), StoredStatus::Done)]);
}

#[test]
fn an_authorization_closed_at_the_forge_without_execution_alerts() {
    // RG-ST34-1.5.
    let items = [gesture("a", Some(PR))];
    let mut c = cite("a", Some(PR), &[]);
    c.authorize = true;
    let f = facts(&[(PR, read(NOW, ForgeState::Merged, 1))]);
    assert!(
        run(&items, &[c.clone()], &f)
            .alerts
            .iter()
            .any(|a| a.contains("done outside the executor"))
    );
    c.taken = true;
    assert!(run(&items, &[c], &f).alerts.is_empty());
}

#[test]
fn cited_parsing_keeps_kind_and_locator_and_drops_the_version() {
    assert_eq!(
        Cited::parse("code_review:o/r#1@abc")
            .unwrap()
            .unwrap()
            .key(),
        PR
    );
    assert_eq!(Cited::parse(RUN).unwrap().unwrap().kind, ForgeKind::CiRun);
    assert_eq!(Cited::parse("other:https://x.test/y"), Ok(None));
    assert!(Cited::parse("code_review:nope").is_err());
    assert!(Cited::parse("junk").is_err());
}

#[test]
fn unknown_is_derived_from_the_reading_of_the_main_object() {
    // Matrix 5, 6, INV-ST34-6.
    let g = gesture("a", Some(PR));
    let st = |f: &Facts, now: u64| gesture_status(&g, Some(PR), f, now, &s());
    let unknown = ItemStatus::Unknown;
    let active = ItemStatus::Stored(StoredStatus::Active);
    assert_eq!(st(&Facts::default(), NOW), unknown);
    let fresh = facts(&[(PR, read(NOW, ForgeState::Open, 1))]);
    assert_eq!(st(&fresh, NOW + 120_000), active);
    assert_eq!(st(&fresh, NOW + 120_001), unknown);
    let failed = facts(&[(
        PR,
        Reading {
            at: NOW,
            result: Err(PortError::Unreachable),
        },
    )]);
    assert_eq!(st(&failed, NOW), unknown);
    assert_eq!(
        gesture_status(&g, None, &Facts::default(), NOW, &s()),
        active
    );
    let done = with(g.clone(), |i| i.stored = StoredStatus::Done);
    assert_eq!(
        gesture_status(&done, Some(PR), &Facts::default(), NOW, &s()),
        ItemStatus::Stored(StoredStatus::Done)
    );
}

#[test]
fn freshness_tells_age_unknown_and_due_without_reading_the_forge() {
    // Matrix 16, 17, 25.
    let items = [gesture("a", Some(PR)), gesture("b", None)];
    let cites = [cite("a", Some(PR), &[]), cite("b", None, &[])];
    let never = freshness(&items, &cites, &Facts::default(), NOW, &s());
    assert_eq!(
        never,
        Freshness {
            verifiable: 1,
            unknown: 1,
            age: None,
            due: true
        }
    );
    let f = facts(&[(PR, read(NOW, ForgeState::Open, 1))]);
    let ok = freshness(&items, &cites, &f, NOW + 1000, &s());
    assert_eq!(
        ok,
        Freshness {
            verifiable: 1,
            unknown: 0,
            age: Some(1000),
            due: false
        }
    );
    assert!(freshness(&items, &cites, &f, NOW + 200_000, &s()).due);
    assert!(!freshness(&items[1..], &cites[1..], &f, NOW, &s()).due);
}

#[test]
fn only_gestures_the_pilot_suspects_are_candidates() {
    // Matrix 27, Q3 (c).
    let items = [gesture("a", None), gesture("b", None), done("c")];
    let mut f = Facts::default();
    assert!(candidates(&items, &f).is_empty());
    for id in ["a", "c"] {
        f.gestures.insert(
            id.into(),
            GestureFact {
                suspected: true,
                ..Default::default()
            },
        );
    }
    let ids: Vec<_> = candidates(&items, &f)
        .iter()
        .map(|i| i.id.clone())
        .collect();
    assert_eq!(ids, vec!["a".to_string()]);
}

fn suspect(f: &mut Facts, ids: &[&str]) {
    for id in ids {
        f.gestures.insert(
            id.to_string(),
            GestureFact {
                suspected: true,
                ..Default::default()
            },
        );
    }
}

/// Applies question ops the way `apply_items` would (create/update/status only).
fn apply_question(items: &mut Vec<Item>, ops: &[ItemOp]) {
    for op in ops {
        match op {
            ItemOp::Create {
                id, title, options, ..
            } => items.push(with(it(id.as_ref().unwrap(), Creator::Foundation), |i| {
                i.title = title.clone();
                i.kind = ItemType::PendingDecision;
                i.options = options.clone();
            })),
            ItemOp::Update { id, title, .. } => {
                items.iter_mut().find(|i| &i.id == id).unwrap().title = title.clone().unwrap();
            }
            ItemOp::SetStatus { id, to } => {
                items.iter_mut().find(|i| &i.id == id).unwrap().stored = *to;
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}

#[test]
fn one_question_covers_all_candidates_and_follows_the_set() {
    // Matrix 19, INV-ST34-5.
    let mut items: Vec<Item> = (0..8).map(|n| gesture(&format!("g{n}"), None)).collect();
    let mut f = Facts::default();
    assert!(question_ops(&items, &f).is_empty());
    suspect(&mut f, &["g0", "g1", "g2"]);
    let ops = question_ops(&items, &f);
    assert_eq!(ops.len(), 1);
    assert!(
        matches!(&ops[0], ItemOp::Create { id: Some(id), kind: ItemType::PendingDecision, options, .. }
        if id == "source-already-done-0" && options.len() == 2)
    );
    apply_question(&mut items, &ops);
    assert!(question_ops(&items, &f).is_empty());
    suspect(&mut f, &["g3"]);
    let ops = question_ops(&items, &f);
    assert!(matches!(&ops[..], [ItemOp::Update { id, .. }] if id == "source-already-done-0"));
    apply_question(&mut items, &ops);
    assert!(question_ops(&items, &f).is_empty());
    // Candidates closed elsewhere: the question is retired.
    for i in items.iter_mut().take(4) {
        i.stored = StoredStatus::Done;
    }
    let ops = question_ops(&items, &f);
    assert_eq!(
        status_ops(&Plan {
            ops: ops.clone(),
            ..Plan::default()
        }),
        vec![("source-already-done-0".into(), StoredStatus::Deleted)]
    );
    apply_question(&mut items, &ops);
    // A later question takes the next id.
    items[4].stored = StoredStatus::Active;
    suspect(&mut f, &["g4"]);
    assert!(matches!(&question_ops(&items, &f)[..],
        [ItemOp::Create { id: Some(id), .. }] if id == "source-already-done-1"));
}

#[test]
fn the_answer_closes_all_or_none_and_clears_the_suspicion() {
    // Matrix 20, 21, RG-ST34-3.2.
    let mut items = vec![gesture("a", None), gesture("b", None)];
    let mut f = Facts::default();
    suspect(&mut f, &["a", "b"]);
    let q = question_ops(&items, &f);
    apply_question(&mut items, &q);
    let (ops, new) = answer("all_done", &items, &f).unwrap();
    let closed: Vec<_> = status_ops(&Plan {
        ops,
        ..Plan::default()
    });
    assert_eq!(
        closed,
        vec![
            ("a".into(), StoredStatus::Done),
            ("b".into(), StoredStatus::Done),
            ("source-already-done-0".into(), StoredStatus::Done)
        ]
    );
    assert!(!new["a"].suspected && !new["b"].suspected);
    let (ops, new) = answer("none", &items, &f).unwrap();
    assert_eq!(
        status_ops(&Plan {
            ops,
            ..Plan::default()
        }),
        vec![("source-already-done-0".into(), StoredStatus::Done)]
    );
    assert!(!new["a"].suspected);
    assert_eq!(
        answer("one_by_one", &items, &f).unwrap_err().id(),
        "option_invalid"
    );
}

#[test]
fn settings_default_and_read_from_the_pilot_values() {
    assert_eq!(
        s(),
        Settings {
            max_age: 120_000,
            budget: 20,
            timeout: 5_000
        }
    );
    let read = |k: &str| match k {
        "sources.max_age" => Some("30".to_string()),
        "sources.budget" => Some("\"x\"".to_string()),
        "sources.timeout" => Some("2".to_string()),
        _ => None,
    };
    assert_eq!(
        Settings::from_pilot(read),
        Settings {
            max_age: 30_000,
            budget: 20,
            timeout: 2_000
        }
    );
}

#[test]
fn readings_and_facts_round_trip_through_their_fields() {
    let get = |fields: Vec<(&'static str, String)>| {
        move |k: &str| fields.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone())
    };
    for r in [
        Reading {
            at: 5,
            result: Ok(fo(ForgeState::Closed, 9, true)),
        },
        Reading {
            at: 6,
            result: Ok(fo(ForgeState::Merged, 1, false)),
        },
        Reading {
            at: 7,
            result: Err(PortError::NotFound),
        },
        Reading {
            at: 8,
            result: Err(PortError::Unreachable),
        },
        Reading {
            at: 9,
            result: Err(PortError::Failed("rate limit".into())),
        },
    ] {
        assert_eq!(Reading::from_fields(get(r.fields())), Some(r));
    }
    let g = GestureFact {
        flags: vec![PR.into(), PR2.into()],
        closed_by: Some(3),
        noted: true,
        suspected: true,
    };
    assert_eq!(GestureFact::from_fields(get(g.fields())), g);
    assert_eq!(GestureFact::from_fields(|_| None), GestureFact::default());
}

#[test]
fn facts_decode_reads_the_stored_records() {
    let recs = vec![
        stored(
            "source",
            &format!("o:{PR}"),
            1,
            &[
                ("at", "42"),
                ("state", "merged"),
                ("version", "7"),
                ("passed", "0"),
                ("error", ""),
            ],
        ),
        stored(
            "source",
            "g:a",
            1,
            &[
                ("suspected", "1"),
                ("flags", "[]"),
                ("noted", "0"),
                ("closed_by", ""),
            ],
        ),
        stored("source", "o:junk", 1, &[("at", "x")]),
    ];
    let f = Facts::decode(&recs);
    assert_eq!(f.readings.len(), 1);
    assert_eq!(f.readings[PR].at, 42);
    assert!(f.gestures["a"].suspected);
}
