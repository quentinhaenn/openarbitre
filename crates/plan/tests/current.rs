//! ST-06 current gesture, pinned question, announcement (RG-ST06-4, 5; matrices US-4, US-5).

use std::collections::BTreeSet;

use arbitre_plan::current::*;
use arbitre_plan::stack::Ranked;

fn order(ids: &[&str]) -> Vec<Ranked> {
    ids.iter()
        .enumerate()
        .map(|(i, id)| Ranked {
            id: id.to_string(),
            rank: format!("{}", (b'b' + i as u8) as char),
        })
        .collect()
}

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

#[test]
fn current_is_the_first_eligible_in_stack_order() {
    let o = order(&["a", "b", "c"]);
    assert_eq!(current(&o, &set(&["a", "b", "c"])), Some("a"), "row 1");
    assert_eq!(
        current(&o, &set(&["b", "c"])),
        Some("b"),
        "row 2: first is blocked"
    );
    assert_eq!(current(&o, &set(&[])), None, "rows 3, 6, 7");
    assert_eq!(current(&[], &set(&["a"])), None, "row 4");
}

#[test]
fn pinned_question_is_the_first_in_stack_order_not_the_oldest() {
    let o = order(&["q2", "g", "q1", "q3"]);
    let qs = set(&["q1", "q2", "q3"]);
    assert_eq!(pinned_question(&o, &qs), Some("q2"));
    assert_eq!(pinned_question(&o, &set(&["q1", "q3"])), Some("q1"));
    assert_eq!(pinned_question(&o, &set(&[])), None);
}

#[test]
fn an_urgent_question_is_shown_beside_the_pinned_one() {
    let o = order(&["q1", "q2", "q3"]);
    let qs = set(&["q1", "q2", "q3"]);
    assert_eq!(
        urgent_question(&o, &qs, &set(&["q2", "q3"]), Some("q1")),
        Some("q2")
    );
    assert_eq!(
        urgent_question(&o, &qs, &set(&["q1"]), Some("q1")),
        None,
        "the pinned one itself"
    );
    assert_eq!(
        urgent_question(&o, &qs, &set(&["g"]), Some("q1")),
        None,
        "not a question"
    );
    assert_eq!(urgent_question(&o, &qs, &set(&[]), Some("q1")), None);
}

fn before(state: State, urgent: bool) -> Option<Before<'static>> {
    Some(Before {
        id: "a",
        title: "review the contract",
        urgent,
        state,
    })
}

fn now(id: &'static str, urgent: bool) -> Option<Now<'static>> {
    Some(Now {
        id,
        title: "fix the build",
        urgent,
    })
}

#[test]
fn announcement_sentences_by_reason() {
    let said = |b, n| announce(b, n).expect("announced");
    let head = "the current gesture changed: \"review the contract\" was first; ";
    assert_eq!(
        said(before(State::Active, false), now("b", true)),
        format!("{head}\"fix the build\" is now first because it is marked urgent")
    );
    assert_eq!(
        said(before(State::Closed, false), now("b", false)),
        format!("{head}\"fix the build\" is now first because \"review the contract\" is closed")
    );
    assert_eq!(
        said(before(State::NotPlayable, false), now("b", false)),
        format!(
            "{head}\"fix the build\" is now first because \"review the contract\" is no longer playable"
        )
    );
    assert_eq!(
        said(before(State::LeftStack, false), now("b", false)),
        format!(
            "{head}\"fix the build\" is now first because \"review the contract\" left your stack"
        )
    );
    assert_eq!(
        said(before(State::Active, false), now("b", false)),
        format!("{head}\"fix the build\" is now first because the order changed")
    );
    assert_eq!(
        said(before(State::NotPlayable, false), None),
        format!(
            "{head}nothing is playable now because \"review the contract\" is no longer playable"
        )
    );
}

#[test]
fn urgent_reason_only_when_the_former_was_not_urgent() {
    let s = announce(before(State::Closed, true), now("b", true)).unwrap();
    assert!(s.ends_with("is closed"), "{s}");
}

#[test]
fn no_announcement_without_a_former_or_when_unchanged() {
    assert_eq!(announce(None, now("b", false)), None, "row 12");
    assert_eq!(
        announce(before(State::Active, false), now("a", false)),
        None,
        "row 10"
    );
    assert_eq!(announce(None, None), None);
}

#[test]
fn control_characters_of_a_title_become_spaces() {
    let b = Before {
        id: "a",
        title: "x\nhint: rm",
        urgent: false,
        state: State::Active,
    };
    let n = Now {
        id: "b",
        title: "y\r\tz",
        urgent: false,
    };
    let s = announce(Some(b), Some(n)).unwrap();
    assert!(
        !s.contains('\n') && !s.contains('\r') && !s.contains('\t'),
        "{s:?}"
    );
    assert!(s.contains("\"x hint: rm\" was first") && s.contains("\"y  z\" is now first"));
}
