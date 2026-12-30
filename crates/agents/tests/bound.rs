//! ST-208 T-2, T-3, T-4: history, `rev`, attempt, `apply`, `submit_as`, the fence and the launch
//! attempt (RG-208-1..26, 45, 48). Pure: no store, no clock. Red until phase 7.

use anvil_agents::change::{Change, PrChange};
use anvil_agents::chantier::{
    Actor, Applied, Call, Chantier, Cite, CiteTarget, End, PilotEvent, Side, Spec, State,
    Submission, Submitter, builtin_light, fenced,
};
use anvil_agents::machine::next_launch;
use anvil_agents::reconcile::Held;
use anvil_agents::refusal::*;
use proptest::prelude::*;

const P1: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const P2: &str = "2222222222222222222222222222222222222222222222222222222222222222";

/// `sheet` in progress, rev 1 (attempt 1).
fn in_progress() -> Chantier {
    Chantier::create(&builtin_light(), "system", 1)
}

/// `sheet` handed over (rev 2) with the digest `d1` stored on its `submitted` entry.
fn handed() -> Chantier {
    let mut c = in_progress().submit("planner", "s-1", 2).unwrap().next;
    c.history.last_mut().unwrap().digest = "d1".into();
    c
}

/// `sheet` validated, `code` handed over (rev 4).
fn code_handed() -> Chantier {
    let c = handed().decide("validate", 3).unwrap().next;
    let mut c = c.submit("codeur", "s-2", 4).unwrap().next;
    c.history.last_mut().unwrap().digest = "d1".into();
    c
}

fn all_validated() -> Chantier {
    let mut c = in_progress();
    for role in ["planner", "codeur", "reviewer"] {
        c = c.submit(role, "s-1", 2).unwrap().next;
        c = c.decide("validate", 3).unwrap().next;
    }
    c
}

fn call(rev: u64, payload: &str) -> Call<'_> {
    Call {
        actor: Actor::Pilot,
        rev,
        payload,
        lazy_digest: "",
        now: 10,
    }
}

fn by(actor: Actor, rev: u64, payload: &str) -> Call<'_> {
    Call {
        actor,
        ..call(rev, payload)
    }
}

fn validate(d: &str) -> PilotEvent<'_> {
    PilotEvent::Validate {
        digest: d,
        confirm: None,
    }
}

fn resume(idle: bool) -> PilotEvent<'static> {
    PilotEvent::Resume {
        note: "",
        cites: &[],
        held: if idle { Held::Free } else { Held::Live },
    }
}

fn reopen(phase: &str, back: bool) -> PilotEvent<'_> {
    PilotEvent::Reopen {
        phase,
        note: "",
        cites: &[],
        back,
    }
}

fn step(r: Result<Applied, anvil_agents::refusal::Refusal>) -> anvil_agents::chantier::Step {
    match r.expect("accepted") {
        Applied::Step(s) => s,
        Applied::Replay { at } => panic!("replay at {at}"),
    }
}

fn refused(r: Result<Applied, anvil_agents::refusal::Refusal>) -> anvil_agents::refusal::Refusal {
    r.expect_err("a refusal")
}

fn ids(c: &Chantier) -> Vec<&str> {
    c.history.iter().map(|e| e.kind.as_str()).collect()
}

// ---- T-2: history, rev, attempt, entry fields ----

#[test]
fn attempt_after_resume_is_entry_position() {
    let c = in_progress();
    assert_eq!(c.attempt(), 1);
    let c = c.submit("planner", "s-1", 2).unwrap().next;
    assert_eq!(c.attempt(), 1, "a submit starts no attempt");
    let c = c.decide("resume", 3).unwrap().next;
    assert_eq!(ids(&c), ["created", "submitted", "resumed"]);
    assert_eq!(c.attempt(), 3);
    let c = c.submit("planner", "s-1", 4).unwrap().next;
    let c = c.decide("resume", 5).unwrap().next;
    assert_eq!((c.rev(), c.attempt()), (5, 5));
    // `[created, submitted, validated]`: the next phase has attempt 3
    let v = handed().decide("validate", 3).unwrap().next;
    assert_eq!(v.attempt(), 3);
    // `[created, submitted, validated, reopened(sheet)]`: sheet has attempt 4, 1 is not reused
    let r = v.reopen("sheet", 4).unwrap().next;
    assert_eq!((r.rev(), r.attempt()), (4, 4));
}

#[test]
fn amend_readding_a_run_phase_gets_a_new_attempt() {
    let c = handed().decide("validate", 3).unwrap().next;
    assert_eq!(c.attempt(), 3, "code in progress after the validated entry");
    let list = [
        Spec::new("code", &["codeur"], true),
        Spec::new("review", &["reviewer"], true),
    ];
    let n = c.amend(&list, 4).unwrap().next;
    assert_eq!(ids(&n), ["created", "submitted", "validated", "amended"]);
    assert_eq!(n.attempt(), 4, "code is re-added: attempt 4, never 3 again");
    // an empty list with every phase validated: no phase is current
    let done = all_validated().amend(&[], 9).unwrap().next;
    assert_eq!((done.rev(), done.attempt()), (8, 0));
}

#[test]
fn empty_history_attempt_is_zero() {
    let mut c = in_progress();
    c.history.clear();
    assert_eq!((c.rev(), c.attempt()), (0, 0));
    assert_eq!(all_validated().attempt(), 0);
}

fn encoded(c: &Chantier) -> Vec<(&'static str, String)> {
    c.fields()
}

fn decoded(f: &[(&'static str, String)]) -> Chantier {
    let get = |k: &str| f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    Chantier::decode(get).unwrap().unwrap()
}

#[test]
fn old_entry_gets_actor_from_by() {
    let mut f = encoded(&handed());
    let old = r#"[{"at":1,"kind":"created","phase":"","by":"system"},
        {"at":2,"kind":"submitted","phase":"sheet","by":"s-3"},
        {"at":3,"kind":"validated","phase":"sheet","by":"pilot"}]"#;
    f.iter_mut().find(|(k, _)| *k == "history").unwrap().1 = old.into();
    let c = decoded(&f);
    let actors: Vec<Actor> = c.history.iter().map(|e| e.actor).collect();
    assert_eq!(actors, [Actor::System, Actor::Session, Actor::Pilot]);
    let e = &c.history[1];
    assert_eq!(
        (
            e.event.as_str(),
            e.digest.as_str(),
            e.head.as_str(),
            e.attempt
        ),
        ("", "", "", 0)
    );
    assert!(e.cites.is_empty());
    assert_eq!(c.rev(), 3, "an old history reads as it is");
}

fn lines(pr: &str, start: u32, end: u32) -> Cite {
    Cite {
        pr: pr.into(),
        target: CiteTarget::Lines {
            head: "h1".into(),
            path: "src/x.rs".into(),
            side: Side::Head,
            start,
            end,
        },
    }
}

fn decision(pr: &str) -> Cite {
    Cite {
        pr: pr.into(),
        target: CiteTarget::Decision {
            decision: "d-1".into(),
            review_revision: "r3".into(),
        },
    }
}

#[test]
fn decode_roundtrip_of_new_fields() {
    let mut c = handed();
    let e = c.history.last_mut().unwrap();
    e.actor = Actor::Session;
    e.event = format!("2:resume:{P1}");
    e.attempt = 1;
    e.head = "h1".into();
    e.cites = vec![lines("acme/app#33", 40, 44), decision("acme/app#33")];
    let back = decoded(&encoded(&c));
    assert_eq!(back.history, c.history);
    assert_eq!(back, c);
}

#[derive(Debug, Clone)]
enum Op {
    Submit,
    Validate { stale: bool },
    Resume { idle: bool },
    Back(usize),
    Reopen(usize),
    Amend,
    Abandon,
    End,
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        Just(Op::Submit),
        any::<bool>().prop_map(|stale| Op::Validate { stale }),
        any::<bool>().prop_map(|idle| Op::Resume { idle }),
        (0usize..3).prop_map(Op::Back),
        (0usize..3).prop_map(Op::Reopen),
        Just(Op::Amend),
        Just(Op::Abandon),
        Just(Op::End),
    ]
}

const NAMES: [&str; 3] = ["sheet", "code", "review"];

/// One generated event against `c`; `None` when the op is a session submit refused or replayed.
fn run(c: &Chantier, o: &Op) -> Result<Option<Chantier>, anvil_agents::refusal::Refusal> {
    let list = [Spec::new("review", &["reviewer"], true)];
    let rev = c.rev();
    let ev = |e: PilotEvent| c.apply(&e, &call(rev, P1));
    let r = match o {
        Op::Submit => {
            let role = c
                .current()
                .map_or("codeur", |i| c.phases[i].roles[0].as_str());
            let who = Submitter {
                role,
                id: "s-1",
                attempt: Some(c.attempt()),
                released: false,
            };
            let sub = Submission {
                expected_rev: rev,
                head: "h",
                digest: "d1",
                warnings: &[],
                change: None,
            };
            return c.submit_as(&who, &sub, 5).map(|s| Some(s.next));
        }
        Op::Validate { stale } => {
            let r = if *stale { rev + 1 } else { rev };
            c.apply(&validate("d1"), &call(r, P1))
        }
        Op::Resume { idle } => ev(resume(*idle)),
        Op::Back(i) => ev(reopen(NAMES[*i], true)),
        Op::Reopen(i) => ev(reopen(NAMES[*i], false)),
        Op::Amend => ev(PilotEvent::Amend { list: &list }),
        Op::Abandon => ev(PilotEvent::Abandon),
        Op::End => ev(PilotEvent::End { end: End::Ended }),
    }?;
    Ok(match r {
        Applied::Step(s) => Some(s.next),
        Applied::Replay { .. } => None,
    })
}

proptest! {
    #[test]
    fn rev_only_grows_and_no_entry_is_rewritten(ops in proptest::collection::vec(op(), 0..14)) {
        let mut c = in_progress();
        for o in &ops {
            if let Ok(Some(n)) = run(&c, o) {
                prop_assert!(n.history.len() >= c.history.len());
                prop_assert!(n.rev() >= c.rev());
                prop_assert_eq!(&n.history[..c.history.len()], &c.history[..]);
                c = n;
            }
        }
        prop_assert_eq!(c.rev(), c.history.len() as u64);
    }
}

// ---- T-3: apply ----

// CTDD: RG-208-6
#[test]
fn stale_rev_is_refused_with_state() {
    let c = handed();
    for stale in [0, 1, 3] {
        let e = refused(c.apply(&validate("d1"), &call(stale, P1)));
        assert_eq!((e.id, e.field.as_str()), (REV_STALE, "rev"), "rev {stale}");
        assert!(e.reason.contains('2'), "{}", e.reason);
    }
    let s = step(c.apply(&validate("d1"), &call(2, P1)));
    let last = s.next.history.last().unwrap();
    assert_eq!(s.next.rev(), 3);
    assert_eq!(last.kind, "validated");
    assert_eq!(last.event, format!("2:validate:{P1}"));
    assert_eq!(
        (last.actor, last.by.as_str(), last.attempt),
        (Actor::Pilot, "pilot", 3)
    );
}

#[test]
fn validate_after_second_submit_at_rev_6_refused() {
    let mut c = in_progress().submit("planner", "s-1", 2).unwrap().next;
    c = c.decide("resume", 3).unwrap().next;
    c = c.submit("planner", "s-1", 4).unwrap().next;
    c = c.decide("resume", 5).unwrap().next;
    c = c.submit("planner", "s-2", 6).unwrap().next;
    c.history.last_mut().unwrap().digest = "d2".into();
    assert_eq!(c.rev(), 6);
    let e = refused(c.apply(&validate("d2"), &call(4, P1)));
    assert_eq!(e.id, REV_STALE);
    assert!(e.reason.contains('6'), "{}", e.reason);
    assert_eq!(step(c.apply(&validate("d2"), &call(6, P1))).next.rev(), 7);
}

#[test]
fn replay_returns_already_and_writes_nothing() {
    let next = step(handed().apply(&validate("d1"), &call(2, P1))).next;
    assert_eq!(
        next.apply(&validate("d1"), &call(2, P1)),
        Ok(Applied::Replay { at: 3 })
    );
    assert_eq!(next.event_at(&format!("2:validate:{P1}")), Some(3));
    // a replay is answered before the final check
    let fin = next.finish(End::Abandoned, "pilot", 11);
    assert_eq!(
        fin.apply(&validate("d1"), &call(2, P1)),
        Ok(Applied::Replay { at: 3 })
    );
}

#[test]
fn same_rev_other_payload_is_rev_stale_not_already() {
    let one = [Spec::new("sheet", &["planner"], true)];
    let amend = |l| PilotEvent::Amend { list: l };
    let next = step(handed().apply(&amend(&one), &call(2, P1))).next;
    assert_eq!(next.rev(), 3);
    let e = refused(next.apply(&amend(&one), &call(2, P2)));
    assert_eq!(e.id, REV_STALE);
    assert!(e.reason.contains('3'), "{}", e.reason);
    assert_eq!(
        next.apply(&amend(&one), &call(2, P1)),
        Ok(Applied::Replay { at: 3 })
    );
    // back-sheet with another note
    let back = |note| PilotEvent::Reopen {
        phase: "sheet",
        note,
        cites: &[],
        back: true,
    };
    let c = code_handed();
    let next = step(c.apply(&back("n1"), &call(4, P1))).next;
    let e = refused(next.apply(&back("n2"), &call(4, P2)));
    assert_eq!(e.id, REV_STALE);
}

#[test]
fn old_entry_with_empty_digest_gets_lazy_expected_digest() {
    let mut c = handed();
    c.history.last_mut().unwrap().digest.clear();
    let lazy = Call {
        lazy_digest: "LZ",
        ..call(2, P1)
    };
    assert!(c.apply(&validate("LZ"), &lazy).is_ok());
    let e = refused(c.apply(&validate("zz"), &lazy));
    assert_eq!((e.id, e.field.as_str()), (CHANGED, "digest"));
    // a stored digest wins over the lazy one
    let stored = handed();
    assert_eq!(refused(stored.apply(&validate("LZ"), &lazy)).id, CHANGED);
    assert!(stored.apply(&validate("d1"), &lazy).is_ok());
}

#[test]
fn refused_key_is_not_a_replay() {
    let c = handed();
    for _ in 0..2 {
        let e = refused(c.apply(&validate("wrong"), &call(2, P1)));
        assert_eq!((e.id, e.field.as_str()), (CHANGED, "digest"));
    }
    assert!(c.apply(&validate("d1"), &call(2, P1)).is_ok());
}

#[test]
fn digest_mismatch_is_gesture_changed_before_table_message() {
    // admitted pair: the digest is checked, whatever the specifics
    let e = refused(handed().apply(&validate("wrong"), &call(2, P1)));
    assert_eq!(e.id, CHANGED);
    // no submission to compare: the table speaks first
    let e = refused(in_progress().apply(&validate("wrong"), &call(1, P1)));
    assert_eq!(e.id, PHASE_TRANSITION_REFUSED);
}

fn non_pilot_events() -> Vec<PilotEvent<'static>> {
    vec![
        validate("d1"),
        resume(true),
        reopen("sheet", true),
        reopen("sheet", false),
        PilotEvent::Amend { list: &[] },
        PilotEvent::Abandon,
        PilotEvent::End { end: End::Ended },
    ]
}

#[test]
fn no_non_pilot_event_validates_a_pilot_phase() {
    for actor in [Actor::Session, Actor::System] {
        for ev in non_pilot_events() {
            if actor == Actor::System && matches!(ev, PilotEvent::End { .. }) {
                continue;
            }
            let e = refused(handed().apply(&ev, &by(actor, 2, P1)));
            assert_eq!(
                (e.id, e.field.as_str()),
                (NOT_PILOT_ACTION, "caller"),
                "{actor:?} {ev:?}"
            );
        }
    }
}

proptest! {
    #[test]
    fn every_validated_entry_of_a_pilot_phase_is_a_pilot_event(
        ops in proptest::collection::vec(op(), 0..16),
        who in proptest::collection::vec(0u8..3, 0..16),
    ) {
        let mut c = in_progress();
        for (o, w) in ops.iter().zip(who.iter().cycle()) {
            let actor = [Actor::Pilot, Actor::Session, Actor::System][*w as usize];
            let rev = c.rev();
            let r = match o {
                Op::Validate { .. } => c.apply(&validate("d1"), &by(actor, rev, P1)),
                Op::Resume { idle } => c.apply(&resume(*idle), &by(actor, rev, P1)),
                other => match run(&c, other) {
                    Ok(Some(n)) => { c = n; continue; }
                    _ => continue,
                },
            };
            if let Ok(Applied::Step(s)) = r { c = s.next; }
        }
        for e in c.history.iter().filter(|e| e.kind == "validated") {
            let pilot_phase = c.phases.iter().any(|p| p.name == e.phase && p.pilot);
            prop_assert!(!pilot_phase || e.actor == Actor::Pilot, "{e:?}");
        }
    }
}

#[test]
fn resume_in_progress_needs_idle() {
    let c = in_progress();
    let e = refused(c.apply(&resume(false), &call(1, P1)));
    assert_eq!(e.id, PHASE_TRANSITION_REFUSED);
    assert_eq!(
        e.reason,
        "the phase is in progress: resume needs every session ended"
    );
    let n = step(c.apply(&resume(true), &call(1, P1))).next;
    assert_eq!((n.rev(), n.attempt()), (2, 2));
    assert_eq!(n.history.last().unwrap().kind, "resumed");
    assert!(
        fenced(&n, Some(1), false).is_err(),
        "the old attempt is fenced"
    );
    // on to_validate resume needs no idle
    let n = step(handed().apply(&resume(false), &call(2, P1))).next;
    assert_eq!((n.phases[0].state, n.attempt()), (State::InProgress, 3));
}

#[test]
fn back_q_on_to_validate_and_reopen_q_on_any_live() {
    let n = step(code_handed().apply(&reopen("sheet", true), &call(4, P1))).next;
    let states: Vec<State> = n.phases.iter().map(|p| p.state).collect();
    assert_eq!(states, [State::InProgress, State::Closed, State::Closed]);
    let last = n.history.last().unwrap();
    assert_eq!(
        (last.kind.as_str(), last.phase.as_str()),
        ("reopened", "sheet")
    );
    assert_eq!(last.event, format!("4:back-sheet:{P1}"));
    assert_eq!((n.rev(), n.attempt()), (5, 5));
    // reopen-q on an in-progress current phase is accepted and starts a new attempt
    let n = step(in_progress().apply(&reopen("sheet", false), &call(1, P1))).next;
    assert_eq!((n.rev(), n.attempt()), (2, 2));
    assert_eq!(
        n.history.last().unwrap().event,
        format!("1:reopen-sheet:{P1}")
    );
    // back-q on an in-progress phase is not a decision
    let e = refused(in_progress().apply(&reopen("sheet", true), &call(1, P1)));
    assert_eq!(e.id, PHASE_TRANSITION_REFUSED);
    // every phase validated: reopen-code reopens code, closes review
    let done = all_validated();
    let n = step(done.apply(&reopen("code", false), &call(done.rev(), P1))).next;
    assert_eq!(n.phases[1].state, State::InProgress);
    assert_eq!(n.phases[2].state, State::Closed);
    assert_eq!((n.rev(), n.attempt()), (8, 8));
}

#[test]
fn back_q_unknown_is_phase_invalid() {
    let e = refused(handed().apply(&reopen("nope", true), &call(2, P1)));
    assert_eq!((e.id, e.field.as_str()), (PHASE_INVALID, "phase"));
    let e = refused(handed().apply(&reopen("review", false), &call(2, P1)));
    assert_eq!(
        (e.id, e.field.as_str(), e.reason.as_str()),
        (PHASE_INVALID, "phase", "not reached yet")
    );
}

#[test]
fn end_by_session_is_not_pilot_action() {
    let done = all_validated();
    let end = PilotEvent::End { end: End::Ended };
    // checked before `rev`: a wrong rev does not change the answer
    for rev in [0, done.rev(), 99] {
        let e = refused(done.apply(&end, &by(Actor::Session, rev, P1)));
        assert_eq!((e.id, e.field.as_str()), (NOT_PILOT_ACTION, "caller"));
    }
    for actor in [Actor::Session, Actor::System] {
        let e = refused(done.apply(&PilotEvent::Abandon, &by(actor, done.rev(), P1)));
        assert_eq!(e.id, NOT_PILOT_ACTION);
    }
    // the system ends without `rev` and without a key
    let n = step(done.apply(&end, &by(Actor::System, 0, P1))).next;
    let last = n.history.last().unwrap();
    assert_eq!((n.end, last.kind.as_str()), (End::Ended, "ended"));
    assert_eq!(
        (last.actor, last.by.as_str(), last.event.as_str()),
        (Actor::System, "system", "")
    );
    // the pilot ends with `rev` and the key
    let n = step(done.apply(&end, &call(7, P1))).next;
    let last = n.history.last().unwrap();
    assert_eq!(
        (last.actor, last.event.as_str()),
        (Actor::Pilot, format!("7:end:{P1}").as_str())
    );
    // outside the cycle: two entries, the key on the last one
    let n = step(handed().apply(
        &PilotEvent::End {
            end: End::OutsideCycle,
        },
        &call(2, P1),
    ))
    .next;
    let tail: Vec<(&str, &str)> = n.history[2..]
        .iter()
        .map(|e| (e.kind.as_str(), e.event.as_str()))
        .collect();
    assert_eq!(
        tail,
        [
            ("cycle_bypassed", ""),
            ("ended", format!("2:end:{P1}").as_str())
        ]
    );
    let n = step(handed().apply(&PilotEvent::Abandon, &call(2, P1))).next;
    assert_eq!(n.history.last().unwrap().event, format!("2:abandon:{P1}"));
}

#[test]
fn cites_over_twenty_or_wrong_pr_are_cite_invalid() {
    let mut c = handed();
    c.review = "acme/app#33".into();
    let with = |cites: &[Cite]| {
        let ev = PilotEvent::Resume {
            note: "",
            cites,
            held: Held::Live,
        };
        c.apply(&ev, &call(2, P1))
    };
    let field = |cites: &[Cite]| {
        let e = refused(with(cites));
        (e.id, e.field)
    };
    let ok = lines("acme/app#33", 40, 40);
    let n = step(with(std::slice::from_ref(&ok))).next;
    assert_eq!(n.history.last().unwrap().cites, vec![ok.clone()]);
    assert!(with(&[decision("acme/app#33")]).is_ok());
    assert_eq!(
        field(&[lines("acme/app#34", 40, 40)]),
        (CITE_INVALID, "cites[0].pr".into())
    );
    assert_eq!(
        field(&[ok.clone(), lines("acme/app#34", 1, 1)]),
        (CITE_INVALID, "cites[1].pr".into())
    );
    assert_eq!(
        field(&[lines("acme/app#33", 40, 39)]),
        (CITE_INVALID, "cites[0].lines".into())
    );
    assert_eq!(
        field(&[lines("acme/app#33", 0, 3)]),
        (CITE_INVALID, "cites[0].lines".into())
    );
    for path in ["", "/etc/passwd", "a/../b"] {
        let mut bad = ok.clone();
        if let CiteTarget::Lines { path: p, .. } = &mut bad.target {
            *p = path.into();
        }
        assert_eq!(
            field(&[bad]),
            (CITE_INVALID, "cites[0].path".into()),
            "{path:?}"
        );
    }
    let many = vec![ok; 21];
    assert_eq!(refused(with(&many)).id, INPUT_INVALID);
    // a work item with no PR rejects any cite
    let e = refused(handed().apply(
        &PilotEvent::Resume {
            note: "",
            cites: &[lines("acme/app#33", 1, 1)],
            held: Held::Live,
        },
        &call(2, P1),
    ));
    assert_eq!((e.id, e.field.as_str()), (CITE_INVALID, "cites[0].pr"));
}

/// RG-208-11, both directions, read from `transition::all()`.
// CTDD: RG-252-1
#[test]
fn generated_state_by_event_matrix_matches_table() {
    use anvil_agents::transition::{Cell, Kind, RecordRow, all};
    let mut seen = 0;
    for (at, kind, cell) in all() {
        let mut c = match at {
            RecordRow::InProgress => handed().decide("validate", 3).unwrap().next,
            RecordRow::ToValidate => code_handed(),
            RecordRow::AllValidated => all_validated(),
            RecordRow::Final => all_validated().finish(End::Ended, "system", 9),
        };
        c.review = "acme/app#33".into();
        let rev = c.rev();
        let got: Result<(), &'static str> = match kind {
            Kind::Submit => {
                let role = c
                    .current()
                    .map_or("codeur", |i| c.phases[i].roles[0].as_str());
                let who = Submitter {
                    role,
                    id: "s-1",
                    attempt: Some(c.attempt()),
                    released: false,
                };
                let sub = Submission {
                    expected_rev: rev,
                    head: "h",
                    digest: "d1",
                    warnings: &[],
                    change: None,
                };
                c.submit_as(&who, &sub, 5).map(|_| ()).map_err(|e| e.id)
            }
            Kind::Launch => c.launch_allowed("codeur").map_err(|e| e.id),
            _ => {
                let extra = [Spec::new("extra", &["codeur"], true)];
                let pr = PrChange {
                    head: "h".into(),
                    change: Change {
                        merge_base: "m".into(),
                        patch: "p".into(),
                        anchors: vec![],
                        target: "main".into(),
                    },
                    carried: vec![],
                };
                let ev = match kind {
                    Kind::Rebind => PilotEvent::Rebind {
                        head: "h",
                        base: "m",
                        target: "main",
                        pr: Some(&pr),
                    },
                    Kind::Validate => validate("d1"),
                    Kind::Resume => resume(true),
                    Kind::Back => reopen("sheet", true),
                    Kind::Reopen => reopen("sheet", false),
                    Kind::Amend => PilotEvent::Amend { list: &extra },
                    Kind::End => PilotEvent::End { end: End::Ended },
                    Kind::Abandon => PilotEvent::Abandon,
                    Kind::Delegate => PilotEvent::Delegate { on: true },
                    _ => unreachable!(),
                };
                c.apply(&ev, &call(rev, P1)).map(|_| ()).map_err(|e| e.id)
            }
        };
        // RG-208-16 comes first: attempt 0 (every phase validated) is never current, so a
        // session submit there is fenced before the table speaks.
        let want = match (at, kind, cell) {
            (RecordRow::AllValidated, Kind::Submit, _) => Err(SESSION_FENCED),
            // RG-252-1 final cells for `Delegate`, stated here so the coder need not touch
            // this test: admitted in progress and to validate, refused on all validated,
            // `chantier_ended` on final.
            (_, Kind::Delegate, _) => match at {
                RecordRow::InProgress | RecordRow::ToValidate => Ok(()),
                RecordRow::AllValidated => Err(PHASE_TRANSITION_REFUSED),
                RecordRow::Final => Err(CHANTIER_ENDED),
            },
            (_, _, Cell::Ok) => Ok(()),
            (_, _, Cell::Refuse(id)) => Err(id),
        };
        assert_eq!(got, want, "{at:?} x {kind:?}");
        seen += 1;
    }
    assert_eq!(seen, 44);
}

// ---- T-4: submit, fence, launch attempt ----

/// Attempt 5, `sheet` in progress: created, submitted, resumed, submitted, resumed.
fn attempt_5() -> Chantier {
    let mut c = in_progress();
    for (i, role) in ["planner", "planner"].into_iter().enumerate() {
        c = c.submit(role, "s-1", 2 + i as u64).unwrap().next;
        c = c.decide("resume", 3 + i as u64).unwrap().next;
    }
    assert_eq!((c.rev(), c.attempt()), (5, 5));
    c
}

fn who(attempt: Option<u32>, released: bool) -> Submitter<'static> {
    Submitter {
        role: "planner",
        id: "s-1",
        attempt,
        released,
    }
}

fn sub(rev: u64) -> Submission<'static> {
    Submission {
        expected_rev: rev,
        head: "h",
        digest: "d1",
        warnings: &[],
        change: None,
    }
}

// CTDD: RG-208-21
#[test]
fn fenced_table() {
    let c = attempt_5();
    assert_eq!(fenced(&c, Some(5), false), Ok(()));
    for (a, why) in [
        (Some(3), "attempt 3 is not current (5)"),
        (Some(6), "attempt 6 is not current (5)"),
    ] {
        let e = fenced(&c, a, false).unwrap_err();
        assert_eq!((e.id, e.field.as_str()), (SESSION_FENCED, "session"));
        assert!(e.reason.contains(why), "{}", e.reason);
    }
    let none = fenced(&c, None, false).unwrap_err();
    assert_eq!(none.id, SESSION_FENCED);
    let rel = fenced(&c, Some(5), true).unwrap_err();
    assert_eq!(rel.id, SESSION_FENCED);
    assert!(rel.reason.contains("released"), "{}", rel.reason);
    for end in [End::Ended, End::Abandoned, End::OutsideCycle] {
        let e = fenced(&c.finish(end, "pilot", 9), Some(5), false).unwrap_err();
        assert_eq!(e.id, SESSION_FENCED);
        assert!(e.reason.contains("work item ended"), "{}", e.reason);
    }
    // a session of the current attempt whose phase is already to_validate is not fenced
    assert_eq!(fenced(&handed(), Some(1), false), Ok(()));
    // attempt 0 (every phase validated) is never current
    assert_eq!(
        fenced(&all_validated(), Some(0), false).unwrap_err().id,
        SESSION_FENCED
    );
}

#[test]
fn submit_after_resume_by_old_attempt_is_session_fenced() {
    let c = in_progress().submit("planner", "s-1", 2).unwrap().next;
    let c = c.decide("resume", 3).unwrap().next;
    assert_eq!(c.attempt(), 3);
    let e = c.submit_as(&who(Some(1), false), &sub(3), 4).unwrap_err();
    assert_eq!(e.id, SESSION_FENCED);
    let n = c.submit_as(&who(Some(3), false), &sub(3), 4).unwrap().next;
    let last = n.history.last().unwrap();
    assert_eq!(
        (last.kind.as_str(), last.head.as_str(), last.digest.as_str()),
        ("submitted", "h", "d1")
    );
    assert_eq!((last.actor, last.by.as_str()), (Actor::Session, "s-1"));
}

#[test]
fn submit_after_reopen_between_precheck_and_transition_is_phase_changed() {
    // step 1 read rev 1; an entry that starts no attempt lands before step 2 (conservative)
    let mut c = in_progress();
    let mut e = c.history[0].clone();
    e.kind = "law_saved".into();
    c.history.push(e);
    let err = c.submit_as(&who(Some(1), false), &sub(1), 4).unwrap_err();
    assert_eq!((err.id, err.field.as_str()), (PHASE_CHANGED, "rev"));
    // equal rev goes through
    assert!(c.submit_as(&who(Some(1), false), &sub(2), 4).is_ok());
}

#[test]
fn a_reopen_in_the_gap_fences_the_session_before_phase_changed() {
    let c = in_progress();
    let n = step(c.apply(&reopen("sheet", false), &call(1, P1))).next;
    let e = n.submit_as(&who(Some(1), false), &sub(1), 4).unwrap_err();
    assert_eq!(e.id, SESSION_FENCED, "RG-208-21 order: the fence is first");
}

#[test]
fn launch_while_to_validate_is_phase_waiting() {
    let e = handed().launch_allowed("planner").unwrap_err();
    assert_eq!((e.id, e.field.as_str()), (PHASE_WAITING, "phase"));
    assert_eq!(e.reason, "sheet is to_validate: the pilot decides");
    assert_eq!(
        handed().launch_allowed("codeur").unwrap_err().id,
        PHASE_WAITING
    );
    assert_eq!(
        in_progress().launch_allowed("codeur").unwrap_err().id,
        PHASE_ROLE_REFUSED
    );
    assert_eq!(
        all_validated().launch_allowed("codeur").unwrap_err().id,
        PHASE_ROLE_REFUSED
    );
    assert_eq!(
        handed()
            .finish(End::Abandoned, "pilot", 9)
            .launch_allowed("planner")
            .unwrap_err()
            .id,
        CHANTIER_ENDED
    );
}

#[test]
fn amend_with_nonempty_list_owes_a_launch() {
    let c = handed().decide("validate", 3).unwrap().next;
    let list = [Spec::new("code", &["codeur"], true)];
    let n = c.amend(&list, 4).unwrap().next;
    let l = next_launch(&n, "x", None).expect("a launch is owed");
    assert_eq!((l.role.as_str(), l.attempt), ("codeur", 4));
    let done = all_validated().amend(&[], 9).unwrap().next;
    assert_eq!(next_launch(&done, "x", None), None);
}

#[test]
fn launch_carries_the_attempt() {
    let v = handed().decide("validate", 3).unwrap().next;
    assert_eq!(next_launch(&v, "x", None).unwrap().attempt, 3);
    let r = handed().decide("resume", 3).unwrap().next;
    assert_eq!(next_launch(&r, "x", None).unwrap().attempt, 3);
    let mut r5 = attempt_5();
    r5.history.last_mut().unwrap().by = "system".into();
    assert_eq!(next_launch(&r5, "x", None), None, "no pilot entry is last");
    r5.history.last_mut().unwrap().by = "pilot".into();
    assert_eq!(next_launch(&r5, "x", None).unwrap().attempt, 5);
}
