//! ST-252 T-1, T-2, T-3: the cycle rules of a delegated work item (RG-252-1..12), pure.
//! Red until the coder: the skeleton refuses the delegate event, decides nothing on a submit,
//! continues no run and changes no message.

mod view_common;

use anvil_agents::chantier::{
    Actor, Alert, Applied, Call, Chantier, End, Entry, PilotEvent, Said, Spec, State, Step,
    Submission, Submitter, builtin_full, builtin_light,
};
use anvil_agents::delegation::{
    After, Class, Continued, after_run, classify, continue_key, continue_run, needed_denial,
};
use anvil_agents::machine::owed_launch;
use anvil_agents::provider::RunEnd;
use anvil_agents::refusal::*;
use anvil_agents::view::*;
use anvil_agents::wake::{PushKind, push_text};
use view_common::*;

const P1: &str = "1111111111111111111111111111111111111111111111111111111111111111";

fn call(rev: u64) -> Call<'static> {
    Call {
        actor: Actor::Pilot,
        rev,
        payload: P1,
        lazy_digest: "",
        now: 10,
    }
}

/// The step of an accepted event; the panic names the refusal (the value that is wrong).
fn accepted(r: Result<Applied, Refusal>) -> Step {
    match r {
        Ok(Applied::Step(s)) => s,
        Ok(Applied::Replay { at }) => panic!("replay at {at}"),
        Err(e) => panic!("refused: {} ({})", e.id, e.reason),
    }
}

/// The id of the refusal of an event, `None` when it was accepted.
fn refused_id(r: Result<Applied, Refusal>) -> Option<&'static str> {
    r.err().map(|e| e.id)
}

/// The step of an accepted submit; the panic names the refusal.
fn accepted_submit(r: Result<Step, Refusal>) -> Step {
    match r {
        Ok(s) => s,
        Err(e) => panic!("refused: {} ({})", e.id, e.reason),
    }
}

/// The `(id, field)` of the refusal of a submit, `None` when it was accepted.
fn refused_submit(r: Result<Step, Refusal>) -> Option<(&'static str, String)> {
    r.err().map(|e| (e.id, e.field))
}

/// Submit and validate each role in turn (pilot decisions).
fn advance(mut c: Chantier, roles: &[&str]) -> Chantier {
    for role in roles {
        c = c.submit(role, "s-1", 2).unwrap().next;
        c = c.decide("validate", 3).unwrap().next;
    }
    c
}

/// Push one history entry directly: the skeleton refuses the events that would write it.
fn push(c: &mut Chantier, kind: &str, phase: &str, by: &str, note: &str) {
    let at = c.history.last().map_or(1, |e| e.at + 1);
    c.history.push(Entry {
        at,
        kind: kind.into(),
        phase: phase.into(),
        by: by.into(),
        note: note.into(),
        actor: Actor::of_by(by),
        ..Entry::default()
    });
}

fn histories(c: &Chantier) -> Vec<(&str, &str, &str)> {
    c.history
        .iter()
        .map(|e| (e.kind.as_str(), e.phase.as_str(), e.by.as_str()))
        .collect()
}

fn who<'a>(c: &Chantier, role: &'a str) -> Submitter<'a> {
    Submitter {
        role,
        id: "s-2",
        attempt: Some(c.attempt()),
        released: false,
    }
}

fn sub<'a>(c: &Chantier, head: &'a str) -> Submission<'a> {
    Submission {
        expected_rev: c.rev(),
        head,
        digest: "d1",
        warnings: &[],
        change: None,
    }
}

/// `da` in progress under a delegation: rev 4, attempt 3.
fn da_delegated() -> Chantier {
    let mut c = advance(Chantier::create(&builtin_full(), "system", 1), &["planner"]);
    push(&mut c, "delegated", "", "pilot", "");
    c
}

// ---- RG-252-1: the delegation ----

// CTDD: RG-252-1
#[test]
fn delegate_is_admitted_in_progress_and_to_validate_only() {
    let ev = PilotEvent::Delegate { on: true };
    assert_eq!(ev.option(), "delegate");
    assert_eq!(ev.canonical(), "delegate");
    // in progress: admitted, one `delegated` entry by the pilot, nothing else moves
    let c = Chantier::create(&builtin_full(), "system", 1);
    let s = accepted(c.apply(&ev, &call(1)));
    assert_eq!(
        histories(&s.next),
        [("created", "", "system"), ("delegated", "", "pilot")]
    );
    let e = s.next.history.last().unwrap();
    assert_eq!(e.event, format!("1:delegate:{P1}"));
    assert_eq!((e.actor, e.by.as_str()), (Actor::Pilot, "pilot"));
    assert!(s.open.is_none());
    assert_eq!(s.next.attempt(), 1, "a delegation starts no attempt");
    assert_eq!(s.next.phases[0].state, State::InProgress);
    assert_eq!(s.next.alert, Alert::None);
    assert!(s.next.delegated());
    // to validate: admitted too
    let c = Chantier::create(&builtin_full(), "system", 1)
        .submit("planner", "s-1", 2)
        .unwrap()
        .next;
    assert!(accepted(c.apply(&ev, &call(2))).next.delegated());
    // all validated: refused phase_transition_refused
    let done = advance(
        Chantier::create(&builtin_light(), "system", 1),
        &["planner", "codeur", "reviewer"],
    );
    let e = refused_id(done.apply(&ev, &call(done.rev())));
    assert_eq!(e, Some(PHASE_TRANSITION_REFUSED));
    // final: refused chantier_ended
    let fin = done.finish(End::Ended, "system", 9);
    let e = refused_id(fin.apply(&ev, &call(fin.rev())));
    assert_eq!(e, Some(CHANTIER_ENDED));
}

// CTDD: RG-252-1
#[test]
fn granting_twice_and_withdrawing_without_a_grant_are_refused() {
    let c = Chantier::create(&builtin_full(), "system", 1);
    let grant = PilotEvent::Delegate { on: true };
    let withdraw = PilotEvent::Delegate { on: false };
    assert_eq!(withdraw.option(), "undelegate");
    assert_eq!(withdraw.canonical(), "undelegate");
    // grant once: accepted
    let g = accepted(c.apply(&grant, &call(1)));
    assert!(g.next.delegated());
    // grant again: refused
    let e = refused_id(g.next.apply(&grant, &call(g.next.rev())));
    assert_eq!(e, Some(PHASE_TRANSITION_REFUSED));
    // withdraw: accepted, one `undelegated` entry, delegated() false again
    let w = accepted(g.next.apply(&withdraw, &call(g.next.rev())));
    assert_eq!(
        histories(&w.next),
        [
            ("created", "", "system"),
            ("delegated", "", "pilot"),
            ("undelegated", "", "pilot")
        ]
    );
    assert!(!w.next.delegated());
    assert_eq!(w.next.attempt(), 1);
    // withdraw without a grant: refused
    let e = refused_id(c.apply(&withdraw, &call(1)));
    assert_eq!(e, Some(PHASE_TRANSITION_REFUSED));
}

// ---- RG-252-2: the verdict ----

// CTDD: RG-252-2
#[test]
fn bad_verdict_words_are_input_invalid() {
    // code in progress, no delegation: the word is checked whatever the delegation
    let c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton"],
    );
    for v in ["maybe", "Validate", "back-", "back-nope", "back-review"] {
        let said = Said {
            verdict: v,
            note: "n",
        };
        let e = refused_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h"), &said, 5));
        assert_eq!(e.map(|(id, _)| id), Some(INPUT_INVALID), "{v}");
    }
}

// CTDD: RG-252-2
#[test]
fn back_and_pilot_verdicts_need_a_note_of_at_most_500_characters() {
    let c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton"],
    );
    for v in ["back-skeleton", "pilot"] {
        let said = Said {
            verdict: v,
            note: "",
        };
        let e = refused_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h"), &said, 5));
        assert_eq!(e, Some((INPUT_INVALID, "note".into())), "{v}");
    }
    let five_hundred = "x".repeat(500);
    let said = Said {
        verdict: "back-skeleton",
        note: &five_hundred,
    };
    let s = accepted_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h"), &said, 5));
    assert_eq!(s.next.history.last().unwrap().verdict, "back-skeleton");
    let five_oh_one = "x".repeat(501);
    let said = Said {
        verdict: "back-skeleton",
        note: &five_oh_one,
    };
    let e = refused_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h"), &said, 5));
    assert_eq!(e, Some((INPUT_INVALID, "note".into())));
}

// CTDD: RG-252-2
#[test]
fn a_verdict_without_a_delegation_is_stored_and_decides_nothing() {
    let c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton"],
    );
    let said = Said {
        verdict: "back-skeleton",
        note: "  fix   the\nedge ",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h9"), &said, 5));
    let e = s.next.history.last().unwrap();
    assert_eq!((e.kind.as_str(), e.phase.as_str()), ("submitted", "code"));
    assert_eq!(e.verdict, "back-skeleton");
    assert_eq!(
        e.note, "fix the edge",
        "the note is cleaned like a pilot's note"
    );
    // the pilot decides: the phase waits with its decision item, no system entry
    assert_eq!(s.next.phases[3].state, State::ToValidate);
    assert_eq!(s.open.as_ref().map(|d| d.phase.as_str()), Some("code"));
    assert_eq!(s.next.attempt(), 7);
    assert_eq!(
        histories(&s.next).last(),
        Some(&("submitted", "code", "s-2"))
    );
}

// CTDD: RG-252-2
#[test]
fn da_and_review_need_a_verdict_under_a_delegation() {
    let said = Said::default();
    let c = da_delegated();
    let e = refused_submit(c.submit_said(&who(&c, "devil-advocate"), &sub(&c, "h"), &said, 5));
    assert_eq!(e, Some((INPUT_INVALID, "verdict".into())));
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton", "codeur"],
    );
    push(&mut c, "delegated", "", "pilot", "");
    let e = refused_submit(c.submit_said(&who(&c, "reviewer"), &sub(&c, "h"), &said, 5));
    assert_eq!(e, Some((INPUT_INVALID, "verdict".into())));
}

// CTDD: RG-252-2
#[test]
fn an_auto_phase_is_validated_by_the_session_under_a_delegation() {
    // one-phase cycle whose only phase is auto (pilot false), delegated
    let cycle = [Spec::new("only", &["codeur"], false)];
    let mut c = Chantier::create(&cycle, "system", 1);
    push(&mut c, "delegated", "", "pilot", "");
    let said = Said {
        verdict: "validate",
        note: "",
    };
    let r = c.submit_said(&who(&c, "codeur"), &sub(&c, "h1"), &said, 5);
    // accepted, and the phase is validated by the session as today: no system entry
    let s = match r {
        Ok(s) => s,
        Err(e) => panic!("refused: {} ({})", e.id, e.reason),
    };
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("delegated", "", "pilot"),
            ("submitted", "only", "s-2"),
            ("validated", "only", "s-2"),
        ]
    );
    assert_eq!(s.next.history[2].verdict, "validate");
    let e = s.next.history.last().unwrap();
    assert_eq!(
        (e.actor, e.by.as_str()),
        (Actor::Session, "s-2"),
        "validated by the session, not by the system"
    );
    assert!(s.open.is_none());
    assert_eq!(s.next.phases[0].state, State::Validated);
    assert_eq!(s.next.attempt(), 0, "every phase validated: attempt is 0");
}

// ---- RG-252-3: the decision table, one test per row ----

// CTDD: RG-252-3
#[test]
fn row_1_a_cycle_without_a_skeleton_phase_is_left_to_the_pilot() {
    let mut c = advance(
        Chantier::create(&builtin_light(), "system", 1),
        &["planner"],
    );
    push(&mut c, "delegated", "", "pilot", "");
    let said = Said {
        verdict: "validate",
        note: "",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h2"), &said, 5));
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("submitted", "sheet", "s-1"),
            ("validated", "sheet", "pilot"),
            ("delegated", "", "pilot"),
            ("submitted", "code", "s-2"),
        ]
    );
    let e = s.next.history.last().unwrap();
    assert_eq!(e.verdict, "validate");
    assert_eq!(s.next.phases[1].state, State::ToValidate);
    assert!(s.open.is_some(), "the pilot decides: one decision item");
    assert_eq!(s.next.attempt(), 3);
}

// CTDD: RG-252-3
#[test]
fn row_2_the_sheet_is_never_decided_by_the_system() {
    let said = Said {
        verdict: "validate",
        note: "",
    };
    // first sheet, delegated
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    push(&mut c, "delegated", "", "pilot", "");
    let s = accepted_submit(c.submit_said(&who(&c, "planner"), &sub(&c, "h1"), &said, 5));
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("delegated", "", "pilot"),
            ("submitted", "sheet", "s-2"),
        ]
    );
    assert_eq!(s.next.history.last().unwrap().verdict, "validate");
    assert!(s.open.is_some());
    assert_eq!(s.next.attempt(), 1);
    // revised sheet: validated once by the pilot, reopened, delegated
    let mut c = advance(Chantier::create(&builtin_full(), "system", 1), &["planner"]);
    // a back-<phase> decision on a phase in progress is refused today and stays so
    let e = c.decide_with("back-sheet", "x", 4).unwrap_err();
    assert_eq!(e.id, PHASE_TRANSITION_REFUSED);
    c = c.reopen("sheet", 4).unwrap().next;
    push(&mut c, "delegated", "", "pilot", "");
    let s = accepted_submit(c.submit_said(&who(&c, "planner"), &sub(&c, "h1b"), &said, 5));
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("submitted", "sheet", "s-1"),
            ("validated", "sheet", "pilot"),
            ("reopened", "sheet", "pilot"),
            ("delegated", "", "pilot"),
            ("submitted", "sheet", "s-2"),
        ]
    );
    assert_eq!(s.next.history.last().unwrap().verdict, "validate");
    assert_eq!(s.next.phases[0].state, State::ToValidate);
    assert!(s.open.is_some());
    assert_eq!(s.next.attempt(), 4);
}

// CTDD: RG-252-3
#[test]
fn row_3_a_pilot_verdict_waits_for_the_pilot() {
    let c = da_delegated();
    let said = Said {
        verdict: "pilot",
        note: "I will decide",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "devil-advocate"), &sub(&c, "h2"), &said, 5));
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("submitted", "sheet", "s-1"),
            ("validated", "sheet", "pilot"),
            ("delegated", "", "pilot"),
            ("submitted", "da", "s-2"),
        ]
    );
    let e = s.next.history.last().unwrap();
    assert_eq!(e.verdict, "pilot");
    assert_eq!(e.note, "I will decide");
    assert!(s.open.is_some());
    assert_eq!(s.next.attempt(), 3);
}

// CTDD: RG-252-3
#[test]
fn row_4_a_validate_on_the_last_phase_waits_for_the_pilot() {
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton", "codeur"],
    );
    push(&mut c, "delegated", "", "pilot", "");
    let said = Said {
        verdict: "validate",
        note: "",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "reviewer"), &sub(&c, "h5"), &said, 5));
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("submitted", "sheet", "s-1"),
            ("validated", "sheet", "pilot"),
            ("submitted", "da", "s-1"),
            ("validated", "da", "pilot"),
            ("submitted", "skeleton", "s-1"),
            ("validated", "skeleton", "pilot"),
            ("submitted", "code", "s-1"),
            ("validated", "code", "pilot"),
            ("delegated", "", "pilot"),
            ("submitted", "review", "s-2"),
        ]
    );
    let e = s.next.history.last().unwrap();
    assert_eq!(e.verdict, "validate");
    assert_eq!(s.next.phases[4].state, State::ToValidate);
    assert!(s.open.is_some());
    assert_eq!(s.next.attempt(), 9);
}

// CTDD: RG-252-3
#[test]
fn row_5_a_validate_is_validated_by_the_system() {
    let c = da_delegated();
    let rev = c.rev();
    let said = Said {
        verdict: "validate",
        note: "",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "devil-advocate"), &sub(&c, "h2"), &said, 5));
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("submitted", "sheet", "s-1"),
            ("validated", "sheet", "pilot"),
            ("delegated", "", "pilot"),
            ("submitted", "da", "s-2"),
            ("validated", "da", "system"),
        ]
    );
    let submitted = &s.next.history[4];
    assert_eq!(submitted.verdict, "validate");
    let e = s.next.history.last().unwrap();
    assert_eq!((e.actor, e.by.as_str()), (Actor::System, "system"));
    assert_eq!(e.event, format!("{rev}:delegated:validate"));
    assert!(s.open.is_none(), "the system decides: no decision item");
    assert_eq!(s.next.phases[1].state, State::Validated);
    assert_eq!(
        s.next.phases[2].state,
        State::InProgress,
        "the next phase opens"
    );
    assert_eq!(s.next.attempt(), 6);
    // an empty verdict on `code` reads as `validate` (code needs no verdict)
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton"],
    );
    push(&mut c, "delegated", "", "pilot", "");
    let s = accepted_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h4"), &Said::default(), 5));
    let e = s.next.history.last().unwrap();
    assert_eq!((e.kind.as_str(), e.by.as_str()), ("validated", "system"));
    assert!(s.open.is_none());
    assert_eq!(s.next.attempt(), 10);
}

// CTDD: RG-252-3
#[test]
fn row_6_a_contest_within_the_rounds_is_reopened_by_the_system() {
    // code -> back-skeleton
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton"],
    );
    push(&mut c, "delegated", "", "pilot", "");
    let rev = c.rev();
    let said = Said {
        verdict: "back-skeleton",
        note: "the test is wrong",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h4"), &said, 5));
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("submitted", "sheet", "s-1"),
            ("validated", "sheet", "pilot"),
            ("submitted", "da", "s-1"),
            ("validated", "da", "pilot"),
            ("submitted", "skeleton", "s-1"),
            ("validated", "skeleton", "pilot"),
            ("delegated", "", "pilot"),
            ("submitted", "code", "s-2"),
            ("reopened", "skeleton", "system"),
        ]
    );
    let submitted = &s.next.history[8];
    assert_eq!(submitted.verdict, "back-skeleton");
    assert_eq!(submitted.note, "the test is wrong");
    let e = s.next.history.last().unwrap();
    assert_eq!((e.actor, e.by.as_str()), (Actor::System, "system"));
    assert_eq!(
        e.note, "the test is wrong",
        "the reopened entry carries the note"
    );
    assert_eq!(e.event, format!("{rev}:delegated:back-skeleton"));
    assert!(s.open.is_none(), "the system decides: no decision item");
    let states: Vec<State> = s.next.phases.iter().map(|p| p.state).collect();
    assert_eq!(
        states,
        [
            State::Validated,
            State::Validated,
            State::InProgress,
            State::Closed,
            State::Closed
        ]
    );
    assert_eq!(s.next.attempt(), 10);
    // review -> back-code
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton", "codeur"],
    );
    push(&mut c, "delegated", "", "pilot", "");
    let rev = c.rev();
    let said = Said {
        verdict: "back-code",
        note: "fix it",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "reviewer"), &sub(&c, "h5"), &said, 5));
    let e = s.next.history.last().unwrap();
    assert_eq!(
        (e.kind.as_str(), e.phase.as_str(), e.by.as_str()),
        ("reopened", "code", "system")
    );
    assert_eq!(e.event, format!("{rev}:delegated:back-code"));
    assert!(s.open.is_none());
    assert_eq!(s.next.attempt(), 12);
}

// CTDD: RG-252-3
#[test]
fn row_7_any_other_return_waits_for_the_pilot() {
    let said = Said {
        verdict: "back-sheet",
        note: "rewrite",
    };
    // back-sheet from da
    let c = da_delegated();
    let s = accepted_submit(c.submit_said(&who(&c, "devil-advocate"), &sub(&c, "h2"), &said, 5));
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("submitted", "sheet", "s-1"),
            ("validated", "sheet", "pilot"),
            ("delegated", "", "pilot"),
            ("submitted", "da", "s-2"),
        ]
    );
    assert_eq!(s.next.history.last().unwrap().verdict, "back-sheet");
    assert!(s.open.is_some());
    assert_eq!(s.next.attempt(), 3);
    // back-sheet from review
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton", "codeur"],
    );
    push(&mut c, "delegated", "", "pilot", "");
    let s = accepted_submit(c.submit_said(&who(&c, "reviewer"), &sub(&c, "h5"), &said, 5));
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("submitted", "sheet", "s-1"),
            ("validated", "sheet", "pilot"),
            ("submitted", "da", "s-1"),
            ("validated", "da", "pilot"),
            ("submitted", "skeleton", "s-1"),
            ("validated", "skeleton", "pilot"),
            ("submitted", "code", "s-1"),
            ("validated", "code", "pilot"),
            ("delegated", "", "pilot"),
            ("submitted", "review", "s-2"),
        ]
    );
    assert_eq!(s.next.history.last().unwrap().verdict, "back-sheet");
    assert!(s.open.is_some());
    assert_eq!(s.next.attempt(), 9);
}

// CTDD: RG-252-3
#[test]
fn the_rounds_count_limits_the_system_reopens() {
    /// code in progress, delegated, `n` system reopens of skeleton since the last pilot
    /// decision, then the `extra` entries.
    fn build(n: usize, extra: &[(&str, &str)]) -> Chantier {
        let mut c = advance(
            Chantier::create(&builtin_full(), "system", 1),
            &["planner", "devil-advocate", "skeleton"],
        );
        push(&mut c, "delegated", "", "pilot", "");
        for _ in 0..n {
            push(&mut c, "reopened", "skeleton", "system", "");
        }
        for (kind, by) in extra {
            push(&mut c, kind, "", by, "");
        }
        c
    }
    fn contest(c: &Chantier) -> Result<Step, Refusal> {
        c.submit_said(
            &who(c, "codeur"),
            &sub(c, "h4"),
            &Said {
                verdict: "back-skeleton",
                note: "again",
            },
            5,
        )
    }
    // 2 reopens already: the 3rd round is allowed
    let s = accepted_submit(contest(&build(2, &[])));
    let e = s.next.history.last().unwrap();
    assert_eq!((e.kind.as_str(), e.by.as_str()), ("reopened", "system"));
    // 3 reopens already: the 4th is left to the pilot
    let s = accepted_submit(contest(&build(3, &[])));
    let e = s.next.history.last().unwrap();
    assert_eq!(e.kind, "submitted");
    assert_eq!(e.verdict, "back-skeleton");
    assert!(s.open.is_some());
    // granting again does not reset the count
    let s = accepted_submit(contest(&build(3, &[("delegated", "pilot")])));
    let e = s.next.history.last().unwrap();
    assert_eq!(e.kind, "submitted");
    assert_eq!(e.verdict, "back-skeleton");
    assert!(s.open.is_some());
    // a pilot decision resets it
    let s = accepted_submit(contest(&build(3, &[("resumed", "pilot")])));
    let e = s.next.history.last().unwrap();
    assert_eq!((e.kind.as_str(), e.by.as_str()), ("reopened", "system"));
}

// CTDD: RG-252-3
#[test]
fn an_auto_code_phase_between_pilot_phases_is_validated_by_the_session() {
    // sheet (pilot), code (auto), review (pilot), delegated
    let cycle = [
        Spec::new("sheet", &["planner"], true),
        Spec::new("code", &["codeur"], false),
        Spec::new("review", &["reviewer"], true),
    ];
    let mut c = Chantier::create(&cycle, "system", 1);
    c = c.submit("planner", "s-1", 2).unwrap().next;
    c = c.decide("validate", 3).unwrap().next;
    push(&mut c, "delegated", "", "pilot", "");
    let said = Said {
        verdict: "validate",
        note: "",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h2"), &said, 5));
    // one validated entry only, by the session: an auto phase is not routed through the system
    assert_eq!(
        histories(&s.next),
        [
            ("created", "", "system"),
            ("submitted", "sheet", "s-1"),
            ("validated", "sheet", "pilot"),
            ("delegated", "", "pilot"),
            ("submitted", "code", "s-2"),
            ("validated", "code", "s-2"),
        ]
    );
    assert_eq!(s.next.history[4].verdict, "validate");
    let e = s.next.history.last().unwrap();
    assert_eq!((e.actor, e.by.as_str()), (Actor::Session, "s-2"));
    assert!(s.open.is_none());
    assert_eq!(s.next.phases[1].state, State::Validated);
    assert_eq!(
        s.next.phases[2].state,
        State::InProgress,
        "the next phase opens"
    );
    assert_eq!(s.next.attempt(), 6);
}

// ---- RG-252-5: the commit a reopened phase starts on ----

// CTDD: RG-252-5
#[test]
fn a_contest_stores_no_commit_and_the_skeleton_starts_on_its_own_commit() {
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate"],
    );
    c = c.submit_with("skeleton", "s-3", "c3", &[], 4).unwrap().next;
    c = c.decide("validate", 5).unwrap().next;
    push(&mut c, "delegated", "", "pilot", "");
    // the code session contests a sealed test: verdict back-skeleton, head h9
    let said = Said {
        verdict: "back-skeleton",
        note: "the test is wrong",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "codeur"), &sub(&c, "h9"), &said, 6));
    let submitted = s
        .next
        .history
        .iter()
        .rev()
        .find(|e| e.kind == "submitted")
        .unwrap();
    assert_eq!(
        (submitted.head.as_str(), submitted.base.as_str()),
        ("", ""),
        "a contest stores no commit"
    );
    // the system reopens skeleton; its session starts on the skeleton's own commit
    let launch = owed_launch(&s.next, "st-252", None).map(|l| l.base);
    assert_eq!(launch, Some("c3".to_string()));
}

// CTDD: RG-252-5
#[test]
fn a_review_back_skeleton_starts_on_the_skeleton_commit_and_back_code_on_the_tip() {
    fn build() -> Chantier {
        let mut c = advance(
            Chantier::create(&builtin_full(), "system", 1),
            &["planner", "devil-advocate"],
        );
        c = c.submit_with("skeleton", "s-3", "c3", &[], 4).unwrap().next;
        c = c.decide("validate", 5).unwrap().next;
        c = c.submit_with("codeur", "s-4", "c4", &[], 6).unwrap().next;
        c = c.decide("validate", 7).unwrap().next;
        push(&mut c, "delegated", "", "pilot", "");
        c
    }
    // review hands over at c5 and is sent back to skeleton: the skeleton's own commit, not the tip
    let c = build();
    let said = Said {
        verdict: "back-skeleton",
        note: "test it again",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "reviewer"), &sub(&c, "c5"), &said, 8));
    assert_eq!(s.next.history.last().unwrap().kind, "reopened");
    let launch = owed_launch(&s.next, "st-252", None).map(|l| l.base);
    assert_eq!(launch, Some("c3".to_string()));
    // sent back to code: still the tip
    let c = build();
    let said = Said {
        verdict: "back-code",
        note: "fix it",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "reviewer"), &sub(&c, "c5"), &said, 8));
    assert_eq!(s.next.history.last().unwrap().kind, "reopened");
    let launch = owed_launch(&s.next, "st-252", None).map(|l| l.base);
    assert_eq!(launch, Some("c5".to_string()));
}

// CTDD: RG-252-5
#[test]
fn the_skeleton_starts_on_the_latest_handover_by_sheet_da_or_skeleton() {
    // RG-252-5 amended: the latest non-empty commit handed over by sheet, da or skeleton,
    // not skeleton's own latest and not the tip.
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    push(&mut c, "delegated", "", "pilot", "");
    let validate = Said {
        verdict: "validate",
        note: "",
    };
    // sheet handed over at c1, validated by the pilot (the sheet is never the system's)
    c = c.submit_with("planner", "s-1", "c1", &[], 2).unwrap().next;
    c = c.decide("validate", 3).unwrap().next;
    // da handed over at c2, validated by the system under the delegation
    let s =
        accepted_submit(c.submit_said(&who(&c, "devil-advocate"), &sub(&c, "c2"), &validate, 4));
    c = s.next;
    // skeleton handed over at c3, validated by the system
    let s = accepted_submit(c.submit_said(&who(&c, "skeleton"), &sub(&c, "c3"), &validate, 5));
    c = s.next;
    // skeleton c3 reopened by the pilot and handed over again at c4
    c = c.reopen("skeleton", 6).unwrap().next;
    let s = accepted_submit(c.submit_said(&who(&c, "skeleton"), &sub(&c, "c4"), &validate, 7));
    c = s.next;
    // the sheet reopened by the pilot and handed over at c6, validated by the pilot
    c = c.reopen("sheet", 8).unwrap().next;
    c = c.submit_with("planner", "s-1", "c6", &[], 9).unwrap().next;
    c = c.decide("validate", 10).unwrap().next;
    // da validated by the system, handing over c6: skeleton is in progress
    let s =
        accepted_submit(c.submit_said(&who(&c, "devil-advocate"), &sub(&c, "c6"), &validate, 11));
    let e = s.next.history.last().unwrap();
    assert_eq!(
        (e.kind.as_str(), e.phase.as_str(), e.by.as_str()),
        ("validated", "da", "system")
    );
    // skeleton starts on c6: sheet's later handover beats skeleton's own c4
    let launch = owed_launch(&s.next, "st-252", None).map(|l| l.base);
    assert_eq!(launch, Some("c6".to_string()));
}

// ---- RG-252-8: a session that ends without handing over ----

// CTDD: RG-252-8
#[test]
fn row_1_a_working_run_changes_nothing() {
    assert_eq!(
        after_run(
            RunEnd::Working,
            Continued::default(),
            false,
            false,
            false,
            false,
            Class::Unknown,
            None,
        ),
        After::Nothing
    );
    assert_eq!(
        after_run(
            RunEnd::Working,
            Continued {
                sent: 2,
                last_lost: true
            },
            true,
            false,
            false,
            false,
            Class::Unknown,
            None,
        ),
        After::Nothing
    );
    // contrast, red against the neutral stub: an ended run continues
    assert_eq!(
        after_run(
            RunEnd::Finished,
            Continued::default(),
            false,
            false,
            false,
            false,
            Class::Unknown,
            None,
        ),
        After::Continue
    );
}

// CTDD: RG-252-8
#[test]
fn row_2_a_waiting_question_or_push_changes_nothing() {
    assert_eq!(
        after_run(
            RunEnd::Finished,
            Continued::default(),
            false,
            true,
            false,
            false,
            Class::Unknown,
            None,
        ),
        After::Nothing
    );
    // waiting precedes the pilot's stop and the quota
    assert_eq!(
        after_run(
            RunEnd::Quota,
            Continued::default(),
            true,
            true,
            false,
            false,
            Class::Quota,
            None,
        ),
        After::Nothing
    );
    // contrast, red: the same run with nothing waiting holds
    assert_eq!(
        after_run(
            RunEnd::Quota,
            Continued::default(),
            true,
            false,
            false,
            false,
            Class::Quota,
            None,
        ),
        After::Hold("stopped")
    );
}

// CTDD: RG-252-8
#[test]
fn row_3_a_run_stopped_by_the_pilot_holds() {
    assert_eq!(
        after_run(
            RunEnd::Finished,
            Continued::default(),
            true,
            false,
            false,
            false,
            Class::Unknown,
            None,
        ),
        After::Hold("stopped")
    );
    // the stop precedes the quota row
    assert_eq!(
        after_run(
            RunEnd::Quota,
            Continued::default(),
            true,
            false,
            false,
            false,
            Class::Quota,
            None,
        ),
        After::Hold("stopped")
    );
}

// CTDD: RG-252-8
#[test]
fn row_4_a_quota_run_holds() {
    assert_eq!(
        after_run(
            RunEnd::Quota,
            Continued::default(),
            false,
            false,
            false,
            false,
            Class::Quota,
            None,
        ),
        After::Hold("quota")
    );
    // the quota precedes the runs row
    assert_eq!(
        after_run(
            RunEnd::Quota,
            Continued {
                sent: 2,
                last_lost: true
            },
            false,
            false,
            false,
            false,
            Class::Quota,
            None,
        ),
        After::Hold("quota")
    );
}

// CTDD: RG-252-8
#[test]
fn row_5_two_continuations_or_a_lost_last_one_hold() {
    let held = |sent, last_lost| {
        after_run(
            RunEnd::Finished,
            Continued { sent, last_lost },
            false,
            false,
            false,
            false,
            Class::Unknown,
            None,
        )
    };
    assert_eq!(
        held(2, false),
        After::Hold("runs"),
        "2 queued, whatever became of them"
    );
    assert_eq!(held(2, true), After::Hold("runs"));
    assert_eq!(held(3, false), After::Hold("runs"));
    assert_eq!(held(1, true), After::Hold("runs"), "the last one lost");
    // one confirmed continuation still continues
    assert_eq!(held(1, false), After::Continue);
}

// CTDD: RG-252-8
#[test]
fn row_6_the_ended_runs_continue() {
    for end in [
        RunEnd::Finished,
        RunEnd::Budget,
        RunEnd::Interrupted,
        RunEnd::Failed,
        RunEnd::Undetermined,
    ] {
        assert_eq!(
            after_run(
                end,
                Continued::default(),
                false,
                false,
                false,
                false,
                Class::Unknown,
                None,
            ),
            After::Continue,
            "{end:?}"
        );
    }
}

// CTDD: RG-252-8
#[test]
fn the_continue_push_says_how_to_go_on() {
    let k = PushKind::Continue { end: "quota" };
    assert_eq!(k.word(), "continue");
    let t = push_text(&k, "k-1");
    assert!(t.starts_with("Anvil: "), "{t}");
    assert!(t.ends_with(" [k-1]"), "{t}");
    assert!(t.contains("quota"), "{t}");
    assert!(t.contains("commit"), "{t}");
    assert!(t.contains("agents.chantier.submit"), "{t}");
}

/// Green against the skeleton: `continue_key`/`continue_run` are implemented plumbing.
#[test]
fn a_continue_key_roundtrips_its_run() {
    assert_eq!(continue_run(&continue_key("s-1", 3)), Some(3));
    assert_eq!(continue_run(&continue_key("vibe-s-9", 12)), Some(12));
    assert_eq!(continue_run("push-0123456789abcdef"), None);
    assert_eq!(continue_run(""), None);
    assert_eq!(continue_run("continue:s-1"), None);
}

// ---- RG-252-9: what the pilot sees ----

// CTDD: RG-252-1
#[test]
fn the_view_serves_the_delegate_verb() {
    // not delegated, in progress: `delegate` with on true
    let s = s0();
    let row = s
        .view()
        .actions
        .into_iter()
        .find(|r| r.action == "delegate");
    assert_eq!(
        row,
        Some(VerbRow {
            action: "delegate".into(),
            label: "Delegate".into(),
            name: "agents.chantier.delegate",
            option: String::new(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: false,
            expects: Expects {
                chantier: Some(NAME.into()),
                rev: Some(7),
                on: Some("true".into()),
                ..Expects::default()
            },
        })
    );
    // delegated: `undelegate` with on false, and no `delegate`
    let mut rec = at10_code_in_progress();
    push(&mut rec, "delegated", "", "pilot", "");
    let s = Scene::of(rec);
    let actions = s.actions();
    assert!(actions.contains(&"undelegate".to_string()), "{actions:?}");
    assert!(!actions.contains(&"delegate".to_string()), "{actions:?}");
    let row = s
        .view()
        .actions
        .into_iter()
        .find(|r| r.action == "undelegate");
    assert_eq!(
        row.map(|r| (r.label, r.option, r.expects.on, r.takes_note, r.confirm)),
        Some((
            "Withdraw the delegation".into(),
            String::new(),
            Some("false".into()),
            false,
            false
        ))
    );
    // all validated: the table refuses, no row
    let s = Scene::of(all_validated());
    assert!(!s.actions().contains(&"delegate".to_string()));
    assert!(!s.actions().contains(&"undelegate".to_string()));
}

// CTDD: RG-252-9
#[test]
fn a_hold_raises_no_live_session_even_while_the_record_runs() {
    let mut s = s0(); // code in progress, s-7 Running of attempt 7
    s.after = Some(After::Hold("quota"));
    let raised = s.raised();
    assert!(raised.contains(&"no_live_session"), "{raised:?}");
    assert!(!raised.contains(&"working"), "{raised:?}");
    let b = s.view().blocking.expect("a condition is raised");
    assert_eq!(
        (b.condition, b.owner.as_str()),
        ("no_live_session", "pilot")
    );
}

// CTDD: RG-252-9
#[test]
fn a_due_continuation_raises_launch_pending_not_no_live_session() {
    let mut s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Ended)]);
    s.after = Some(After::Continue);
    let raised = s.raised();
    assert!(raised.contains(&"launch_pending"), "{raised:?}");
    assert!(!raised.contains(&"no_live_session"), "{raised:?}");
    let b = s.view().blocking.expect("a condition is raised");
    assert_eq!(
        (b.condition, b.owner.as_str()),
        ("launch_pending", "system")
    );
}

// ---- RG-252-10, 11: the intention and the mandate of each phase ----

// CTDD: RG-252-11
#[test]
fn the_launch_message_carries_the_intention_and_the_hand_over() {
    let mut c = advance(Chantier::create(&builtin_full(), "system", 1), &["planner"]);
    c.intent = "Run the cycle alone".into();
    let m = owed_launch(&c, "st-252", Some("ST-252"))
        .expect("a launch is owed")
        .message;
    assert!(m.contains("Run the cycle alone"), "{m}");
    assert!(m.contains("agents.chantier.submit"), "{m}");
    assert!(m.contains("verdict"), "{m}");
    assert!(m.contains("note"), "{m}");
}

// CTDD: RG-252-11
#[test]
fn the_sheet_mandate_names_its_forms() {
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    c.intent = "Run the cycle alone".into();
    let m = owed_launch(&c, "st-252", Some("ST-252"))
        .expect("a launch is owed")
        .message;
    for line in [
        "**RG-",
        "**T-",
        "- Rules:",
        "- Files:",
        "- Reuse:",
        "zones.toml",
        "agents.chantier.submit",
        "verdict",
    ] {
        assert!(m.contains(line), "missing {line:?} in {m}");
    }
}

// CTDD: RG-252-11
#[test]
fn the_skeleton_and_code_mandates_name_their_forms() {
    // skeleton in progress, delegated (no intention): the delegation alone mandates
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate"],
    );
    push(&mut c, "delegated", "", "pilot", "");
    let m = owed_launch(&c, "st-252", Some("ST-252"))
        .expect("a launch is owed")
        .message;
    assert!(m.contains("CTDD: RG-"), "{m}");
    assert!(m.contains("on the line right above `#[test]`"), "{m}");
    assert!(m.contains("agents.chantier.submit"), "{m}");
    // code in progress, with an intention: how to contest a sealed test
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton"],
    );
    c.intent = "Run the cycle alone".into();
    let m = owed_launch(&c, "st-252", Some("ST-252"))
        .expect("a launch is owed")
        .message;
    assert!(m.contains("back-skeleton"), "{m}");
    assert!(m.contains("agents.chantier.submit"), "{m}");
}

// CTDD: RG-252-11
#[test]
fn a_system_note_is_announced_as_the_session_s_note() {
    // code in progress; the attempt was opened by a system `reopened` entry with a note
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton"],
    );
    push(&mut c, "reopened", "code", "system", "fix the edge");
    let m = owed_launch(&c, "st-252", Some("ST-252"))
        .expect("a launch is owed")
        .message;
    assert!(m.contains("fix the edge"), "{m}");
    assert!(!m.contains("Pilot's note"), "{m}");
}

// CTDD: RG-252-11
#[test]
fn the_hand_over_line_says_to_commit_first_for_sheet_skeleton_and_code_only() {
    const COMMIT_FIRST: &str = "commit, then hand over with agents.chantier.submit";
    let message = |roles: &[&str]| {
        let mut c = advance(Chantier::create(&builtin_full(), "system", 1), roles);
        push(&mut c, "delegated", "", "pilot", "");
        owed_launch(&c, "st-252", Some("ST-252"))
            .expect("a launch is owed")
            .message
    };
    for (phase, roles) in [
        ("sheet", &[][..]),
        ("skeleton", &["planner", "devil-advocate"][..]),
        ("code", &["planner", "devil-advocate", "skeleton"][..]),
    ] {
        assert!(
            message(roles).contains(COMMIT_FIRST),
            "{phase} says to commit first: {COMMIT_FIRST}"
        );
    }
    for (phase, roles) in [
        ("da", &["planner"][..]),
        (
            "review",
            &["planner", "devil-advocate", "skeleton", "codeur"][..],
        ),
    ] {
        assert!(
            !message(roles).contains(COMMIT_FIRST),
            "{phase} reads only and commits nothing"
        );
    }
}

// CTDD: RG-252-11
#[test]
fn a_system_note_reads_as_the_note_of_the_session_that_gave_it() {
    // review under a delegation: the reviewer sends code back with a note, the system reopens
    // code with it in the same write, and the next code launch announces whose note it is
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate", "skeleton", "codeur"],
    );
    push(&mut c, "delegated", "", "pilot", "");
    let said = Said {
        verdict: "back-code",
        note: "fix the edge",
    };
    let s = accepted_submit(c.submit_said(&who(&c, "reviewer"), &sub(&c, "h5"), &said, 5));
    let m = owed_launch(&s.next, "st-252", Some("ST-252"))
        .expect("a launch is owed")
        .message;
    assert!(m.contains("Note of session s-2: fix the edge"), "{m}");
    assert!(!m.contains("Pilot's note"), "{m}");
}

// CTDD: RG-252-11
#[test]
fn a_note_stays_in_the_launch_message_until_the_phase_is_handed_over() {
    let noted = |c: &mut Chantier, kind: &str, by: &str, note: &str| {
        push(c, kind, "code", by, "");
        c.history.last_mut().unwrap().note = note.into();
    };
    let message = |c: &Chantier| {
        owed_launch(c, "st-252", Some("ST-252"))
            .expect("a launch is owed")
            .message
    };
    let before = ["planner", "devil-advocate", "skeleton"];
    // sent back with a note; its session never worked; taken up again without a note, or amended
    for again in ["resumed", "amended"] {
        let mut c = advance(Chantier::create(&builtin_full(), "system", 1), &before);
        noted(&mut c, "resumed", "pilot", "fix the edge");
        noted(&mut c, again, "pilot", "");
        let m = message(&c);
        assert!(m.contains("Pilot's note: fix the edge"), "{again}: {m}");
    }
    // the latest note is the one that counts
    let mut c = advance(Chantier::create(&builtin_full(), "system", 1), &before);
    noted(&mut c, "resumed", "pilot", "fix the edge");
    noted(&mut c, "resumed", "pilot", "no, the corner");
    let m = message(&c);
    assert!(
        m.contains("no, the corner") && !m.contains("fix the edge"),
        "{m}"
    );
    // a hand-over answers the note: the next phase does not read it
    let mut c = advance(
        Chantier::create(&builtin_full(), "system", 1),
        &["planner", "devil-advocate"],
    );
    noted(&mut c, "resumed", "pilot", "fix the edge");
    let c = advance(c, &["skeleton"]);
    assert!(!message(&c).contains("fix the edge"));
}

/// Green against the skeleton: the record fields are implemented plumbing (RG-252-2, 10).
#[test]
fn an_item_with_verdict_intent_and_delegated_entries_roundtrips() {
    assert_eq!(Chantier::create(&builtin_full(), "system", 1).intent, "");
    let mut c = advance(Chantier::create(&builtin_full(), "system", 1), &["planner"]);
    c.intent = "Run the cycle alone".into();
    c.history[1].verdict = "validate".into();
    push(&mut c, "delegated", "", "pilot", "");
    let f = c.fields();
    assert!(f.iter().any(|(k, _)| *k == "intent"), "intent is encoded");
    let get = |k: &str| f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    let back = Chantier::decode(get).unwrap().unwrap();
    assert_eq!(back, c);
    assert_eq!(back.intent, "Run the cycle alone");
    assert_eq!(back.history[1].verdict, "validate");
}

/// Green against the skeleton: an old record decodes with no verdict and no intent.
#[test]
fn an_old_record_decodes_without_verdict_and_intent() {
    let c = advance(Chantier::create(&builtin_full(), "system", 1), &["planner"]);
    let mut f = c.fields();
    assert!(
        !f.iter().any(|(k, _)| *k == "intent"),
        "an empty intent is not encoded"
    );
    let old = r#"[{"at":1,"kind":"created","phase":"","by":"system"},
        {"at":2,"kind":"submitted","phase":"sheet","by":"s-1"},
        {"at":3,"kind":"validated","phase":"sheet","by":"pilot"}]"#;
    f.iter_mut().find(|(k, _)| *k == "history").unwrap().1 = old.into();
    let get = |k: &str| f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    let back = Chantier::decode(get).unwrap().unwrap();
    assert_eq!(back.intent, "");
    assert!(back.history.iter().all(|e| e.verdict.is_empty()));
    assert_eq!(back.rev(), 3);
}

// CTDD: RG-252-11
#[test]
fn every_mandate_says_to_decide_alone_and_what_a_missing_file_means() {
    for roles in [
        &[][..],
        &["planner"][..],
        &["planner", "devil-advocate"][..],
        &["planner", "devil-advocate", "skeleton"][..],
        &["planner", "devil-advocate", "skeleton", "codeur"][..],
    ] {
        let mut c = advance(Chantier::create(&builtin_full(), "system", 1), roles);
        c.intent = "Run the cycle alone".into();
        let m = owed_launch(&c, "st-252", Some("ST-252"))
            .expect("a launch is owed")
            .message;
        for line in [
            "A file or a section named here that the repository does not have is not needed.",
            "Decide yourself what can be undone and say it in the note.",
            "Ask the pilot only before an irreversible act, a spend or a contradiction of the intention.",
        ] {
            assert!(m.contains(line), "{line} missing after {roles:?}: {m}");
        }
    }
}

// CTDD: RG-252-11
#[test]
fn a_mandate_that_writes_says_where_scratch_files_go() {
    let scratch = "Put scratch files under target/, which git ignores";
    for (roles, writes) in [
        (&[][..], true),
        (&["planner"][..], false),
        (&["planner", "devil-advocate"][..], true),
        (&["planner", "devil-advocate", "skeleton"][..], true),
        (
            &["planner", "devil-advocate", "skeleton", "codeur"][..],
            false,
        ),
    ] {
        let mut c = advance(Chantier::create(&builtin_full(), "system", 1), roles);
        c.intent = "Run the cycle alone".into();
        let m = owed_launch(&c, "st-252", Some("ST-252"))
            .expect("a launch is owed")
            .message;
        assert_eq!(m.contains(scratch), writes, "after {roles:?}: {m}");
    }
}

// CTDD: RG-252-11
#[test]
fn the_sheet_mandate_gives_the_path_and_the_form_of_the_zones() {
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    c.intent = "Run the cycle alone".into();
    let m = owed_launch(&c, "st-252", Some("ST-252"))
        .expect("a launch is owed")
        .message;
    assert!(m.contains(".ctdd/stories/ST-252/zones.toml"), "{m}");
    for line in [
        "Full = [\"<file>\"]",
        "Std = [\"<file>\"]",
        "Gen = [\"<file>\"]",
    ] {
        assert!(m.contains(line), "{line} missing: {m}");
    }
}

// ---- RG-253-5: the budget row of after_run ----

// CTDD: RG-253-5
#[test]
fn row_7_a_spent_budget_holds_after_the_quota_row() {
    // red against the stub: the budget fact is ignored yet
    let spent = |end: RunEnd, stopped: bool, sent: u32| {
        after_run(
            end,
            Continued {
                sent,
                last_lost: false,
            },
            stopped,
            false,
            true,
            false,
            Class::Unknown,
            None,
        )
    };
    // working or waiting still changes nothing, whatever the budget
    assert_eq!(
        after_run(
            RunEnd::Working,
            Continued::default(),
            false,
            false,
            true,
            false,
            Class::Unknown,
            None,
        ),
        After::Nothing
    );
    assert_eq!(
        after_run(
            RunEnd::Finished,
            Continued::default(),
            false,
            true,
            true,
            false,
            Class::Unknown,
            None,
        ),
        After::Nothing
    );
    // the pilot's stop and the quota precede the budget
    assert_eq!(spent(RunEnd::Finished, true, 0), After::Hold("stopped"));
    assert_eq!(spent(RunEnd::Quota, false, 0), After::Hold("quota"));
    // the budget precedes the runs row
    assert_eq!(spent(RunEnd::Finished, false, 0), After::Hold("budget"));
    assert_eq!(spent(RunEnd::Finished, false, 2), After::Hold("budget"));
    // not spent: the old rows hold unchanged
    assert_eq!(
        after_run(
            RunEnd::Finished,
            Continued::default(),
            false,
            false,
            false,
            false,
            Class::Unknown,
            None,
        ),
        After::Continue
    );
    assert_eq!(
        after_run(
            RunEnd::Finished,
            Continued {
                sent: 2,
                last_lost: false
            },
            false,
            false,
            false,
            false,
            Class::Unknown,
            None,
        ),
        After::Hold("runs")
    );
}

// ---- RG-253-11: the class of an ended run ----

// CTDD: RG-253-11
#[test]
fn classify_reads_its_rows_in_order() {
    use Class::*;
    // the end words alone
    assert_eq!(classify(RunEnd::Failed, &[], None), Transport);
    assert_eq!(classify(RunEnd::Quota, &[], None), Quota);
    assert_eq!(classify(RunEnd::Budget, &[], None), Budget);
    assert_eq!(classify(RunEnd::Finished, &[], None), Reasoning);
    // what the report cannot tell never escalates
    for end in [RunEnd::Interrupted, RunEnd::Undetermined, RunEnd::Working] {
        assert_eq!(classify(end, &[], None), Unknown, "{end:?}");
    }
    // a needed denial outranks every end word (da A5: an end Failed with a denial)
    let denial =
        vec!["Tool call denied: mcp__anvil__agents_chantier_submit (needs approval)".to_string()];
    assert_eq!(classify(RunEnd::Failed, &denial, None), Permission);
    assert_eq!(classify(RunEnd::Quota, &denial, None), Permission);
    assert_eq!(classify(RunEnd::Finished, &denial, None), Permission);
    // cut by its own limit, it was working past the denial: it continues, bounded
    assert_eq!(classify(RunEnd::Budget, &denial, None), Budget);
    // a denied shell call changes nothing
    let shell = vec![
        "Tool call denied: file_system.bash (needs approval, which a headless run cannot give)"
            .to_string(),
    ];
    assert_eq!(classify(RunEnd::Failed, &shell, None), Transport);
    assert_eq!(classify(RunEnd::Finished, &shell, None), Reasoning);
    // a hand-over refused for a sealed test reads Red before the end words
    // (da A5: an end Quota with a refused hand-over)
    for id in ["not_compiling", "not_run", "test_not_green"] {
        assert_eq!(classify(RunEnd::Finished, &[], Some(id)), Red, "{id}");
        assert_eq!(classify(RunEnd::Quota, &[], Some(id)), Red, "{id}");
        assert_eq!(classify(RunEnd::Failed, &[], Some(id)), Red, "{id}");
    }
    // another refusal id is not a sealed-test refusal
    assert_eq!(
        classify(RunEnd::Finished, &[], Some("copy_not_clean")),
        Reasoning
    );
    // the pinned order: a needed denial outranks the refused hand-over
    assert_eq!(
        classify(RunEnd::Finished, &denial, Some("not_compiling")),
        Permission
    );
}

// CTDD: RG-253-11
#[test]
fn needed_denial_reads_only_an_anvil_action_or_a_file_write() {
    for (text, want) in [
        (
            "Tool call denied: mcp__anvil__agents_chantier_submit (needs approval)",
            true,
        ),
        (
            "Tool call denied: mcp_anvil.agents_gesture_decide (needs approval)",
            true,
        ),
        ("Tool call denied: write_file (needs approval)", true),
        ("Tool call denied: edit (needs approval)", true),
        (
            "Tool call denied: file_system.write_file (needs approval)",
            true,
        ),
        (
            "Tool call denied: file_system.bash (needs approval, which a headless run cannot give)",
            false,
        ),
        ("Tool call denied: bash (grep)", false),
        ("Tool call denied: grep (needs approval)", false),
        ("Tool call denied: credited (needs approval)", false),
        ("Tool call denied: four", false),
    ] {
        assert_eq!(needed_denial(text), want, "{text}");
    }
}

/// Green against the stub: the class words are plumbing (RG-253-11, RG-253-12).
#[test]
fn the_class_words_roundtrip_and_an_absent_word_reads_unknown() {
    for c in [
        Class::Transport,
        Class::Quota,
        Class::Permission,
        Class::Budget,
        Class::Red,
        Class::Reasoning,
        Class::Unknown,
    ] {
        assert_eq!(Class::parse(c.as_str()), c);
    }
    assert_eq!(Class::parse(""), Class::Unknown);
    assert_eq!(Class::parse("mystery"), Class::Unknown);
}

// ---- RG-253-12: what follows each class ----

// CTDD: RG-253-12
#[test]
fn the_class_rows_of_after_run() {
    let run = |end: RunEnd, spent: bool, sent: u32, class: Class| {
        after_run(
            end,
            Continued {
                sent,
                last_lost: false,
            },
            false,
            false,
            spent,
            false,
            class,
            None,
        )
    };
    // a needed denial holds permission, whatever the end word
    assert_eq!(
        run(RunEnd::Finished, false, 0, Class::Permission),
        After::Hold("permission")
    );
    assert_eq!(
        run(RunEnd::Failed, false, 0, Class::Permission),
        After::Hold("permission")
    );
    // permission outranks the quota end and the spent budget
    assert_eq!(
        run(RunEnd::Quota, false, 0, Class::Permission),
        After::Hold("permission")
    );
    assert_eq!(
        run(RunEnd::Finished, true, 0, Class::Permission),
        After::Hold("permission")
    );
    // the pilot's stop still precedes everything
    assert_eq!(
        after_run(
            RunEnd::Finished,
            Continued::default(),
            true,
            false,
            false,
            false,
            Class::Permission,
            None,
        ),
        After::Hold("stopped")
    );
    // class Budget continues bounded: no row of its own; only a spent item budget holds budget
    assert_eq!(
        run(RunEnd::Budget, false, 0, Class::Budget),
        After::Continue
    );
    assert_eq!(
        run(RunEnd::Budget, false, 2, Class::Budget),
        After::Hold("runs")
    );
    assert_eq!(
        run(RunEnd::Budget, true, 0, Class::Budget),
        After::Hold("budget")
    );
    // transport and reasoning continue here; they count towards the next tier elsewhere
    assert_eq!(
        run(RunEnd::Failed, false, 0, Class::Transport),
        After::Continue
    );
    assert_eq!(
        run(RunEnd::Finished, false, 0, Class::Reasoning),
        After::Continue
    );
    // unknown never holds by itself
    assert_eq!(
        run(RunEnd::Interrupted, false, 0, Class::Unknown),
        After::Continue
    );
}

// ---- RG-253-13: the ended session waiting for an answer ----

// CTDD: RG-253-13
#[test]
fn the_question_row_of_after_run() {
    let wait = |spent: bool, sent: u32, pending: bool, class: Class| {
        after_run(
            RunEnd::Finished,
            Continued {
                sent,
                last_lost: false,
            },
            false,
            pending,
            spent,
            true,
            class,
            None,
        )
    };
    // a decision request waiting for the pilot's answer holds question
    assert_eq!(
        wait(false, 0, false, Class::Reasoning),
        After::Hold("question")
    );
    // the question precedes the runs row
    assert_eq!(
        wait(false, 2, false, Class::Reasoning),
        After::Hold("question")
    );
    // the spent budget precedes the question
    assert_eq!(
        wait(true, 0, false, Class::Reasoning),
        After::Hold("budget")
    );
    // a push already pending still changes nothing, whatever the question
    assert_eq!(wait(false, 0, true, Class::Reasoning), After::Nothing);
    // the stop and the class rows precede the question
    assert_eq!(
        after_run(
            RunEnd::Finished,
            Continued::default(),
            true,
            false,
            false,
            true,
            Class::Reasoning,
            None,
        ),
        After::Hold("stopped")
    );
    assert_eq!(
        wait(false, 0, false, Class::Permission),
        After::Hold("permission")
    );
}
