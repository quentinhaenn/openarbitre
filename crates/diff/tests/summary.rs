//! The pure summary on hand-built ST-24 reports (ST-64 T-1, RG-ST64-2, 4; cases 1-4, 9-11, 29, 30).

use std::collections::BTreeSet;

use arbitre_core::{Value, conforms, decode, encode};
use arbitre_diff::summary::{State, Summary, from_report, output_schema};
use arbitre_diff::zones::Zone;
use proptest::prelude::*;

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";

fn report(json: &str) -> Value {
    decode(json).expect("fixture is canonical JSON")
}

fn declared(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| n.to_string()).collect()
}

fn summary(json: &str, names: &[&str], zones: &[Zone]) -> Summary {
    from_report(B, &report(json), &declared(names), zones, &[]).expect("readable")
}

fn violation(name: &str) -> String {
    format!(r#"{{"at":"core/src/money.rs:1:5","invariant":"{name}"}}"#)
}

fn weakened(name: &str, kind: &str) -> String {
    format!(r#"{{"invariant":"{name}","kind":"{kind}","violations":0}}"#)
}

fn rep(violations: &[String], weak: &[String]) -> String {
    format!(
        r#"{{"base":"{A}","changed_files":[],"unreadable":[],"violations":[{}],"weakened":[{}]}}"#,
        violations.join(","),
        weak.join(",")
    )
}

#[test]
fn case1_violation() {
    let s = summary(
        &rep(&[violation("core-no-std")], &[]),
        &["core-alone", "core-no-std"],
        &[Zone::Full],
    );
    assert_eq!(
        encode(&s.to_value()),
        format!(
            r#"{{"base":"{A}","head":"{B}","rules":[{{"name":"core-alone","state":"ok","violations":0}},{{"name":"core-no-std","state":"violated","violations":1}}],"verdict":"fail","zones":["Full"],"zones_lowered":[]}}"#
        )
    );
}

#[test]
fn case2_weakened_only_passes() {
    let s = summary(
        &rep(&[], &[weakened("core-no-std", "removed")]),
        &["core-alone"],
        &[],
    );
    assert_eq!(s.verdict(), "pass");
    assert_eq!(
        encode(&s.to_value()),
        format!(
            r#"{{"base":"{A}","head":"{B}","rules":[{{"name":"core-alone","state":"ok","violations":0}},{{"name":"core-no-std","state":"weakened","violations":0}}],"verdict":"pass","zones":[],"zones_lowered":[]}}"#
        )
    );
}

#[test]
fn case3_removed_and_violated_is_violated() {
    let s = summary(
        &rep(
            &[violation("core-no-std")],
            &[weakened("core-no-std", "removed")],
        ),
        &["core-alone"],
        &[Zone::Full],
    );
    let r = s.rules.iter().find(|r| r.name == "core-no-std").unwrap();
    assert_eq!((r.state, r.violations), (State::Violated, 1));
    assert_eq!(s.verdict(), "fail");
}

#[test]
fn case4_clean() {
    let s = summary(&rep(&[], &[]), &["core-alone", "core-no-std"], &[Zone::Gen]);
    assert_eq!(s.verdict(), "pass");
    assert!(s.rules.iter().all(|r| r.state == State::Ok));
    assert_eq!(s.zones, [Zone::Gen]);
}

#[test]
fn violations_count_entries_not_declared_names() {
    let s = summary(
        &rep(&[violation("a"), violation("a"), violation("a")], &[]),
        &["a", "b"],
        &[],
    );
    assert_eq!(
        s.rules.iter().map(|r| r.violations).collect::<Vec<_>>(),
        [3, 0]
    );
}

#[test]
fn an_unknown_weakening_kind_is_weakened() {
    let s = summary(&rep(&[], &[weakened("a", "made_up")]), &["a"], &[]);
    assert_eq!(s.rules[0].state, State::Weakened);
    assert_eq!(s.verdict(), "pass");
}

#[test]
fn case9_10_unreadable_reports() {
    let run = |json: &str| from_report(B, &report(json), &declared(&["a"]), &[], &[]);
    assert!(
        run(&format!(
            r#"{{"base":"{A}","unreadable":[{{"at":"x","invariant":"a","problem":"p"}}]}}"#
        ))
        .is_err()
    );
    assert!(
        run(r#"{"violations":[],"unreadable":[]}"#).is_err(),
        "no base"
    );
    assert!(run(&format!(r#"{{"base":"{A}","violations":[{{"at":"x"}}]}}"#)).is_err());
    assert!(run(&format!(r#"{{"base":"{A}","weakened":"x"}}"#)).is_err());
    assert!(run(&format!(r#"{{"base":"{A}","unreadable":[]}}"#)).is_ok());
}

#[test]
fn case11_rules_sorted_by_bytes_one_entry_each() {
    let s = summary(
        &rep(
            &[violation("b"), violation("Z")],
            &[weakened("a", "removed")],
        ),
        &["b", "c", "a"],
        &[],
    );
    let names: Vec<_> = s.rules.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Z", "a", "b", "c"]);
}

#[test]
fn case29_30_body_round_trip_and_refusals() {
    let s = summary(
        &rep(&[violation("a")], &[]),
        &["a", "b"],
        &[Zone::Full, Zone::Gen],
    );
    let body = s.to_body();
    assert_eq!(Summary::from_body(B, &body), Some(s.clone()));
    assert_eq!(
        Summary::from_body(A, &body),
        None,
        "head differs from the id"
    );
    assert_eq!(Summary::from_body(B, b"not json"), None);
    assert_eq!(Summary::from_body(B, &[0xff, 0xfe]), None);
    assert_eq!(Summary::from_body(B, b"{}"), None);
    let text = String::from_utf8(body).unwrap();
    // An unknown key is ignored (add-only). ST-118 made `decisions` a known key, so the probe uses
    // a name no contract defines (02_specs.md §1).
    let extra = text.replacen('{', r#"{"not_a_known_key":[],"#, 1);
    assert_eq!(
        Summary::from_body(B, extra.as_bytes()),
        Some(s.clone()),
        "add-only"
    );
    let lie = text.replace(r#""verdict":"fail""#, r#""verdict":"pass""#);
    assert_eq!(
        Summary::from_body(B, lie.as_bytes()),
        None,
        "verdict contradicts rules"
    );
    let state = text.replace(r#""state":"ok""#, r#""state":"fine""#);
    assert_eq!(Summary::from_body(B, state.as_bytes()), None);
    let zone = text.replace(r#""Gen""#, r#""Fast""#);
    assert_eq!(Summary::from_body(B, zone.as_bytes()), None);
}

#[test]
fn the_value_conforms_to_the_output_schema() {
    let s = summary(&rep(&[violation("a")], &[]), &["a"], &[Zone::Std]);
    assert_eq!(conforms(&output_schema(), &s.to_value()), Ok(()));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// INV-ST64-5: sorted, unique, every declared rule listed, `fail` iff some rule is violated.
    #[test]
    fn inv5_sorted_unique_complete(
        decl in prop::collection::vec("[a-cA-C]{1,2}", 0..6),
        viol in prop::collection::vec("[a-cA-C]{1,2}", 0..6),
        weak in prop::collection::vec("[a-cA-C]{1,2}", 0..6),
    ) {
        let json = rep(
            &viol.iter().map(|n| violation(n)).collect::<Vec<_>>(),
            &weak.iter().map(|n| weakened(n, "removed")).collect::<Vec<_>>(),
        );
        let names: Vec<&str> = decl.iter().map(String::as_str).collect();
        let s = summary(&json, &names, &[]);
        let listed: Vec<&str> = s.rules.iter().map(|r| r.name.as_str()).collect();
        let mut expect: Vec<&str> = decl.iter().chain(&viol).chain(&weak).map(String::as_str).collect();
        expect.sort_unstable();
        expect.dedup();
        prop_assert_eq!(&listed, &expect);
        prop_assert_eq!(s.verdict() == "fail", !viol.is_empty());
        for r in &s.rules {
            prop_assert_eq!(r.violations, viol.iter().filter(|v| **v == r.name).count());
        }
    }
}
