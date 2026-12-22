mod common;
use anvil_ctdd::check::{Exploration, Severity};
use anvil_ctdd::sort::Sorts;
use anvil_ctdd::spec::{Spec, build};
use anvil_ctdd::symbols::Report;
use anvil_ctdd::trace::{Input, LawFile, Task, check};
use common::{fake::FakeSymbols, law};

const PRICING: &str = include_str!("laws/pricing.law");

fn file(path: &str, src: &str) -> LawFile {
    LawFile {
        path: path.into(),
        law: law(src),
    }
}

fn spec_of(src: &str) -> Spec {
    let exp = Exploration {
        vars: vec![],
        reached: vec![],
        findings: vec![],
    };
    build(&law(src), &Sorts::default(), &FakeSymbols::pricing(), &exp)
}

fn with<'a>(r: &'a [Report], code: &str) -> Vec<&'a Report> {
    r.iter().filter(|x| x.diag.code == code).collect()
}

fn run(
    laws: &[LawFile],
    syms: &FakeSymbols,
    committed: &[Spec],
    base: &[Spec],
    tasks: Option<&[Task]>,
    done: bool,
) -> Vec<Report> {
    check(&Input {
        laws,
        syms,
        committed,
        base,
        tasks,
        phase_skeleton_done: done,
    })
}

fn pricing_only(syms: &FakeSymbols) -> Vec<Report> {
    run(
        &[file("laws/pricing.law", PRICING)],
        syms,
        &[],
        &[],
        None,
        true,
    )
}

#[test]
fn a_rule_without_a_test_is_no_check() {
    let syms = FakeSymbols::new()
        .test("rust:pricing::tests::a", &["INV-01", "REF-01", "POL-01"])
        .test("rust:pricing::tests::b", &["TR-01", "TMP-01", "DEG-01"]);
    let r = pricing_only(&syms);
    let nc = with(&r, "no_check");
    assert_eq!(nc.len(), 1);
    assert!(nc[0].diag.message.contains("PROP-01"));
    assert_eq!((nc[0].severity, nc[0].diag.line()), (Severity::Error, 28));
    assert_eq!(nc[0].file, "laws/pricing.law");
    let before = run(
        &[file("laws/pricing.law", PRICING)],
        &syms,
        &[],
        &[],
        None,
        false,
    );
    assert_eq!(with(&before, "no_check")[0].severity, Severity::Warning);
    // Every rule tagged: nothing to report.
    assert_eq!(
        with(&pricing_only(&FakeSymbols::pricing()), "no_check").len(),
        0
    );
}

#[test]
fn a_tag_for_no_rule_is_unknown() {
    let syms = FakeSymbols::pricing().test("rust:pricing::tests::stray", &["INV-09"]);
    let r = pricing_only(&syms);
    let u = with(&r, "unknown_rule_tag");
    assert_eq!(u.len(), 1);
    assert!(u[0].diag.message.contains("stray"));
    assert!(u[0].diag.message.contains("INV-09"));
    assert_eq!(u[0].severity, Severity::Error);
}

#[test]
fn new_and_changed_rules_must_be_planned() {
    let base = spec_of(PRICING);
    let now = PRICING.replace("> 50%", "> 51%")
        + "\n\\refusal REF-02 \"New\"\n\\when discount > 80%\n\\reject \\with authorization_required\n";
    let tasks = [Task {
        line: 12,
        rules: vec!["REF-02".into()],
    }];
    let r = run(
        &[file("laws/pricing.law", &now)],
        &FakeSymbols::pricing(),
        &[],
        &[base],
        Some(&tasks),
        true,
    );
    let np = with(&r, "rule_not_planned");
    assert_eq!(np.len(), 1, "{np:?}");
    assert!(np[0].diag.message.contains("REF-01"));
    assert_eq!(np[0].severity, Severity::Error);
}

#[test]
fn an_id_is_unique_in_the_project() {
    let other = "\\domain chantier\n\n\\invariant INV-01 \"x\"\n\\forall a\n\\ensure a.b = 1\n";
    let laws = [
        file("laws/chantier.law", other),
        file("laws/pricing.law", PRICING),
    ];
    let r = run(&laws, &FakeSymbols::pricing(), &[], &[], None, true);
    let d = with(&r, "duplicate_id");
    assert_eq!(d.len(), 1);
    assert_eq!(
        (d[0].file.as_str(), d[0].diag.line()),
        ("laws/pricing.law", 4)
    );
    assert!(
        d[0].diag.message.contains("laws/chantier.law:3"),
        "{}",
        d[0].diag.message
    );
    assert!(
        d[0].diag.message.contains("laws/pricing.law:4"),
        "{}",
        d[0].diag.message
    );
    assert_eq!(d[0].severity, Severity::Error);
}

#[test]
fn a_task_citing_no_such_rule() {
    let tasks = [
        Task {
            line: 6,
            rules: vec!["REF-01".into()],
        },
        Task {
            line: 7,
            rules: vec!["REF-99".into()],
        },
    ];
    let r = run(
        &[file("laws/pricing.law", PRICING)],
        &FakeSymbols::pricing(),
        &[],
        &[],
        Some(&tasks),
        true,
    );
    let u = with(&r, "unknown_rule");
    assert_eq!(u.len(), 1);
    assert_eq!(u[0].diag.line(), 7);
    assert!(u[0].diag.message.contains("REF-99"));
}

#[test]
fn drift_is_named_per_rule() {
    let committed = spec_of(&PRICING.replace("> 50%", "> 51%"));
    let r = run(
        &[file("laws/pricing.law", PRICING)],
        &FakeSymbols::pricing(),
        &[committed],
        &[],
        None,
        true,
    );
    let d = with(&r, "spec_drift");
    assert_eq!(d.len(), 1);
    assert!(d[0].diag.message.contains("REF-01"));
    assert_eq!(d[0].diag.line(), 9);
    // Same law, same spec: no drift.
    let same = run(
        &[file("laws/pricing.law", PRICING)],
        &FakeSymbols::pricing(),
        &[spec_of(PRICING)],
        &[],
        None,
        true,
    );
    assert_eq!(with(&same, "spec_drift").len(), 0);
}

// ST-209 T-18: a change of `\rigor` is drift in both directions (pilot amendment of wave 1).
// Raising or lowering the rigor moves every rule's minimum, so every rule of the law reads drifted.

fn rigor_drift(committed_rigor: &str, now_rigor: &str) -> Vec<Report> {
    let committed =
        spec_of(&PRICING.replace("\\rigor Full", &format!("\\rigor {committed_rigor}")));
    run(
        &[file(
            "laws/pricing.law",
            &PRICING.replace("\\rigor Full", &format!("\\rigor {now_rigor}")),
        )],
        &FakeSymbols::pricing(),
        &[committed],
        &[],
        None,
        true,
    )
}

#[test]
fn lowering_the_rigor_is_drift_on_every_rule() {
    let r = rigor_drift("Full", "Std");
    let d = with(&r, "spec_drift");
    let mut ids: Vec<&str> = d
        .iter()
        .map(|x| x.diag.message.split_whitespace().nth(1).unwrap())
        .collect();
    ids.sort();
    assert_eq!(
        ids,
        [
            "DEG-01", "INV-01", "POL-01", "PROP-01", "REF-01", "TMP-01", "TR-01"
        ]
    );
    assert!(
        d.iter()
            .all(|x| x.severity == Severity::Error && x.file == "laws/pricing.law")
    );
    assert!(
        d[0].diag
            .message
            .contains("\\rigor changed from Full to Std"),
        "{}",
        d[0].diag.message
    );
}

#[test]
fn raising_the_rigor_is_drift_on_every_rule() {
    let r = rigor_drift("Std", "Full");
    let d = with(&r, "spec_drift");
    assert_eq!(d.len(), 7, "{d:?}");
    assert!(
        d[0].diag
            .message
            .contains("\\rigor changed from Std to Full"),
        "{}",
        d[0].diag.message
    );
}

#[test]
fn an_unchanged_rigor_is_not_drift() {
    assert_eq!(with(&rigor_drift("Full", "Full"), "spec_drift").len(), 0);
}
