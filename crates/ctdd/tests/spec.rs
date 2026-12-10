mod common;
use arbitre_ctdd::check::{Exploration, Finding, Severity};
use arbitre_ctdd::examples::{Mark, of_rule};
use arbitre_ctdd::model::State;
use arbitre_ctdd::sort::{Sort, Sorts};
use arbitre_ctdd::spec::{Spec, build, parse, print};
use common::{fake::FakeSymbols, law};
use std::collections::BTreeSet;

const PRICING: &str = include_str!("laws/pricing.law");
const GOLDEN: &str = include_str!("laws/pricing.spec");

fn members(m: &[&str]) -> Sort {
    Sort::Enum(m.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>())
}

/// Hand-built so the golden does not depend on `infer`; `ci_zones` and `stock_service` have no sort.
fn sorts() -> Sorts {
    let e = [
        ("auto_discount", Sort::Percent),
        ("catalogue_price", Sort::FromCode),
        ("discount", Sort::Percent),
        ("final_price", Sort::FromCode),
        ("go_gesture", Sort::Entity),
        ("go_gesture.status", members(&["Expired"])),
        ("profile", members(&["Employee", "Management"])),
        ("quote", Sort::Entity),
        ("quote.cost_price", Sort::Numeric),
        ("quote.final_price", Sort::Numeric),
        ("quote.status", members(&["Draft", "Sent", "Signed"])),
        ("request", Sort::Entity),
        ("stock_a", Sort::Numeric),
        ("stock_b", Sort::Numeric),
        ("target", members(&["Production"])),
    ];
    Sorts(e.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// 3 states reached at length 0, one terminal state (Signed, Expired, disarmed).
fn exploration() -> Exploration {
    Exploration {
        vars: vec![
            "quote.status".into(),
            "go_gesture.status".into(),
            "TMP-01.armed".into(),
        ],
        reached: vec![3],
        findings: vec![Finding {
            code: "terminal",
            severity: Severity::Note,
            rule: None,
            length: Some(0),
            path: vec![],
            guard: None,
            states: vec![State(vec![2, 0, 0])],
            detail: String::new(),
        }],
    }
}

fn spec_of(src: &str) -> Spec {
    build(&law(src), &sorts(), &FakeSymbols::pricing(), &exploration())
}

fn refusal(when: &str) -> String {
    format!("\\domain t\n\\refusal REF-01 \"r\"\n\\when {when}\n\\reject \\with x\n")
}

fn examples(src: &str) -> Vec<(Mark, String, String)> {
    of_rule(&law(src).rules[0])
        .into_iter()
        .map(|e| (e.mark, e.subject, e.value))
        .collect()
}

fn ex(mark: Mark, subject: &str, value: &str) -> (Mark, String, String) {
    (mark, subject.into(), value.into())
}

#[test]
fn pricing_spec_is_the_golden() {
    assert_eq!(print(&spec_of(PRICING)), GOLDEN);
}

#[test]
fn examples_per_sort() {
    use Mark::{In, Out};
    assert_eq!(
        examples(&refusal("length(note) > 500")),
        [
            ex(Out, "length(note)", "500"),
            ex(In, "length(note)", "501")
        ]
    );
    assert_eq!(
        examples(&refusal("discount > 50%")),
        [ex(Out, "discount", "50%"), ex(In, "discount", "51%")]
    );
    assert_eq!(
        examples(&refusal("price >= 1.50")),
        [ex(Out, "price", "1.49"), ex(In, "price", "1.50")]
    );
    assert_eq!(
        examples(&refusal("age > 15min")),
        [ex(Out, "age", "900000ms"), ex(In, "age", "900001ms")]
    );
    assert_eq!(
        examples(&refusal("x = 3")),
        [ex(Out, "x", "2"), ex(In, "x", "3"), ex(Out, "x", "4")]
    );
    assert_eq!(
        examples(&refusal("x < 5")),
        [ex(In, "x", "4"), ex(Out, "x", "5")]
    );
    // No literal, no example.
    assert_eq!(examples(&refusal("a < b")), vec![]);
}

#[test]
fn deadline_probes() {
    let src = "\\domain t\n\\temporal TMP-01 \"t\"\n\\when a \\created\n\\expires_in 2h\n\\then a.s \\becomes E\n";
    assert_eq!(
        examples(src),
        [
            ex(Mark::Probe, "expires_in", "7199999ms"),
            ex(Mark::Probe, "expires_in", "7200000ms"),
            ex(Mark::Probe, "expires_in", "7200001ms"),
        ]
    );
}

#[test]
fn spec_round_trips() {
    let spec = parse(GOLDEN).expect("golden parses");
    assert_eq!(spec.domain, "pricing");
    assert_eq!(spec.rules.len(), 7);
    assert_eq!(print(&spec), GOLDEN);
    let bad = "\\spec pricing \\law_hash ab\n\\bogus x\n";
    let e = parse(bad).expect_err("unknown keyword");
    assert_eq!((e.code, e.line), ("spec_malformed", 2));
}

#[test]
fn obligation_per_primitive() {
    let got: Vec<(String, String)> = spec_of(PRICING)
        .rules
        .into_iter()
        .map(|r| (r.id, r.obligation))
        .collect();
    let want = [
        ("DEG-01", "fallback_holds"),
        ("INV-01", "holds"),
        ("POL-01", "matrix"),
        ("PROP-01", "holds_on_pairs"),
        ("REF-01", "refuse_and_unchanged"),
        ("TMP-01", "probes_around_deadline"),
        ("TR-01", "allowed_succeed_others_refused"),
    ];
    assert_eq!(got, want.map(|(a, b)| (a.to_string(), b.to_string())));
}

#[test]
fn min_activations_follow_the_rigor() {
    let min = |rigor: &str| {
        let s = spec_of(&PRICING.replace("\\rigor Full", rigor));
        s.rules
            .iter()
            .map(|r| r.min_activations)
            .collect::<Vec<_>>()
    };
    assert_eq!(min("\\rigor Full"), [10; 7]);
    assert_eq!(min("\\rigor Std"), [3; 7]);
    assert_eq!(min("\\rigor Gen"), [1; 7]);
}

#[test]
fn spec_is_stable() {
    assert_eq!(print(&spec_of(PRICING)), print(&spec_of(PRICING)));
    let blocks: Vec<&str> = PRICING.trim_end().split("\n\n").collect();
    let mut reordered = vec![blocks[0]];
    reordered.extend(blocks[1..].iter().rev());
    let reordered = reordered.join("\n\n") + "\n";
    assert_ne!(reordered, PRICING);
    assert_eq!(print(&spec_of(&reordered)), GOLDEN);
}
