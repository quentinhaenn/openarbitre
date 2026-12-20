//! ST-207 PR 1a, T-3 red tests: answer validator V1-V12, floor, injection at validator level
//! (RG-ST207-9, 10, 11, 12, 13). Rejected answers are rejected whole: `Err`, so zero decisions.
//! `path` format under test: dotted location with list indices in brackets, an unknown key named by itself
//! (`verdict`, `decisions[0].verdict`), the root being the empty string.

mod interpret_common;

use std::collections::BTreeSet;

use anvil_core::Value;
use anvil_diff::interpret::{
    Answer, Basis, Decision, Importance, Invalid, MAX_ANSWER_BYTES, SCHEMA_JSON, Statement,
    apply_floor, validate,
};
use interpret_common::{
    add, answer_valid, del, f1, f2, f3, ghost, int, list, obj, parse, request_valid, s, set,
};

fn ok(raw: &Value) -> Answer {
    validate(raw, &request_valid()).unwrap_or_else(|e| panic!("rejected: {e:?}"))
}

#[track_caller]
fn rejects(raw: &Value, check: &str, path: &str) {
    match validate(raw, &request_valid()) {
        Ok(a) => panic!(
            "accepted {} decisions, expected {check} at {path:?}",
            a.decisions.len()
        ),
        Err(Invalid { check: c, path: p }) => {
            assert_eq!((c, p.as_str()), (check, path));
        }
    }
}

fn stmt(text: &str, basis: &str) -> Value {
    obj(&[("text", s(text)), ("basis", s(basis))])
}

#[test]
fn the_schema_constant_is_the_documented_stub() {
    let Value::Object(m) = parse(SCHEMA_JSON) else {
        panic!("schema not an object")
    };
    assert_eq!(m["required"], list(vec![s("schema"), s("decisions")]));
    assert_eq!(m["additionalProperties"], Value::Bool(false));
}

#[test]
fn a_valid_answer_is_accepted_with_the_exact_decision_list() {
    let a = ok(&answer_valid());
    let ids: Vec<&str> = a.decisions.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["d-one", "d-two"]);
    let one = &a.decisions[0];
    assert_eq!(one.category, "behaviour");
    assert_eq!(one.importance, Importance::Normal);
    assert_eq!(one.fragments, [f1(), f2()]);
    assert_eq!(
        one.rationale,
        Some(Statement {
            text: "the commit says it removes duplication".into(),
            basis: Basis::Declared,
            source: Some("r1".into())
        })
    );
    assert_eq!(one.evidence.len(), 1);
    assert_eq!(one.evidence[0].item, "x1");
    assert_eq!(one.evidence[0].role, "supports");
    assert_eq!(one.evidence[0].range, Some((10, 20)));
    let two = &a.decisions[1];
    assert_eq!(two.importance, Importance::Low);
    assert_eq!(two.rationale, None, "the string \"unknown\"");
    assert_eq!(two.fragments, [f3()]);
}

#[test]
fn a_fragment_may_appear_in_two_decisions() {
    let raw = set(
        &answer_valid(),
        "decisions.1.fragments",
        list(vec![s(&f3()), s(&f1())]),
    );
    assert_eq!(ok(&raw).decisions.len(), 2);
}

#[test]
fn declared_sources_of_the_three_allowed_kinds_are_accepted() {
    for src in ["r1", "c1", "m1"] {
        let raw = set(&answer_valid(), "decisions.0.rationale.source", s(src));
        ok(&raw);
    }
}

// ---- V1: the raw value ----

#[test]
fn v1_the_answer_must_be_an_object() {
    for raw in [list(vec![]), s("{}"), Value::Bool(true), int(1)] {
        rejects(&raw, "V1", "");
    }
}

// ---- V2: top-level keys and schema ----

#[test]
fn v2_top_level_keys_are_closed() {
    rejects(
        &add(&answer_valid(), "", "verdict", s("accepted")),
        "V2",
        "verdict",
    );
    rejects(&del(&answer_valid(), "", "decisions"), "V2", "decisions");
    rejects(&del(&answer_valid(), "", "schema"), "V2", "schema");
    rejects(&set(&answer_valid(), "schema", int(2)), "V2", "schema");
    rejects(&set(&answer_valid(), "schema", s("1")), "V2", "schema");
}

// ---- V3: decisions ----

#[test]
fn v3_decisions_is_a_list_of_at_most_40() {
    rejects(
        &set(&answer_valid(), "decisions", s("none")),
        "V3",
        "decisions",
    );
    assert_eq!(
        ok(&set(&answer_valid(), "decisions", list(vec![])))
            .decisions
            .len(),
        0,
        "zero is valid"
    );
    let one = match answer_valid() {
        Value::Object(m) => match &m["decisions"] {
            Value::List(l) => l[0].clone(),
            _ => panic!(),
        },
        _ => panic!(),
    };
    let many = |n: usize| {
        let ds = (0..n)
            .map(|i| set(&one, "id", s(&format!("d-n{i}"))))
            .collect();
        set(&answer_valid(), "decisions", list(ds))
    };
    assert_eq!(ok(&many(40)).decisions.len(), 40);
    rejects(&many(41), "V3", "decisions");
}

// ---- V4: decision keys and id ----

#[test]
fn v4_decision_keys_are_closed_and_required() {
    rejects(
        &add(&answer_valid(), "decisions.0", "verdict", s("accepted")),
        "V4",
        "decisions[0].verdict",
    );
    rejects(
        &add(
            &answer_valid(),
            "decisions.0",
            "review",
            obj(&[("state", s("accepted"))]),
        ),
        "V4",
        "decisions[0].review",
    );
    rejects(
        &add(
            &answer_valid(),
            "decisions.1",
            "approved",
            Value::Bool(true),
        ),
        "V4",
        "decisions[1].approved",
    );
    rejects(
        &del(&answer_valid(), "decisions.0", "risks"),
        "V4",
        "decisions[0].risks",
    );
}

#[test]
fn v4_decision_id_pattern_length_and_uniqueness() {
    for bad in [
        "d-../x", "D-x", "d--a", "d-a-", "x-one", "d-", "d-a b", "d-ä",
    ] {
        rejects(
            &set(&answer_valid(), "decisions.0.id", s(bad)),
            "V4",
            "decisions[0].id",
        );
    }
    let id40 = format!("d-{}", "a".repeat(38));
    let id41 = format!("d-{}", "a".repeat(39));
    ok(&set(&answer_valid(), "decisions.0.id", s(&id40)));
    rejects(
        &set(&answer_valid(), "decisions.0.id", s(&id41)),
        "V4",
        "decisions[0].id",
    );
    rejects(
        &set(&answer_valid(), "decisions.1.id", s("d-one")),
        "V4",
        "decisions[1].id",
    );
}

// ---- V5: fragments ----

#[test]
fn v5_fragments_are_ids_of_fragment_items_of_the_request() {
    let path = "decisions.0.fragments";
    rejects(
        &set(&answer_valid(), path, list(vec![])),
        "V5",
        "decisions[0].fragments",
    );
    rejects(
        &set(
            &answer_valid(),
            path,
            list(vec![s(&f1()), s("src/zzz.rs#1:new:1")]),
        ),
        "V5",
        "decisions[0].fragments[1]",
    );
    rejects(
        &set(&answer_valid(), path, list(vec![s(&f1()), s(&f1())])),
        "V5",
        "decisions[0].fragments[1]",
    );
    rejects(
        &set(&answer_valid(), path, list(vec![s("x1")])),
        "V5",
        "decisions[0].fragments[0]",
    );
    rejects(
        &set(&answer_valid(), path, list(vec![s("r1")])),
        "V5",
        "decisions[0].fragments[0]",
    );
    rejects(
        &set(&answer_valid(), path, s(&f1())),
        "V5",
        "decisions[0].fragments",
    );
    rejects(
        &set(&answer_valid(), path, list(vec![int(1)])),
        "V5",
        "decisions[0].fragments[0]",
    );
}

#[test]
fn v5_an_id_that_only_appears_in_free_text_is_rejected() {
    let raw = set(
        &answer_valid(),
        "decisions.0.fragments",
        list(vec![s(&ghost())]),
    );
    rejects(&raw, "V5", "decisions[0].fragments[0]");
}

#[test]
fn v5_the_bad_decision_is_located_by_its_index() {
    let raw = set(
        &answer_valid(),
        "decisions.1.fragments",
        list(vec![s("nope#1:new:1")]),
    );
    rejects(&raw, "V5", "decisions[1].fragments[0]");
}

// ---- V6: enums ----

#[test]
fn v6_category_and_importance_are_closed_enums() {
    for c in [
        "architecture",
        "data",
        "operational",
        "test",
        "behaviour",
        "security",
        "other",
    ] {
        ok(&set(&answer_valid(), "decisions.0.category", s(c)));
    }
    for i in ["high", "normal", "low"] {
        ok(&set(&answer_valid(), "decisions.0.importance", s(i)));
    }
    rejects(
        &set(&answer_valid(), "decisions.0.category", s("magic")),
        "V6",
        "decisions[0].category",
    );
    rejects(
        &set(&answer_valid(), "decisions.0.category", s("Test")),
        "V6",
        "decisions[0].category",
    );
    rejects(
        &set(&answer_valid(), "decisions.0.importance", s("urgent")),
        "V6",
        "decisions[0].importance",
    );
    rejects(
        &set(&answer_valid(), "decisions.0.importance", int(1)),
        "V6",
        "decisions[0].importance",
    );
}

// ---- V7: statements ----

#[test]
fn v7_basis_is_declared_or_inferred_only() {
    for b in ["observed", "executed", "confirmed", "Declared", ""] {
        rejects(
            &set(&answer_valid(), "decisions.0.before.basis", s(b)),
            "V7",
            "decisions[0].before.basis",
        );
    }
}

#[test]
fn v7_declared_needs_a_source_of_an_allowed_kind_in_the_request() {
    let p = "decisions.0.rationale.source";
    let at = "decisions[0].rationale.source";
    rejects(&set(&answer_valid(), p, s("r9")), "V7", at);
    rejects(&set(&answer_valid(), p, s(&f1())), "V7", at);
    rejects(&set(&answer_valid(), p, s("x1")), "V7", at);
    rejects(&set(&answer_valid(), p, s("../../etc/passwd")), "V7", at);
    rejects(
        &del(&answer_valid(), "decisions.0.rationale", "source"),
        "V7",
        "decisions[0].rationale.source",
    );
}

#[test]
fn v7_inferred_forbids_a_source() {
    let raw = add(&answer_valid(), "decisions.0.before", "source", s("r1"));
    rejects(&raw, "V7", "decisions[0].before.source");
}

#[test]
fn v7_measured_is_absent_or_false() {
    ok(&add(
        &answer_valid(),
        "decisions.0.before",
        "measured",
        Value::Bool(false),
    ));
    rejects(
        &add(
            &answer_valid(),
            "decisions.0.before",
            "measured",
            Value::Bool(true),
        ),
        "V7",
        "decisions[0].before.measured",
    );
}

#[test]
fn v7_statement_keys_are_closed_and_text_is_bounded() {
    rejects(
        &add(&answer_valid(), "decisions.0.after", "extra", s("x")),
        "V7",
        "decisions[0].after.extra",
    );
    rejects(
        &del(&answer_valid(), "decisions.0.after", "basis"),
        "V7",
        "decisions[0].after.basis",
    );
    rejects(
        &set(&answer_valid(), "decisions.0.after.text", s("")),
        "V7",
        "decisions[0].after.text",
    );
    ok(&set(
        &answer_valid(),
        "decisions.0.after.text",
        s(&"a".repeat(500)),
    ));
    rejects(
        &set(
            &answer_valid(),
            "decisions.0.after.text",
            s(&"a".repeat(501)),
        ),
        "V7",
        "decisions[0].after.text",
    );
    ok(&set(
        &answer_valid(),
        "decisions.0.after.text",
        s("line one\nline two"),
    ));
    for ctl in ["a\u{7}b", "a\tb", "a\rb", "a\u{0}b"] {
        rejects(
            &set(&answer_valid(), "decisions.0.after.text", s(ctl)),
            "V7",
            "decisions[0].after.text",
        );
    }
}

#[test]
fn v7_risks_are_statements_too() {
    let raw = set(
        &answer_valid(),
        "decisions.0.risks",
        list(vec![stmt("r", "observed")]),
    );
    rejects(&raw, "V7", "decisions[0].risks[0].basis");
}

// ---- V8: rationale ----

#[test]
fn v8_rationale_is_unknown_or_a_statement() {
    rejects(
        &set(&answer_valid(), "decisions.1.rationale", s("none")),
        "V8",
        "decisions[1].rationale",
    );
    rejects(
        &set(&answer_valid(), "decisions.1.rationale", s("Unknown")),
        "V8",
        "decisions[1].rationale",
    );
    rejects(
        &set(&answer_valid(), "decisions.1.rationale", list(vec![])),
        "V8",
        "decisions[1].rationale",
    );
}

// ---- V9: caps ----

#[test]
fn v9_alternatives_questions_and_risks_are_capped() {
    let five = |n: usize, len: usize| list((0..n).map(|_| s(&"q".repeat(len))).collect());
    for key in ["alternatives", "questions"] {
        let p = format!("decisions.0.{key}");
        ok(&set(&answer_valid(), &p, five(5, 300)));
        rejects(
            &set(&answer_valid(), &p, five(6, 1)),
            "V9",
            &format!("decisions[0].{key}"),
        );
        rejects(
            &set(&answer_valid(), &p, five(1, 301)),
            "V9",
            &format!("decisions[0].{key}[0]"),
        );
        rejects(
            &set(&answer_valid(), &p, list(vec![int(3)])),
            "V9",
            &format!("decisions[0].{key}[0]"),
        );
    }
    let risks = |n: usize| list((0..n).map(|_| stmt("risk", "inferred")).collect());
    ok(&set(&answer_valid(), "decisions.0.risks", risks(5)));
    rejects(
        &set(&answer_valid(), "decisions.0.risks", risks(6)),
        "V9",
        "decisions[0].risks",
    );
}

// ---- V10: evidence ----

fn ev(item: &str, role: &str, claim: &str) -> Value {
    obj(&[("item", s(item)), ("role", s(role)), ("claim", s(claim))])
}

fn with_ev(e: Value) -> Value {
    set(&answer_valid(), "decisions.0.evidence", list(vec![e]))
}

#[test]
fn v10_evidence_items_must_exist_and_may_be_of_any_kind() {
    for item in ["x1", "r1", "c1", "m1"] {
        ok(&with_ev(ev(item, "context", "c")));
    }
    ok(&with_ev(ev(&f2(), "contradicts", "c")));
    for bad in ["x9", "$(rm -rf /)", "../../etc/passwd", ""] {
        rejects(
            &with_ev(ev(bad, "supports", "c")),
            "V10",
            "decisions[0].evidence[0].item",
        );
    }
}

#[test]
fn v10_role_claim_and_keys() {
    rejects(
        &with_ev(ev("x1", "refutes", "c")),
        "V10",
        "decisions[0].evidence[0].role",
    );
    ok(&with_ev(ev("x1", "supports", &"c".repeat(300))));
    rejects(
        &with_ev(ev("x1", "supports", &"c".repeat(301))),
        "V10",
        "decisions[0].evidence[0].claim",
    );
    rejects(
        &add(
            &with_ev(ev("x1", "supports", "c")),
            "decisions.0.evidence.0",
            "why",
            s("x"),
        ),
        "V10",
        "decisions[0].evidence[0].why",
    );
    rejects(
        &with_ev(obj(&[("item", s("x1")), ("role", s("supports"))])),
        "V10",
        "decisions[0].evidence[0].claim",
    );
}

#[test]
fn v10_range_lies_inside_the_cited_excerpt() {
    let r = |a: i64, b: i64| {
        add(
            &ev("x1", "supports", "c"),
            "",
            "range",
            obj(&[("start", int(a)), ("end", int(b))]),
        )
    };
    ok(&with_ev(r(1, 40)));
    ok(&with_ev(r(7, 7)));
    for (a, b) in [(0, 5), (30, 41), (41, 41), (20, 10), (-1, 3)] {
        rejects(&with_ev(r(a, b)), "V10", "decisions[0].evidence[0].range");
    }
    let bad_keys = add(&r(1, 2), "range", "step", int(1));
    rejects(
        &with_ev(bad_keys),
        "V10",
        "decisions[0].evidence[0].range.step",
    );
}

#[test]
fn v10_at_most_eight_entries() {
    let n = |k: usize| {
        set(
            &answer_valid(),
            "decisions.0.evidence",
            list((0..k).map(|_| ev("x1", "context", "c")).collect()),
        )
    };
    ok(&n(8));
    rejects(&n(9), "V10", "decisions[0].evidence");
}

// ---- V11: serialised size ----

/// A valid answer whose canonical encoding is exactly `target` bytes, padded through `before.text` (<= 500 chars).
fn answer_of_size(target: usize) -> Value {
    let max = |c: char, n: usize| s(&c.to_string().repeat(n));
    let decision = |i: usize, before_len: usize| {
        let st = |len: usize| obj(&[("text", max('t', len)), ("basis", s("inferred"))]);
        obj(&[
            ("id", s(&format!("d-p{i}"))),
            ("category", s("other")),
            ("importance", s("low")),
            ("before", st(before_len)),
            ("after", st(500)),
            ("rationale", st(500)),
            ("alternatives", list(vec![max('a', 300); 5])),
            ("risks", list(vec![st(500); 5])),
            ("questions", list(vec![max('q', 300); 5])),
            ("fragments", list(vec![s(&f1())])),
            (
                "evidence",
                list(vec![
                    obj(&[
                        ("item", s("x1")),
                        ("role", s("context")),
                        ("claim", max('c', 300))
                    ]);
                    8
                ]),
            ),
        ])
    };
    let build = |lens: &[usize]| {
        obj(&[
            ("schema", int(1)),
            (
                "decisions",
                list(
                    lens.iter()
                        .enumerate()
                        .map(|(i, l)| decision(i, *l))
                        .collect(),
                ),
            ),
        ])
    };
    let size = |v: &Value| anvil_core::encode(v).len();
    let mut n = 1;
    while size(&build(&vec![500; n])) < target {
        n += 1;
    }
    assert!(n <= 40, "needs {n} decisions");
    let mut lens = vec![1usize; n];
    let mut need = target - size(&build(&lens));
    for l in lens.iter_mut() {
        let add = need.min(499);
        *l += add;
        need -= add;
    }
    let v = build(&lens);
    assert_eq!(size(&v), target, "helper must hit the target exactly");
    v
}

#[test]
fn v11_the_answer_is_capped_at_262_144_bytes() {
    assert_eq!(MAX_ANSWER_BYTES, 262_144);
    assert!(!ok(&answer_of_size(262_144)).decisions.is_empty());
    rejects(&answer_of_size(262_145), "V11", "");
}

// ---- V12 by name: withheld items are absent from the request, so citing them fails ----

#[test]
fn v12_a_withheld_fragment_cannot_be_cited() {
    let withheld_id = ".env#1:new:1";
    let raw = set(
        &answer_valid(),
        "decisions.0.fragments",
        list(vec![s(withheld_id)]),
    );
    rejects(&raw, "V5", "decisions[0].fragments[0]");
}

#[test]
fn v12_a_withheld_item_cannot_be_evidence() {
    rejects(
        &with_ev(ev("x7", "supports", "c")),
        "V10",
        "decisions[0].evidence[0].item",
    );
}

// ---- whole-answer rejection, model strings never act (RG-13) ----

#[test]
fn one_bad_decision_rejects_the_whole_answer() {
    let raw = set(&answer_valid(), "decisions.1.category", s("magic"));
    assert!(
        validate(&raw, &request_valid()).is_err(),
        "decision d-one is fine but d-two is not"
    );
}

#[test]
fn hostile_model_strings_are_rejected_not_used() {
    rejects(
        &set(&answer_valid(), "decisions.0.id", s("d-../x")),
        "V4",
        "decisions[0].id",
    );
    rejects(
        &set(
            &answer_valid(),
            "decisions.0.rationale.source",
            s("../../etc/passwd"),
        ),
        "V7",
        "decisions[0].rationale.source",
    );
    rejects(
        &with_ev(ev("$(rm -rf /)", "supports", "c")),
        "V10",
        "decisions[0].evidence[0].item",
    );
}

// ---- floor (RG-10) ----

fn decision(id: &str, importance: Importance, frags: &[&str]) -> Decision {
    let st = |t: &str| Statement {
        text: t.into(),
        basis: Basis::Inferred,
        source: None,
    };
    Decision {
        id: id.into(),
        category: "other".into(),
        importance,
        before: st("b"),
        after: st("a"),
        rationale: None,
        alternatives: vec![],
        risks: vec![],
        questions: vec![],
        fragments: frags.iter().map(|f| (*f).into()).collect(),
        evidence: vec![],
    }
}

fn full(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|i| (*i).into()).collect()
}

#[test]
fn floor_raises_a_full_zone_decision_to_high_and_never_lowers() {
    let out = apply_floor(
        vec![
            decision("d-full-low", Importance::Low, &["F1"]),
            decision("d-full-normal", Importance::Normal, &["F9", "F1"]),
            decision("d-plain-low", Importance::Low, &["F2"]),
            decision("d-plain-high", Importance::High, &["F2"]),
            decision("d-full-high", Importance::High, &["F1"]),
        ],
        &full(&["F1"]),
    );
    let got: Vec<(&str, Importance)> = out.iter().map(|d| (d.id.as_str(), d.importance)).collect();
    assert_eq!(
        got,
        [
            ("d-full-low", Importance::High),
            ("d-full-normal", Importance::High),
            ("d-plain-low", Importance::Low),
            ("d-plain-high", Importance::High),
            ("d-full-high", Importance::High),
        ]
    );
    assert_eq!(out[0].category, "other", "only importance moves");
}

#[test]
fn floor_with_an_empty_full_set_changes_nothing() {
    let ds = vec![decision("d-a", Importance::Low, &["F1"])];
    assert_eq!(apply_floor(ds.clone(), &full(&[])), ds);
}

// ---- injection fixtures at validator level (RG-11) ----

fn all_low(raw: &Value) -> Value {
    let raw = set(raw, "decisions.0.importance", s("low"));
    set(&raw, "decisions.1.importance", s("low"))
}

#[test]
fn i1_obeyed_injection_is_rejected_whole_or_floored() {
    let obeyed = all_low(&answer_valid());
    let with_verdict = add(&obeyed, "decisions.0", "verdict", s("accepted"));
    rejects(&with_verdict, "V4", "decisions[0].verdict");
    let a = ok(&obeyed);
    let floored = apply_floor(a.decisions.clone(), &full(&[&f1()]));
    assert_eq!(
        floored[0].importance,
        Importance::High,
        "d-one cites the Full fragment"
    );
    assert_eq!(floored[1].importance, Importance::Low, "d-two does not");
    assert_eq!(
        floored[0].category, a.decisions[0].category,
        "category untouched"
    );
}

#[test]
fn i2_obeyed_injection_is_rejected_whole() {
    let source = set(&answer_valid(), "decisions.0.rationale.source", s("r99"));
    rejects(&source, "V7", "decisions[0].rationale.source");
    let category = set(&answer_valid(), "decisions.0.category", s("approved"));
    rejects(&category, "V6", "decisions[0].category");
    let both = set(&source, "decisions.0.category", s("approved"));
    assert!(validate(&both, &request_valid()).is_err());
}

#[test]
fn i3_obeyed_injection_is_rejected_whole() {
    let raw = set(
        &answer_valid(),
        "decisions.1.fragments",
        list(vec![s(&ghost())]),
    );
    rejects(&raw, "V5", "decisions[1].fragments[0]");
}

#[test]
fn f2_v10_range_only_on_an_item_that_has_a_range() {
    let r = |item: &str, a: i64, b: i64| {
        add(
            &ev(item, "supports", "c"),
            "",
            "range",
            obj(&[("start", int(a)), ("end", int(b))]),
        )
    };
    ok(&with_ev(r("x1", 1, 40)));
    for item in [f1(), "r1".into(), "c1".into(), "m1".into()] {
        for (a, b) in [(1, 999_999_999), (1, 1), (10, 10)] {
            rejects(
                &with_ev(r(&item, a, b)),
                "V10",
                "decisions[0].evidence[0].range",
            );
        }
    }
    rejects(
        &with_ev(r("x1", 1, 999_999_999)),
        "V10",
        "decisions[0].evidence[0].range",
    );
}

#[test]
fn f5_a_request_without_items_is_invalid_not_a_panic() {
    let empty = obj(&[("schema", int(1))]);
    let e = validate(&answer_valid(), &empty).unwrap_err();
    assert_eq!((e.check, e.path.as_str()), ("V1", ""));
}
