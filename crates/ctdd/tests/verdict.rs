//! ST-133 T-2 red tests: one verdict per rule (lang 9.2).
use anvil_ctdd::ast::Rigor;
use anvil_ctdd::spec::{Spec, SpecRule};
use anvil_ctdd::verdict::{Kind, Line, Outcome, Record, Verdict, records, verdicts};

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

fn hit(id: &str, case: &str) -> Record {
    Record {
        case: Some(case.into()),
        ..rec(Line::Hit, id, None)
    }
}

/// `n` hits on `n` distinct cases.
fn hits(id: &str, n: usize) -> Vec<Record> {
    (0..n).map(|i| hit(id, &format!("case-{i}"))).collect()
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

#[test]
fn ten_hits_and_both_examples_pass() {
    let mut r = hits("REF-01", 10);
    r.extend([read("REF-01", 0), read("REF-01", 1)]);
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!(
        (v.rule.as_str(), v.kind, v.blocking),
        ("REF-01", Kind::Pass, false)
    );
}

// E-1 RG-E1-3. RED until T-4: hits are counted, not distinct cases.
#[test]
fn ten_hits_of_one_case_count_once_and_are_vacuous() {
    let mut r: Vec<Record> = (0..10).map(|_| hit("REF-01", "same")).collect();
    r.extend([read("REF-01", 0), read("REF-01", 1)]);
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, true));
    assert!(v.detail.contains("1 of 10"), "{}", v.detail);
}

#[test]
fn nine_hits_is_vacuous_and_blocks_in_full() {
    let mut r = hits("REF-01", 9);
    r.extend([read("REF-01", 0), read("REF-01", 1)]);
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, true));
    assert!(v.detail.contains("9 of 10"), "{}", v.detail);
    let mut r = hits("REF-01", 2);
    r.extend([read("REF-01", 0), read("REF-01", 1)]);
    let v = one(&spec("REF-01", 3, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, false));
    assert!(v.detail.contains("2 of 3"), "{}", v.detail);
}

#[test]
fn rigor_decides_blocking_not_the_minimum() {
    let mut s = spec("REF-01", 10, &[CHECK]);
    s.rigor = Rigor::Std;
    let v = one(&s, &hits("REF-01", 3), &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, false));
    let mut s = spec("REF-01", 3, &[CHECK]);
    s.rigor = Rigor::Full;
    let v = one(&s, &hits("REF-01", 2), &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, true));
}

#[test]
fn an_example_never_read_is_vacuous() {
    let mut r = hits("REF-01", 10);
    r.push(read("REF-01", 0));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!((v.kind, v.blocking), (Kind::Vacuous, true));
    assert!(v.detail.contains("example 1"), "{}", v.detail);
    assert!(!v.detail.contains("example 0"), "{}", v.detail);
}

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
fn a_drifted_rule_is_drift_whatever_the_rest() {
    let mut r = hits("REF-01", 10);
    r.extend([read("REF-01", 0), read("REF-01", 1)]);
    let v = one(
        &spec("REF-01", 10, &[CHECK]),
        &r,
        &ok(CHECK),
        &["REF-01".to_string()],
    );
    assert_eq!((v.kind, v.blocking), (Kind::Drift, true));
}

#[test]
fn records_of_other_rules_do_not_count() {
    let mut r = hits("REF-02", 10);
    r.extend([read("REF-02", 0), read("REF-02", 1)]);
    r.extend(hits("REF-01", 4));
    let v = one(&spec("REF-01", 10, &[CHECK]), &r, &ok(CHECK), &[]);
    assert_eq!(v.kind, Kind::Vacuous);
    assert!(v.detail.contains("4 of 10"), "{}", v.detail);
}

#[test]
fn a_malformed_record_line_is_skipped_and_reported() {
    // E-1 RG-E1-2. RED until T-4: the three-field hit is not parsed yet.
    let good = "call\tREF-01\nhit\tREF-01\tcase-a\nexample\tREF-01\t1\n";
    let (clean, d) = records(good);
    assert_eq!(d, vec![]);
    assert_eq!(
        clean,
        vec![
            rec(Line::Call, "REF-01", None),
            hit("REF-01", "case-a"),
            read("REF-01", 1)
        ]
    );
    let (r, d) = records("call\tREF-01\nnot a record\nhit\tREF-01\tcase-a\nexample\tREF-01\t1\n");
    assert_eq!(r, clean);
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!((d[0].code, d[0].line), ("record_malformed", 2));
}

// E-1 RG-E1-2. RED until T-4: the old two-field hit and an empty key are still accepted or mis-parsed.
#[test]
fn a_hit_without_a_key_or_with_an_empty_one_is_malformed() {
    let (r, d) = records("hit\tREF-01\nhit\tREF-01\t\nhit\tREF-01\tk\n");
    assert_eq!(r, vec![hit("REF-01", "k")]);
    assert_eq!(d.iter().map(|x| x.line).collect::<Vec<_>>(), vec![1, 2]);
    assert!(d.iter().all(|x| x.code == "record_malformed"));
}
