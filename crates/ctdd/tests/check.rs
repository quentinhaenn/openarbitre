mod common;
use arbitre_ctdd::check::{Exploration, Finding, Severity, explore};
use arbitre_ctdd::model::{State, Step};
use arbitre_ctdd::sort::infer;
use common::{law, st};

const CHANTIER: &str = include_str!("laws/chantier.law");
const CHANTIER_V0: &str = include_str!("laws/chantier_v0.law");
const TIMED: &str = include_str!("laws/timed.law");

fn run(src: &str) -> Exploration {
    let law = law(src);
    let (sorts, _) = infer(&law);
    explore(&law, &sorts)
}

fn with<'a>(e: &'a Exploration, code: &str) -> Vec<&'a Finding> {
    e.findings.iter().filter(|f| f.code == code).collect()
}

fn errors(e: &Exploration) -> Vec<&'static str> {
    e.findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.code)
        .collect()
}

fn step(rule: &str, allow: usize) -> Step {
    Step {
        rule: rule.into(),
        allow,
        element: None,
    }
}

/// A one-variable law: `\initial s = A`, then `body` (transition items), then `extra` rules.
fn tiny(body: &str, extra: &str) -> String {
    format!("\\domain t\n\\transition TR-01 \"t\"\n\\initial s = A\n{body}\n{extra}")
}

#[test]
fn the_phase_cycle_is_coherent_up_to_8() {
    let e = run(CHANTIER);
    assert_eq!(errors(&e), Vec::<&str>::new());
    assert_eq!(e.reached, [1, 3, 5, 7, 9, 11, 13, 15, 17]);
}

#[test]
fn the_v0_phase_cycle_breaks_its_invariant() {
    let e = run(CHANTIER_V0);
    let broken = with(&e, "invariant_broken");
    assert_eq!(broken.len(), 1, "one finding: the first length that breaks");
    let f = broken[0];
    assert_eq!(f.rule.as_deref(), Some("INV-01"));
    assert_eq!(f.length, Some(1));
    assert_eq!(f.path, vec![]);
    assert_eq!(f.states, vec![st("CITV", "C")]);
    assert_eq!(f.severity, Severity::Error);
}

#[test]
fn an_invariant_break_comes_with_the_shortest_path() {
    let src = tiny(
        "\\allow s A \\becomes B\n\\allow s B \\becomes C",
        "\\invariant INV-01 \"never C\"\n\\forall w\n\\ensure s != C",
    );
    let e = run(&src);
    let broken = with(&e, "invariant_broken");
    assert_eq!(broken.len(), 1);
    assert_eq!(broken[0].path, vec![step("TR-01", 0), step("TR-01", 1)]);
    assert_eq!(
        broken[0].states,
        vec![st("ABC", "A"), st("ABC", "B"), st("ABC", "C")]
    );
    assert_eq!(broken[0].guard, None);
}

#[test]
fn a_break_through_an_unknown_guard_is_a_warning_naming_it() {
    let src = tiny(
        "\\allow s A \\becomes B \\when ok(x)",
        "\\invariant INV-01 \"never B\"\n\\forall w\n\\ensure s != B",
    );
    let e = run(&src);
    let broken = with(&e, "invariant_broken");
    assert_eq!(broken.len(), 1);
    assert_eq!(broken[0].severity, Severity::Warning);
    assert!(broken[0].guard.as_deref().unwrap_or("").contains("ok"));
}

#[test]
fn unreachable_and_contradiction() {
    let e = run(&tiny("\\allow s A \\becomes B\n\\forbid s \\becomes C", ""));
    let un = with(&e, "unreachable");
    assert_eq!(un.len(), 1);
    assert!(un[0].detail.contains('C'), "{}", un[0].detail);

    // Both items live in TR-01: the rule id stands for the lines (the tree keeps no item span).
    let e = run(&tiny(
        "\\allow s A \\becomes B\n\\forbid s \\becomes B \\given s \\was A",
        "",
    ));
    let c = with(&e, "contradiction");
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].rule.as_deref(), Some("TR-01"));
    assert!(c[0].detail.contains('B'), "{}", c[0].detail);
    assert_eq!(c[0].severity, Severity::Error);
}

#[test]
fn terminal_states_are_listed_not_errors() {
    let e = run(&tiny("\\allow s A \\becomes B", ""));
    assert_eq!(errors(&e), Vec::<&str>::new());
    let t = with(&e, "terminal");
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].states, vec![st("AB", "B")]);
    assert_eq!(t[0].severity, Severity::Note);
    assert_eq!(e.reached, [2]);
}

#[test]
fn the_cap_stops_and_says_so() {
    let src = "\\domain big\n\\bound 13\n\\transition TR-01 \"t\"\n\\forall e \\in l\n\\initial e.s = A\n\
               \\allow e.s A \\becomes B\n\\allow e.s B \\becomes C\n\\allow e.s C \\becomes A\n";
    let e = run(src);
    let f = with(&e, "state_space_too_large");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].length, Some(13));
    assert_eq!(e.reached.iter().sum::<usize>(), 1_000_001);
}

#[test]
fn a_temporal_rule_arms_and_fires() {
    let e = run(TIMED);
    assert_eq!(e.reached, [3]);
    // g.status: Done 0, Expired 1, Pending 2; armed byte last. Done stays armed (`\unless` holds).
    let t = with(&e, "terminal");
    assert_eq!(t.len(), 1);
    let mut states: Vec<State> = t[0].states.clone();
    states.sort();
    assert_eq!(states, vec![State(vec![0, 1]), State(vec![1, 0])]);
    assert_eq!(errors(&e), Vec::<&str>::new());
    assert_eq!(with(&e, "unreachable"), Vec::<&Finding>::new());
}

#[test]
fn a_collision_is_refused() {
    let e = run(&tiny("\\allow s A \\becomes B \\and s \\becomes C", ""));
    let c = with(&e, "move_collision");
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].rule.as_deref(), Some("TR-01"));
    assert_eq!(c[0].severity, Severity::Error);
}

#[test]
fn no_initial_is_not_explored() {
    let e = run("\\domain t\n\\transition TR-01 \"t\"\n\\allow s A \\becomes B\n");
    let n = with(&e, "not_explored");
    assert_eq!(n.len(), 1);
    assert_eq!(n[0].severity, Severity::Warning);
}

#[test]
fn bound_header_changes_the_lengths() {
    let src = CHANTIER.replacen("\\rigor Full\n", "\\rigor Full\n\\bound 3\n", 1);
    assert_eq!(run(&src).reached, [1, 3, 5, 7]);
}

#[test]
fn unreachable_is_judged_over_all_lengths() {
    // Length 0 reaches no member, yet every member is reached at some length.
    assert_eq!(with(&run(CHANTIER), "unreachable"), Vec::<&Finding>::new());
}

#[test]
fn same_law_same_findings() {
    assert_eq!(run(CHANTIER_V0), run(CHANTIER_V0));
    assert_eq!(run(TIMED), run(TIMED));
}
