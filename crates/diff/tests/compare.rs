//! ST-24: union and weakenings, pure and through `run_union` (RG-ST24-4 to 7, cases 2, 3, 7 to 13, 19, 20).

mod common;

use arbitre_core::{conforms, encode};
use arbitre_diff::compare::{loosened, union, weakened};
use arbitre_diff::facts::{Reader, Snapshot};
use arbitre_diff::invariants::{Invariants, parse};
use arbitre_diff::report::{Weakened, output_schema};
use arbitre_diff::{Report, run_union};
use common::Fake;

fn invs(body: &str) -> Invariants {
    let f = Fake;
    let readers: [&dyn Reader; 1] = [&f];
    parse(&format!("format = 1\n{body}"), &readers).expect("valid fixture")
}

fn rule(name: &str, desc: &str, from: &str, line: &str) -> String {
    format!(
        "[[invariant]]\nname = \"{name}\"\ndescription = \"{desc}\"\nfrom = \"{from}\"\n{line}\n"
    )
}

fn imports(name: &str, from: &str, list: &str) -> String {
    rule(name, "d", from, &format!("never_imports = [{list}]"))
}

fn names(i: &Invariants) -> Vec<&str> {
    i.invariants.iter().map(|x| x.name.as_str()).collect()
}

fn one(body: &str) -> arbitre_diff::invariants::Invariant {
    invs(body).invariants.remove(0)
}

fn run(base: &Invariants, head: &Invariants, files: &[(&str, &str)]) -> Report {
    let f = Fake;
    let readers: [&dyn Reader; 1] = [&f];
    run_union(
        base,
        head,
        ("abc", vec![]),
        &Snapshot::from_files(files),
        &readers,
    )
}

fn kinds(r: &Report) -> Vec<(&str, &str, usize)> {
    r.weakened
        .iter()
        .map(|w| (w.invariant.as_str(), w.kind.as_str(), w.violations))
        .collect()
}

#[test]
fn union_is_head_then_base_not_repeated() {
    let a = imports("a", "fake:a", "\"fake:b\"");
    let b = imports("b", "fake:a", "\"fake:c\"");
    let a_loose = imports("a", "fake:a", "\"fake:z\"");
    let base = invs(&format!("{a}{b}"));
    // Identical copy of `a` is not doubled; `b` is dropped by head so it comes back.
    assert_eq!(names(&union(&base, &invs(&a))), ["a", "b"]);
    // Same name, different content: both versions apply, head's first.
    let u = union(&base, &invs(&a_loose));
    assert_eq!(names(&u), ["a", "a", "b"]);
    assert_eq!(u.invariants[0], invs(&a_loose).invariants[0]);
    // Nothing at base: head as is. Nothing at head: base as is.
    assert_eq!(union(&Invariants::default(), &base), base);
    assert_eq!(union(&base, &Invariants::default()), base);
}

#[test]
fn union_never_loses_a_base_invariant_unless_identical() {
    let base = invs(&format!(
        "{}{}",
        imports("a", "fake:a", "\"fake:b\""),
        imports("b", "fake:a", "\"fake:c\"")
    ));
    for head in [
        invs(""),
        invs(&imports("a", "fake:a", "\"fake:b\", \"fake:q\"")),
        invs(&imports("b", "fake:zz", "\"fake:c\"")),
        base.clone(),
    ] {
        let u = union(&base, &head);
        for b in &base.invariants {
            assert!(u.invariants.contains(b), "{b:?} lost for head {head:?}");
        }
        for h in &head.invariants {
            assert!(u.invariants.contains(h));
        }
    }
}

#[test]
fn loosened_table() {
    let imp = |from: &str, list: &str| one(&imports("x", from, list));
    let calls = |list: &str| {
        one(&rule(
            "x",
            "d",
            "fake:a",
            &format!("never_calls = [{list}]"),
        ))
    };
    let typed = |words: &str, types: &str| {
        one(&rule(
            "x",
            "d",
            "fake:a",
            &format!("values_named = [{words}]\nnever_typed_as = [{types}]"),
        ))
    };
    let base = imp("fake:a", "\"fake:b\", \"fake:c\"");
    // Equal, extra entry, broader from, broader entry: not loosened.
    assert!(!loosened(&base, &base));
    assert!(!loosened(
        &base,
        &imp("fake:a", "\"fake:b\", \"fake:c\", \"fake:d\"")
    ));
    assert!(!loosened(&base, &imp("fake:a", "\"fake:b\", \"fake:c\"")));
    assert!(!loosened(
        &imp("fake:a/b", "\"fake:x/y\""),
        &imp("fake:a", "\"fake:x\"")
    ));
    // Dropped entry; scope narrowed; entry narrowed.
    assert!(loosened(&base, &imp("fake:a", "\"fake:b\"")));
    assert!(loosened(&base, &imp("fake:a/m", "\"fake:b\", \"fake:c\"")));
    assert!(loosened(
        &imp("fake:a", "\"fake:x\""),
        &imp("fake:a", "\"fake:x/y\"")
    ));
    // Family changed, both ways.
    assert!(loosened(&base, &calls("\"fake:b/c\"")));
    assert!(loosened(&calls("\"fake:b/c\""), &base));
    assert!(!loosened(
        &calls("\"fake:b/c\""),
        &calls("\"fake:b/c\", \"fake:d/e\"")
    ));
    assert!(loosened(
        &calls("\"fake:b/c\", \"fake:d/e\""),
        &calls("\"fake:b/c\"")
    ));
    // Typed: a word or a type missing.
    let t = typed("\"amount\", \"price\"", "\"fake:f/ff\"");
    assert!(!loosened(
        &t,
        &typed(
            "\"amount\", \"price\", \"cost\"",
            "\"fake:f/ff\", \"fake:f/gg\""
        )
    ));
    assert!(loosened(&t, &typed("\"amount\"", "\"fake:f/ff\"")));
    assert!(loosened(
        &t,
        &typed("\"amount\", \"price\"", "\"fake:f/gg\"")
    ));
}

#[test]
fn removed_and_violated_reports_the_base_violation() {
    let base = invs(&format!(
        "{}{}",
        imports("core-alone", "fake:a", "\"fake:s\""),
        imports("core-no-b", "fake:a", "\"fake:b\"")
    ));
    let head = invs(&imports("core-alone", "fake:a", "\"fake:s\""));
    let r = run(&base, &head, &[("a/x.fake", "import b/c\n")]);
    assert!(r.failed());
    assert_eq!(r.violations.len(), 1);
    assert_eq!(r.violations[0].invariant, "core-no-b");
    assert_eq!(r.violations[0].at, "a/x.fake:1:8");
    assert_eq!(kinds(&r), [("core-no-b", "removed", 1)]);
    assert_eq!(r.invariants, 2);
    assert_eq!(
        r.headline(),
        "diff check failed: 1 violation, 1 invariant weakened"
    );
}

#[test]
fn removed_with_clean_code_is_an_alert_not_a_failure() {
    let base = invs(&imports("core-no-b", "fake:a", "\"fake:b\""));
    let r = run(&base, &invs(""), &[("a/x.fake", "x\n")]);
    assert!(!r.failed());
    assert_eq!(kinds(&r), [("core-no-b", "removed", 0)]);
    let v = r.to_value();
    conforms(&output_schema(), &v).unwrap();
    assert!(
        encode(&v).contains(r#""counts":{"bypassed":0,"changed_files":0,"#),
        "{}",
        encode(&v)
    );
}

#[test]
fn loosened_entry_dropped_reports_violation_of_the_base_entry() {
    let base = invs(&imports("r", "fake:a", "\"fake:b\", \"fake:c\""));
    let head = invs(&imports("r", "fake:a", "\"fake:b\""));
    let r = run(&base, &head, &[("a/x.fake", "import c/z\n")]);
    assert!(r.failed());
    assert_eq!(r.violations.len(), 1);
    assert_eq!(kinds(&r), [("r", "loosened", 1)]);
    assert_eq!(
        r.weakened[0].detail,
        "loosened (scope narrowed / forbidden entries dropped / rule changed); the base version still applies"
    );
}

#[test]
fn scope_narrowed_still_catches_the_code_outside_the_new_scope() {
    let base = invs(&imports("r", "fake:a", "\"fake:b\""));
    let head = invs(&imports("r", "fake:a/m", "\"fake:b\""));
    let files = [("a/m/x.fake", "x\n"), ("a/o/y.fake", "import b/q\n")];
    let r = run(&base, &head, &files);
    assert_eq!(r.violations.len(), 1);
    assert_eq!(r.violations[0].at, "a/o/y.fake:1:8");
    assert_eq!(kinds(&r), [("r", "loosened", 1)]);
}

#[test]
fn stronger_reworded_or_added_raises_nothing() {
    let base = invs(&imports("r", "fake:a", "\"fake:b\""));
    let head = invs(&format!(
        "{}{}",
        rule(
            "r",
            "a new description",
            "fake:a",
            "never_imports = [\"fake:b\", \"fake:c\"]"
        ),
        imports("extra", "fake:a", "\"fake:q\"")
    ));
    let r = run(&base, &head, &[("a/x.fake", "x\n")]);
    assert_eq!(kinds(&r), []);
    assert!(!r.failed());
}

#[test]
fn both_versions_fire_one_violation_with_the_head_description() {
    let base = invs(&rule("r", "A", "fake:a", "never_imports = [\"fake:b\"]"));
    let head = invs(&rule(
        "r",
        "B",
        "fake:a",
        "never_imports = [\"fake:b\", \"fake:c\"]",
    ));
    let r = run(&base, &head, &[("a/x.fake", "import b/q\n")]);
    assert_eq!(r.violations.len(), 1);
    assert_eq!(r.violations[0].description, "B");
    assert_eq!(kinds(&r), []);
}

#[test]
fn only_the_base_fires_keeps_the_base_description() {
    let base = invs(&rule(
        "r",
        "A",
        "fake:a",
        "never_imports = [\"fake:b\", \"fake:c\"]",
    ));
    let head = invs(&rule("r", "B", "fake:a", "never_imports = [\"fake:b\"]"));
    let r = run(&base, &head, &[("a/x.fake", "import c/q\n")]);
    assert_eq!(r.violations.len(), 1);
    assert_eq!(r.violations[0].description, "A");
}

#[test]
fn scope_lost_is_flagged_for_a_rule_that_existed() {
    let both = imports("r", "fake:a", "\"fake:b\"");
    let (base, head) = (invs(&both), invs(&both));
    let r = run(&base, &head, &[("k/x.fake", "x\n")]);
    assert_eq!(kinds(&r), [("r", "scope_empty", 0)]);
    assert_eq!(r.suspect.len(), 1);
    assert!(!r.failed());
    // A rule added by the PR that matches nothing is only `suspect`.
    let r = run(&Invariants::default(), &head, &[("k/x.fake", "x\n")]);
    assert_eq!(kinds(&r), []);
    assert_eq!(r.suspect.len(), 1);
}

#[test]
fn a_removed_rule_with_no_scope_is_removed_only() {
    let base = invs(&imports("r", "fake:a", "\"fake:b\""));
    let r = run(&base, &invs(""), &[("k/x.fake", "x\n")]);
    assert_eq!(kinds(&r), [("r", "removed", 0)]);
}

#[test]
fn bypass_added_lifts_the_unreadable_entry_and_is_reported() {
    let rule_b = imports("r", "fake:a", "\"fake:b\"");
    let bypass = "[[bypass]]\nfile = \"a/x.fake\"\ninvariant = \"r\"\nreason = \"checked\"\n";
    let base = invs(&rule_b);
    let head = invs(&format!("{rule_b}{bypass}"));
    let files = [("a/x.fake", "BROKEN\n")];
    let r = run(&base, &head, &files);
    assert!(!r.failed(), "{:?}", r.unreadable);
    assert_eq!(r.bypassed.len(), 1);
    assert_eq!(
        r.weakened,
        [Weakened {
            invariant: "r".into(),
            kind: "bypass_added".into(),
            detail: "bypass added for a/x.fake; check it by hand".into(),
            violations: 0,
        }]
    );
    // Without the bypass the file fails the check; a base bypass is no alert.
    assert!(run(&base, &base, &files).failed());
    let both = invs(&format!("{rule_b}{bypass}"));
    assert_eq!(kinds(&run(&both, &both, &files)), []);
}

#[test]
fn weakened_is_sorted_by_invariant_then_kind() {
    let base = invs(&format!(
        "{}{}",
        imports("z", "fake:a", "\"fake:b\""),
        imports("a", "fake:k", "\"fake:b\"")
    ));
    let head = invs(&imports("a", "fake:k", "\"fake:b\""));
    let r = run(&base, &head, &[("k/x.fake", "x\n")]);
    assert_eq!(kinds(&r), [("z", "removed", 0)]);
    let out = weakened(&base, &Invariants::default(), &[], &[], &[]);
    let order: Vec<&str> = out.iter().map(|w| w.invariant.as_str()).collect();
    assert_eq!(order, ["a", "z"]);
}

#[test]
fn counts_count_distinct_names_and_the_report_is_stable() {
    let base = invs(&imports("r", "fake:a", "\"fake:b\", \"fake:c\""));
    let head = invs(&imports("r", "fake:a", "\"fake:b\""));
    let files = [("a/x.fake", "import c/z\n")];
    let r = run(&base, &head, &files);
    assert_eq!(r.invariants, 1);
    let again = run(&base, &head, &[("a/x.fake", "import c/z\n")]);
    assert_eq!(encode(&r.to_value()), encode(&again.to_value()));
}
