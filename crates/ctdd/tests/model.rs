mod common;
use arbitre_ctdd::model::{State, Step, build, initial, next};
use arbitre_ctdd::sort::infer;
use common::{law, show, st};
use std::collections::BTreeSet;

const CHANTIER: &str = include_str!("laws/chantier.law");
const CITV: &str = "CITV";

fn model(src: &str, len: usize) -> arbitre_ctdd::model::Model {
    let law = law(src);
    let (sorts, _) = infer(&law);
    build(&law, &sorts, len)
}

fn shown(alphabet: &str, states: impl IntoIterator<Item = State>) -> BTreeSet<String> {
    states.into_iter().map(|s| show(alphabet, &s)).collect()
}

fn set(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn successors(m: &arbitre_ctdd::model::Model, alphabet: &str, from: &str) -> BTreeSet<String> {
    shown(
        alphabet,
        next(m, &st(alphabet, from)).into_iter().map(|(_, s)| s),
    )
}

#[test]
fn initial_opens_the_first_phase() {
    for (len, want) in [(0, ""), (1, "I"), (3, "ICC")] {
        let init = initial(&model(CHANTIER, len));
        assert_eq!(init, vec![st(CITV, want)], "length {len}");
    }
}

#[test]
fn next_of_icc() {
    // ToValidate when pilot; Validated plus the next opened when not; `phase.pilot` unknown: both.
    let m = model(CHANTIER, 3);
    assert_eq!(successors(&m, CITV, "ICC"), set(&["TCC", "VIC"]));
}

#[test]
fn reopen_closes_every_later_phase() {
    let m = model(CHANTIER, 3);
    let steps = next(&m, &st(CITV, "VVT"));
    let reopen = |element: usize| -> Vec<String> {
        steps
            .iter()
            .filter(|(s, _)| s.rule == "TR-01" && s.allow == 4 && s.element == Some(element))
            .map(|(_, t)| show(CITV, t))
            .collect()
    };
    assert_eq!(reopen(0), ["ICC"]);
    assert_eq!(reopen(1), ["VIC"]);
}

#[test]
fn compound_moves_read_the_state_before() {
    let src = "\\domain t\n\\transition TR-01 \"t\"\n\\forall e \\in l\n\\initial e.s = A\n\
               \\allow e.s A \\becomes B \\and \\forall x \\in l \\when x.s = B : x.s \\becomes C\n";
    let m = model(src, 2);
    let steps = next(&m, &st("ABC", "AA"));
    let on = |element: usize| -> Vec<String> {
        steps
            .iter()
            .filter(|(s, _)| s.element == Some(element))
            .map(|(_, t)| show("ABC", t))
            .collect()
    };
    // Read after the step, element 0 would be B and then C: "CA".
    assert_eq!(on(0), ["BA"]);
    assert_eq!(on(1), ["AB"]);
    assert_eq!(
        steps[0].0,
        Step {
            rule: "TR-01".into(),
            allow: 0,
            element: Some(0)
        }
    );
}

#[test]
fn an_unknown_guard_explores_both() {
    let law = |when: &str| {
        format!(
            "\\domain t\n\\transition TR-01 \"t\"\n\\initial s = A\n\\allow s A \\becomes B \\when {when}\n"
        )
    };
    let m = model(&law("ok(x)"), 0);
    assert_eq!(successors(&m, "AB", "A"), set(&["B"]));
    // An enum guard is known: `s = B` is false in "A".
    let m = model(&law("s = B"), 0);
    assert_eq!(successors(&m, "AB", "A"), set(&[]));
}

#[test]
fn a_temporal_rule_adds_an_armed_byte() {
    // g.status members Done 0, Expired 1, Pending 2; then the armed byte of TMP-01.
    let m = model(include_str!("laws/timed.law"), 0);
    assert_eq!(initial(&m), vec![State(vec![2, 1])]);
    let from_pending = next(&m, &State(vec![2, 1]));
    assert_eq!(
        from_pending,
        vec![
            (
                Step {
                    rule: "TR-01".into(),
                    allow: 0,
                    element: None
                },
                State(vec![0, 1])
            ),
            (
                Step {
                    rule: "TMP-01".into(),
                    allow: 0,
                    element: None
                },
                State(vec![1, 0])
            ),
        ]
    );
    assert_eq!(next(&m, &State(vec![0, 1])), vec![]);
    assert_eq!(next(&m, &State(vec![1, 0])), vec![]);
}
