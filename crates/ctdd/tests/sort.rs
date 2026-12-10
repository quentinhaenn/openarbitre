mod common;
use arbitre_ctdd::Diagnostic;
use arbitre_ctdd::sort::{Sort, Sorts, infer};
use common::law;
use std::collections::BTreeSet;

const PRICING: &str = include_str!("laws/pricing.law");
const CHANTIER: &str = include_str!("laws/chantier.law");
const RUNS: &str = include_str!("laws/runs.law");

fn sorts_of(src: &str) -> (Sorts, Vec<Diagnostic>) {
    infer(&law(src))
}

fn members(m: &[&str]) -> Sort {
    Sort::Enum(m.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>())
}

fn codes(d: &[Diagnostic]) -> Vec<&'static str> {
    d.iter().map(|d| d.code).collect()
}

/// A refusal on `when`, so one-line conditions get a rule of their own.
fn refusals(whens: &[&str]) -> String {
    let mut s = String::from("\\domain t\n");
    for (i, w) in whens.iter().enumerate() {
        s += &format!(
            "\\refusal REF-{:02} \"r\"\n\\when {w}\n\\reject \\with x\n",
            i + 1
        );
    }
    s
}

#[test]
fn pricing_sorts() {
    let (s, d) = sorts_of(PRICING);
    assert_eq!(codes(&d), Vec::<&str>::new());
    assert_eq!(s.get("discount"), Some(&Sort::Percent));
    assert_eq!(
        s.get("profile"),
        Some(&members(&["Employee", "Management"]))
    );
    assert_eq!(s.get("quote"), Some(&Sort::Entity));
    assert_eq!(s.get("quote.final_price"), Some(&Sort::Numeric));
    assert_eq!(s.get("quote.cost_price"), Some(&Sort::Numeric));
    assert_eq!(s.get("final_price"), Some(&Sort::FromCode));
    assert_eq!(s.get("catalogue_price"), Some(&Sort::FromCode));
    assert_eq!(s.get("auto_discount"), Some(&Sort::Percent));
}

#[test]
fn an_equality_with_no_evidence_is_from_code() {
    let src = "\\domain t\n\\invariant INV-01 \"i\"\n\\forall w\n\\ensure a = b\n";
    let (s, d) = sorts_of(src);
    assert_eq!(codes(&d), Vec::<&str>::new());
    assert_eq!(
        (s.get("a"), s.get("b")),
        (Some(&Sort::FromCode), Some(&Sort::FromCode))
    );
    let typed = "\\domain t\n\\invariant INV-01 \"i\"\n\\forall w\n\\ensure a = b \\and a > 3\n";
    let (s, _) = sorts_of(typed);
    assert_eq!(
        (s.get("a"), s.get("b")),
        (Some(&Sort::Int), Some(&Sort::Int))
    );
}

#[test]
fn chantier_sorts() {
    let (s, _) = sorts_of(CHANTIER);
    let state = "work_item.phases[].state";
    assert_eq!(
        s.get(state),
        Some(&members(&[
            "Closed",
            "InProgress",
            "ToValidate",
            "Validated"
        ]))
    );
    assert_eq!(s.get("work_item.phases[].pilot"), Some(&Sort::Bool));
    assert!(matches!(s.get("work_item.phases"), Some(Sort::List(_))));
    assert_eq!(s.get("note"), Some(&Sort::Text));
    assert_eq!(s.get("length(note)"), Some(&Sort::Int));
    // p, q, x and phase are all elements of the list: one key.
    for var in ["p.state", "q.state", "x.state", "phase.state"] {
        assert_eq!(s.get(var), None, "{var} is not a key of its own");
    }
}

#[test]
fn runs_sorts() {
    let (s, _) = sorts_of(RUNS);
    assert_eq!(s.get("run.limit"), Some(&Sort::Duration));
    assert_eq!(s.get("usage_window.resets_at"), Some(&Sort::Instant));
}

#[test]
fn the_keyword_not_the_name_makes_an_instant() {
    let t = |d: &str| {
        format!(
            "\\domain x\n\\temporal TMP-01 \"t\"\n\\when g \\created\n{d}\n\\then g.status \\becomes Expired\n"
        )
    };
    let (s, _) = sorts_of(&t("\\expires_in g.ends_at"));
    assert_eq!(s.get("g.ends_at"), Some(&Sort::Duration));
    let (s, _) = sorts_of(&t("\\at g.limit"));
    assert_eq!(s.get("g.limit"), Some(&Sort::Instant));
}

#[test]
fn a_path_with_two_sorts_is_a_conflict() {
    // Rules on lines 2 and 5; the message names both rule lines as `line N`.
    let (_, d) = sorts_of(&refusals(&["d > 50%", "d > 2h"]));
    assert_eq!(codes(&d), ["sort_conflict"]);
    assert_eq!(d[0].line, 5);
    assert!(d[0].message.contains("line 2"), "{}", d[0].message);
}

#[test]
fn int_and_decimal_compare_other_pairs_do_not() {
    let (s, d) = sorts_of(&refusals(&["x > 1.5", "x > 2"]));
    assert_eq!(d, vec![]);
    assert_eq!(s.get("x"), Some(&Sort::Decimal));
    let (_, d) = sorts_of(&refusals(&["x > 50%", "x = Draft"]));
    assert_eq!(codes(&d), ["sort_conflict"]);
    let (_, d) = sorts_of(&refusals(&["50% < 2h"]));
    assert_eq!(codes(&d), ["sort_mismatch"]);
}

#[test]
fn minus_is_for_instants_only() {
    let (s, d) = sorts_of(&refusals(&["a.at - b.at > 5s"]));
    assert_eq!(d, vec![]);
    assert_eq!(s.get("a.at"), Some(&Sort::Instant));
    assert_eq!(s.get("b.at"), Some(&Sort::Instant));
    let (s, d) = sorts_of(&refusals(&["x > 3", "y > 3", "x - y > 3"]));
    assert!(codes(&d).contains(&"arithmetic_refused"), "{d:?}");
    assert_eq!(s.get("x"), Some(&Sort::Int));
    assert_eq!(s.get("y"), Some(&Sort::Int));
}

#[test]
fn enum_members_are_the_values_named() {
    let src = "\\domain t\n\\transition TR-01 \"t\"\n\\initial quote.status = Draft\n\
               \\allow quote.status Draft \\becomes Sent\n\\allow quote.status Sent \\becomes Signed\n";
    let (s, d) = sorts_of(src);
    assert_eq!(d, vec![]);
    assert_eq!(
        s.get("quote.status"),
        Some(&members(&["Draft", "Sent", "Signed"]))
    );
}
