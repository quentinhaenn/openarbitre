//! ST-133 T-2 verdicts, reworked for ST-209 T-1/T-2: distinct case keys, `Missing`, the four words.
use anvil_ctdd::ast::Rigor;
use anvil_ctdd::check::Severity;
use anvil_ctdd::diag::{Range, Source};
use anvil_ctdd::facts::Explored;
use anvil_ctdd::spec::{Spec, SpecRule};
use anvil_ctdd::verdict::{Kind, Line, Outcome, Record, Verdict, guarantee, records, verdicts};

const CHECK: &str = "rust:pricing::tests::discount_above_half_is_refused";

fn spec(id: &str, min: u32, checks: &[&str]) -> Spec {
    Spec {
        domain: "pricing".into(),
        rigor: if min >= 10 { Rigor::Full } else { Rigor::Std },
        rules: vec![SpecRule {
            id: id.into(),
            obligation: "refuse_and_unchanged".into(),
            min_activations: min,
            examples: vec!["out discount = 50%".into(), "in discount = 51%".into()],
            checks: checks.iter().map(|c| c.to_string()).collect(),
            ..SpecRule::default()
        }],
        ..Spec::default()
    }
}

fn rec(line: Line, id: &str, example: Option<usize>) -> Record {
    Record {
        line,
        id: id.into(),
        example,
        case: None,
    }
}

fn hit(id: &str, key: &str) -> Record {
    Record {
        case: Some(key.into()),
        ..rec(Line::Hit, id, None)
    }
}

/// `n` hits of `id` with `n` distinct keys `k0..`.
fn hits(id: &str, n: usize) -> Vec<Record> {
    (0..n).map(|i| hit(id, &format!("k{i}"))).collect()
}

fn read(id: &str, i: usize) -> Record {
    rec(Line::Example, id, Some(i))
}

fn ok(test: &str) -> Vec<Outcome> {
    vec![Outcome {
        test: test.into(),
        passed: true,
    }]
}

fn one(spec: &Spec, r: &[Record], o: &[Outcome], drift: &[String]) -> Verdict {
    let v = verdicts(spec, r, o, drift);
    assert_eq!(v.len(), 1, "{v:?}");
    v.into_iter().next().unwrap()
}

fn both_read(id: &str) -> Vec<Record> {
    vec![read(id, 0), read(id, 1)]
}

// RG-209-3: hit lines carry a case key.

#[test]
fn a_hit_line_with_a_key_is_a_record() {
    let (r, d) = records("call\tREF-01\nhit\tREF-01\t6b86b273ff34fce1\nexample\tREF-01\t1\n");
    assert_eq!(d, vec![]);
    assert_eq!(
        r,
        vec![
            rec(Line::Call, "REF-01", None),
            hit("REF-01", "6b86b273ff34fce1"),
            read("REF-01", 1)
        ]
    );
}

#[test]
fn hit_without_key_is_malformed() {
    let (r, d) = records("hit\tREF-01\n");
    assert_eq!(r, vec![]);
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!((d[0].code, d[0].line()), ("record_malformed", 1));
}

#[test]
fn hit_with_empty_key_or_five_fields_is_malformed() {
    let (r, d) = records("hit\tREF-01\t\nhit\tREF-01\tk1\thit\tREF-01\tk2\n");
    assert_eq!(r, vec![]);
    assert_eq!(d.iter().map(|d| d.line()).collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn malformed_record_is_a_warning_on_the_hits_file_at_its_line() {
    let (_, d) = records("call\tREF-01\nnot a record\n");
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].file, "target/law-hits/hits.tsv");
    assert_eq!(d[0].severity, Severity::Warning);
    assert_eq!(d[0].source, Source::Verdict);
    assert_eq!(d[0].range, Some(Range::point(2, 1)));
}

// RG-209-4: distinct counting.

#[test]
fn ten_identical_inputs_read_1_of_10() {
    let mut r: Vec<Record> = (0..10).map(|_| hit("REF-01", "73475cb40a568e8d")).collect();
    r.extend(both_read("REF-01"));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, true));
    assert_eq!(v.detail, "1 of 10");
    assert_eq!((v.cases, v.minimum), (Some(1), Some(10)));
}

#[test]
fn ten_distinct_inputs_pass_and_nine_do_not() {
    let mut r = hits("REF-01", 10);
    r.extend(both_read("REF-01"));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Pass, false));
    assert_eq!(v.detail, "10 distinct cases");
    assert_eq!((v.cases, v.minimum, v.tests), (Some(10), Some(10), 1));
    let mut r = hits("REF-01", 9);
    r.extend(both_read("REF-01"));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, true));
    assert_eq!(v.detail, "9 of 10");
}

#[test]
fn distinct_inputs_counted_across_hit_files() {
    // two test binaries wrote overlapping keys: k0..k5 and k3..k8 are 9 distinct, not 12
    let (a, _) = records(
        &(0..6)
            .map(|i| format!("hit\tREF-01\tk{i}\n"))
            .collect::<String>(),
    );
    let (b, _) = records(
        &(3..9)
            .map(|i| format!("hit\tREF-01\tk{i}\n"))
            .collect::<String>(),
    );
    let mut r = [a, b].concat();
    r.extend(both_read("REF-01"));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!(v.detail, "9 of 10");
    assert_eq!(v.cases, Some(9));
}

#[test]
fn adding_a_seen_key_changes_nothing_and_a_new_key_adds_one() {
    let s = spec("REF-01", 20, &[CHECK]);
    let mut r = hits("REF-01", 4);
    r.extend(both_read("REF-01"));
    assert_eq!(one(&s, &r, &ok(CHECK), &[]).cases, Some(4));
    r.push(hit("REF-01", "k2"));
    assert_eq!(one(&s, &r, &ok(CHECK), &[]).cases, Some(4));
    r.push(hit("REF-01", "fresh"));
    assert_eq!(one(&s, &r, &ok(CHECK), &[]).cases, Some(5));
}

#[test]
fn keys_of_another_rule_never_count() {
    let mut r = hits("REF-02", 10);
    r.extend(both_read("REF-02"));
    r.extend(hits("REF-01", 4));
    r.extend(both_read("REF-01"));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!(v.kind, Kind::Vacuous);
    assert_eq!(v.detail, "4 of 10");
    let v = one(
        &spec("REF-01", 10, &[CHECK]),
        &hits("REF-02", 10),
        &ok(CHECK),
        &[],
    );
    assert_eq!(
        v.detail,
        "0 of 10; example 0 never read; example 1 never read"
    );
}

#[test]
fn std_rigor_two_keys_is_vacuous_not_blocking() {
    let mut r = hits("REF-01", 2);
    r.extend(both_read("REF-01"));
    let v = one(&spec("REF-01", 3, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!(
        (v.kind, v.blocking, v.detail.as_str()),
        (Kind::Vacuous, false, "2 of 3")
    );
}

#[test]
fn rigor_decides_blocking_not_the_minimum() {
    let mut s = spec("REF-01", 10, &[CHECK]);
    s.rigor = Rigor::Std;
    let mut r = hits("REF-01", 3);
    r.extend(both_read("REF-01"));
    let v = one(&s, &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, false));
    let mut s = spec("REF-01", 3, &[CHECK]);
    s.rigor = Rigor::Full;
    let mut r = hits("REF-01", 2);
    r.extend(both_read("REF-01"));
    let v = one(&s, &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, true));
}

// RG-209-5: every example is read.

#[test]
fn unread_example_is_reported_even_when_the_count_is_met() {
    let mut r = hits("REF-01", 14);
    r.push(read("REF-01", 0));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, true));
    assert_eq!(v.detail, "example 1 never read");
    assert_eq!(v.examples_unread, vec![1]);
}

#[test]
fn count_and_unread_example_are_both_in_the_detail() {
    let mut r = vec![hit("REF-01", "only")];
    r.push(read("REF-01", 0));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!(v.detail, "1 of 10; example 1 never read");
}

#[test]
fn example_index_beyond_the_spec_is_ignored() {
    let mut r = hits("REF-01", 10);
    r.extend(both_read("REF-01"));
    r.push(read("REF-01", 7));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!(v.kind, Kind::Pass);
}

// RG-209-35 and precedence.

#[test]
fn a_failed_test_is_fail_even_with_hits() {
    let o = [Outcome {
        test: CHECK.into(),
        passed: false,
    }];
    let v = one(&spec("REF-01", 10, &[CHECK]), &hits("REF-01", 10), &o, &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Fail, true));
    let v = one(&spec("REF-01", 10, &[CHECK]), &[], &o, &[]);
    assert_eq!(v.kind, Kind::Fail);
}

#[test]
fn no_tagged_test_is_missing() {
    let v = one(&spec("REF-01", 10, &[]), &hits("REF-01", 10), &[], &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Missing, true));
}

#[test]
fn ignored_check_is_missing_not_pass() {
    const B: &str = "rust:pricing::tests::b";
    let mut r = hits("REF-01", 10);
    r.extend(both_read("REF-01"));
    let v = one(&spec("REF-01", 10, &[B, CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Missing, true));
    assert_eq!(v.detail, "check rust:pricing::tests::b did not run");
    assert_eq!(v.tests, 1);
    // both ran: the count rules apply
    let both = [ok(CHECK), ok(B)].concat();
    assert_eq!(
        one(&spec("REF-01", 10, &[B, CHECK]), &r, &both, &[]).kind,
        Kind::Pass
    );
}

#[test]
fn missing_beats_drift_and_fail_beats_missing() {
    const B: &str = "rust:pricing::tests::b";
    let s = spec("REF-01", 10, &[B, CHECK]);
    let drift = ["REF-01".to_string()];
    assert_eq!(one(&s, &[], &ok(CHECK), &drift).kind, Kind::Missing);
    let failed = [Outcome {
        test: CHECK.into(),
        passed: false,
    }];
    assert_eq!(one(&s, &[], &failed, &drift).kind, Kind::Fail);
}

#[test]
fn a_drifted_rule_is_drift_whatever_the_rest() {
    let mut r = hits("REF-01", 10);
    r.extend(both_read("REF-01"));
    let v = one(
        &spec("REF-01", 10, &[CHECK]),
        &r,
        &ok(CHECK),
        &["REF-01".to_string()],
    );
    assert_eq!((v.kind, v.blocking), (Kind::Drift, true));
    assert_eq!(v.detail, "differs from the .spec; compile again");
}

#[test]
fn a_drifted_id_with_no_row_in_the_spec_gets_a_blocking_drift_row() {
    let v = verdicts(
        &spec("REF-01", 10, &[CHECK]),
        &[],
        &ok(CHECK),
        &["REF-02".to_string()],
    );
    let new = v
        .iter()
        .find(|x| x.rule == "REF-02")
        .expect("a row for REF-02");
    assert_eq!((new.kind, new.blocking), (Kind::Drift, true));
    assert_eq!(new.detail, "rule not in the .spec; compile again");
}

// RG-209-7: the four words.

fn words_of(v: &Verdict, e: &Explored) -> anvil_ctdd::verdict::Words {
    guarantee(v, e)
}

const NONE: Explored = Explored::Not("no_state_rules");

fn verdict_of(kind: Kind, cases: Option<usize>, tests: usize) -> Verdict {
    Verdict {
        rule: "REF-01".into(),
        kind,
        blocking: true,
        detail: String::new(),
        cases,
        minimum: cases.map(|_| 10),
        tests,
        examples_unread: vec![],
    }
}

#[test]
fn guarantee_four_words_one_to_one() {
    let w = words_of(&verdict_of(Kind::Pass, Some(14), 3), &NONE);
    assert_eq!(
        (w.test_passed, w.rule_exercised.state, w.proof),
        ("passed", "met", "none")
    );
    assert_eq!(
        w.rule_exercised.text,
        "14 distinct cases reported by tests, minimum 10"
    );
    let w = words_of(&verdict_of(Kind::Vacuous, Some(4), 3), &NONE);
    assert_eq!(
        (w.test_passed, w.rule_exercised.state),
        ("passed", "below_minimum")
    );
    assert_eq!(
        w.rule_exercised.text,
        "4 distinct cases reported by tests, minimum 10"
    );
    let w = words_of(&verdict_of(Kind::Vacuous, Some(1), 3), &NONE);
    assert_eq!(
        w.rule_exercised.text,
        "1 distinct case reported by tests, minimum 10"
    );
    let w = words_of(&verdict_of(Kind::Fail, None, 3), &NONE);
    assert_eq!(
        (
            w.test_passed,
            w.rule_exercised.state,
            w.rule_exercised.text.as_str()
        ),
        ("failed", "not_measured", "")
    );
    let w = words_of(&verdict_of(Kind::Missing, None, 1), &NONE);
    assert_eq!(
        (w.test_passed, w.rule_exercised.state),
        ("not_run", "not_measured")
    );
}

#[test]
fn a_drift_row_never_reads_met_and_takes_test_passed_from_the_outcomes() {
    let o = ok(CHECK);
    let drifted = one(
        &spec("REF-01", 10, &[CHECK]),
        &[],
        &o,
        &["REF-01".to_string()],
    );
    let w = words_of(&drifted, &NONE);
    assert_eq!(
        (w.test_passed, w.rule_exercised.state),
        ("passed", "not_measured")
    );
    let new_rule = verdicts(
        &spec("REF-01", 10, &[CHECK]),
        &[],
        &o,
        &["REF-02".to_string()],
    );
    let w = words_of(new_rule.iter().find(|x| x.rule == "REF-02").unwrap(), &NONE);
    assert_eq!(
        (w.test_passed, w.rule_exercised.state),
        ("not_run", "not_measured")
    );
}

#[test]
fn the_words_are_independent_of_the_model() {
    let w = words_of(&verdict_of(Kind::Pass, Some(10), 1), &NONE);
    assert_eq!(w.model_checked, Explored::Not("no_state_rules"));
    let e = Explored::Explored {
        states: 4,
        bound: 1,
    };
    let w = words_of(&verdict_of(Kind::Pass, Some(10), 1), &e);
    assert_eq!((w.model_checked, w.proof), (e, "none"));
}
