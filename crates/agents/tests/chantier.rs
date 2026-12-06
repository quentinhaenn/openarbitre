//! Phases, cycle, state machine, gate, end (ST-39 T-1; matrix rows 1 to 4, 8 to 22, 24, 25,
//! 28, 29, 36 to 38 at rule level; PROP-ST39-1, 3).

use arbitre_agents::chantier::{
    Chantier, End, Spec, State, builtin, decode_specs, encode_specs, validate_cycle,
};
use arbitre_agents::refusal::*;
use proptest::prelude::*;

fn fresh() -> Chantier {
    Chantier::create(&builtin(), "system", 1)
}

fn states(c: &Chantier) -> Vec<&'static str> {
    c.phases.iter().map(|p| p.state.as_str()).collect()
}

/// Submit by the first role of the current phase, then the pilot validates.
fn pass(c: &Chantier) -> Chantier {
    let i = c.current().unwrap();
    let role = c.phases[i].roles[0].clone();
    let sub = c.submit(&role, "s-1", 2).unwrap().next;
    sub.decide("validate", 3).unwrap().next
}

fn upto(n: usize) -> Chantier {
    (0..n).fold(fresh(), |c, _| pass(&c))
}

fn id<T: std::fmt::Debug>(r: Result<T, Refusal>) -> &'static str {
    r.expect_err("a refusal").id
}

#[test]
fn create_opens_the_first_phase_and_logs_it() {
    let c = fresh();
    assert_eq!(
        states(&c),
        [
            "in_progress",
            "closed",
            "closed",
            "closed",
            "closed",
            "closed"
        ]
    );
    assert_eq!(c.history.len(), 1);
    assert_eq!(c.history[0].kind, "created");
    assert_eq!(c.current(), Some(0));
    assert_eq!(c.end, End::None);
}

#[test]
fn builtin_cycle_order_roles_and_validity() {
    let b = builtin();
    let names: Vec<&str> = b.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["story", "specs", "plan", "da", "code", "review"]);
    assert_eq!(b[1].roles, ["specificateur", "architecte"]);
    assert!(b.iter().all(|s| s.pilot));
    assert_eq!(validate_cycle(&b), Ok(()));
}

#[test]
fn launch_gate_rows_2_3_4_25() {
    let c = upto(2); // plan in progress
    assert_eq!(c.launch_allowed("planner"), Ok(()));
    let e = c.launch_allowed("codeur").unwrap_err();
    assert_eq!(e.id, PHASE_ROLE_REFUSED);
    assert_eq!(e.reason, "plan is in_progress: allowed roles planner");
    // a new work item starts at its first phase (row 4)
    assert_eq!(id(fresh().launch_allowed("codeur")), PHASE_ROLE_REFUSED);
    assert_eq!(fresh().launch_allowed("story-writer"), Ok(()));
    // all validated (row 25)
    let done = upto(6);
    let e = done.launch_allowed("reviewer").unwrap_err();
    assert_eq!(e.reason, "all phases are validated, reopen one");
}

#[test]
fn submit_asks_the_pilot_with_one_option_per_earlier_phase() {
    let c = upto(2);
    let step = c.submit("planner", "s-9", 5).unwrap();
    assert_eq!(states(&step.next)[2], "to_validate");
    assert_eq!(step.next.phases[2].round, 1);
    let d = step.open.unwrap();
    assert_eq!(d.phase, "plan");
    let keys: Vec<&str> = d.options.iter().map(|o| o.0.as_str()).collect();
    assert_eq!(keys, ["validate", "resume", "back-story", "back-specs"]);
    let last = step.next.history.last().unwrap();
    assert_eq!(
        (last.kind.as_str(), last.phase.as_str(), last.by.as_str()),
        ("submitted", "plan", "s-9")
    );
}

#[test]
fn submit_without_pilot_validates_and_opens_the_next() {
    let mut cycle = builtin();
    cycle[0].pilot = false;
    let c = Chantier::create(&cycle, "system", 1);
    let step = c.submit("story-writer", "s-1", 2).unwrap();
    assert!(step.open.is_none());
    assert_eq!(states(&step.next)[..2], ["validated", "in_progress"]);
    let kinds: Vec<&str> = step.next.history.iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(kinds, ["created", "submitted", "validated"]);
}

#[test]
fn submit_refusals_rows_11_12() {
    let c = upto(2);
    assert_eq!(id(c.submit("codeur", "s", 2)), PHASE_TRANSITION_REFUSED);
    let sub = c.submit("planner", "s", 2).unwrap().next;
    assert_eq!(id(sub.submit("planner", "s", 3)), PHASE_TRANSITION_REFUSED);
    assert_eq!(
        id(upto(6).submit("reviewer", "s", 2)),
        PHASE_TRANSITION_REFUSED
    );
}

#[test]
fn decide_validate_resume_back_rows_13_to_16() {
    let sub = upto(2).submit("planner", "s", 2).unwrap().next;
    let v = sub.decide("validate", 3).unwrap().next;
    assert_eq!(states(&v)[2..4], ["validated", "in_progress"]);
    let r = sub.decide("resume", 3).unwrap().next;
    assert_eq!(states(&r)[2], "in_progress");
    // the next hand-over is a new round, so a new item id
    let again = r.submit("planner", "s", 4).unwrap();
    assert_eq!(again.next.phases[2].round, 2);
    assert_ne!(
        upto(2)
            .submit("planner", "s", 2)
            .unwrap()
            .open
            .unwrap()
            .item_id("c"),
        again.open.unwrap().item_id("c")
    );
    // send back to specs: plan, da, code, review closed, specs in progress, history kept
    let b = sub.decide("back-specs", 3).unwrap().next;
    assert_eq!(
        states(&b),
        [
            "validated",
            "in_progress",
            "closed",
            "closed",
            "closed",
            "closed"
        ]
    );
    assert_eq!(b.history.len(), sub.history.len() + 1);
    assert_eq!(b.history.last().unwrap().kind, "reopened");
    // an answered item: nothing to decide any more
    assert_eq!(id(v.decide("validate", 4)), PHASE_TRANSITION_REFUSED);
    // unknown option, a later phase, the current phase itself
    assert_eq!(id(sub.decide("back-code", 3)), PHASE_TRANSITION_REFUSED);
    assert_eq!(id(sub.decide("back-plan", 3)), PHASE_TRANSITION_REFUSED);
    assert_eq!(id(sub.decide("nope", 3)), PHASE_TRANSITION_REFUSED);
    // not waiting for a decision at all
    assert_eq!(id(upto(2).decide("validate", 3)), PHASE_TRANSITION_REFUSED);
}

#[test]
fn reopen_after_all_validated_row_24_and_unknown_phase() {
    let done = upto(6);
    assert!(done.all_validated());
    let r = done.reopen("review", 9).unwrap().next;
    assert_eq!(states(&r)[4..], ["validated", "in_progress"]);
    assert!(!r.all_validated());
    assert_eq!(id(done.reopen("nope", 9)), PHASE_INVALID);
    // a phase not reached yet cannot be reopened
    assert_eq!(id(upto(2).reopen("code", 9)), PHASE_INVALID);
    // the current phase can
    assert_eq!(
        states(&upto(2).reopen("plan", 9).unwrap().next)[2],
        "in_progress"
    );
}

#[test]
fn amend_rows_18_to_21() {
    let c = upto(3); // story, specs, plan validated; da in progress
    let list = [
        Spec::new("code", &["codeur"], true),
        Spec::new("review", &["reviewer"], true),
    ];
    let a = c.amend(&list, 7).unwrap().next;
    let names: Vec<&str> = a.phases.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["story", "specs", "plan", "code", "review"]);
    assert_eq!(
        states(&a),
        [
            "validated",
            "validated",
            "validated",
            "in_progress",
            "closed"
        ]
    );
    assert_eq!(a.history.len(), c.history.len() + 1);
    assert_eq!(&a.history[..c.history.len()], &c.history[..]);
    // empty list: refused when nothing is validated, all validated otherwise
    assert_eq!(id(fresh().amend(&[], 7)), PHASE_INVALID);
    assert!(c.amend(&[], 7).unwrap().next.all_validated());
    // a name already validated
    let clash = [Spec::new("specs", &["x"], true)];
    let e = c.amend(&clash, 7).unwrap_err();
    assert_eq!((e.id, e.field.as_str()), (PHASE_INVALID, "phases[0].name"));
    // 12 phases in all
    let many: Vec<Spec> = (0..10)
        .map(|i| Spec::new(&format!("p{i}"), &["r"], true))
        .collect();
    assert_eq!(id(c.amend(&many, 7)), PHASE_INVALID); // 3 validated + 10 > 12
    assert!(c.amend(&many[..9], 7).is_ok());
}

#[test]
fn cycle_validation_boundaries_row_8() {
    let p = |i: usize| Spec::new(&format!("p{i}"), &["r"], true);
    assert_eq!(validate_cycle(&(0..12).map(p).collect::<Vec<_>>()), Ok(()));
    assert_eq!(
        id(validate_cycle(&(0..13).map(p).collect::<Vec<_>>())),
        PHASE_INVALID
    );
    assert_eq!(id(validate_cycle(&[])), PHASE_INVALID);
    let dup = [p(1), p(1)];
    assert_eq!(validate_cycle(&dup).unwrap_err().field, "phases[1].name");
    let empty_roles = [Spec::new("a", &[], true)];
    assert_eq!(
        validate_cycle(&empty_roles).unwrap_err().field,
        "phases[0].roles"
    );
    let roles = |n: usize| (0..n).map(|i| format!("r{i}")).collect::<Vec<_>>();
    let with = |n| Spec {
        name: "a".into(),
        roles: roles(n),
        pilot: true,
    };
    assert_eq!(validate_cycle(&[with(8)]), Ok(()));
    assert_eq!(id(validate_cycle(&[with(9)])), PHASE_INVALID);
    let name = |n: usize| Spec::new(&"a".repeat(n), &["r"], true);
    assert_eq!(validate_cycle(&[name(32)]), Ok(()));
    assert_eq!(id(validate_cycle(&[name(33)])), PHASE_INVALID);
    assert_eq!(
        id(validate_cycle(&[Spec::new("Bad", &["r"], true)])),
        PHASE_INVALID
    );
    assert_eq!(
        id(validate_cycle(&[Spec::new("a", &["r", "r"], true)])),
        PHASE_INVALID
    );
    assert_eq!(
        id(validate_cycle(&[Spec::new("a", &["R"], true)])),
        PHASE_INVALID
    );
}

#[test]
fn merge_gate_rows_28_29() {
    let e = upto(5).gate("c").unwrap_err();
    assert_eq!(e.id, PHASE_NOT_VALIDATED);
    assert_eq!(e.reason, "c: review is in_progress");
    assert_eq!(upto(6).gate("c"), Ok(()));
}

#[test]
fn end_rule_rows_36_to_38() {
    assert_eq!(upto(6).end_for(Some(true)), Some(End::Ended));
    assert_eq!(upto(6).end_for(None), Some(End::Ended));
    assert_eq!(upto(6).end_for(Some(false)), None);
    assert_eq!(upto(5).end_for(Some(true)), Some(End::OutsideCycle));
    assert_eq!(upto(5).end_for(None), None);
    assert_eq!(upto(5).end_for(Some(false)), None);
}

#[test]
fn finish_is_final_and_every_transition_refuses_row_72() {
    let f = upto(6).finish(End::Ended, "pilot", 9);
    assert_eq!(f.history.last().unwrap().kind, "ended");
    assert_eq!(id(f.reopen("review", 10)), CHANTIER_ENDED);
    assert_eq!(
        id(f.amend(&[Spec::new("x", &["r"], true)], 10)),
        CHANTIER_ENDED
    );
    assert_eq!(id(f.submit("reviewer", "s", 10)), CHANTIER_ENDED);
    assert_eq!(id(f.decide("validate", 10)), CHANTIER_ENDED);
    assert_eq!(id(f.launch_allowed("reviewer")), CHANTIER_ENDED);
    let o = upto(5).finish(End::OutsideCycle, "pilot", 9);
    assert!(o.alert);
    let kinds: Vec<&str> = o
        .history
        .iter()
        .rev()
        .take(2)
        .map(|e| e.kind.as_str())
        .collect();
    assert_eq!(kinds, ["ended", "cycle_bypassed"]);
    assert_eq!(
        upto(1)
            .finish(End::Abandoned, "pilot", 9)
            .history
            .last()
            .unwrap()
            .kind,
        "abandoned"
    );
}

#[test]
fn record_fields_round_trip_and_unreadable_is_malformed() {
    let mut c = upto(3).submit("devil-advocate", "s", 4).unwrap().next;
    c.review = "acme/app#3".into();
    let fields = c.fields();
    let get = |k: &str| fields.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    assert_eq!(Chantier::decode(get), Ok(Some(c.clone())));
    // no phases: no record
    assert_eq!(Chantier::decode(|_| None), Ok(None));
    // hand-corrupted fields
    let bad = |k: &'static str, v: &'static str| {
        move |n: &str| {
            if n == k { Some(v.to_string()) } else { get(n) }
        }
    };
    assert!(Chantier::decode(bad("phases", "{not json")).is_err());
    assert!(Chantier::decode(bad("phases", r#"[{"name":"a"}]"#)).is_err());
    assert!(Chantier::decode(bad("history", "[1]")).is_err());
    assert!(Chantier::decode(bad("end", "weird")).is_err());
}

#[test]
fn stored_cycle_round_trip_and_invalid_is_rejected() {
    let b = builtin();
    assert_eq!(decode_specs(&encode_specs(&b)), Ok(b));
    assert!(decode_specs("garbage").is_err());
    // well-formed JSON but 13 phases: no longer a valid cycle
    let big: Vec<Spec> = (0..13)
        .map(|i| Spec::new(&format!("p{i}"), &["r"], true))
        .collect();
    assert!(decode_specs(&encode_specs(&big)).is_err());
}

#[derive(Debug, Clone)]
enum Op {
    Submit,
    Validate,
    Resume,
    Reopen(usize),
    Amend(usize),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        Just(Op::Submit),
        Just(Op::Validate),
        Just(Op::Resume),
        (0usize..8).prop_map(Op::Reopen),
        (0usize..4).prop_map(Op::Amend),
    ]
}

/// RG-ST39-1.3: validated prefix, at most one current phase, later phases closed.
fn shape_holds(c: &Chantier) -> bool {
    let v = c
        .phases
        .iter()
        .take_while(|p| p.state == State::Validated)
        .count();
    let rest = &c.phases[v..];
    let open = rest
        .iter()
        .filter(|p| matches!(p.state, State::InProgress | State::ToValidate))
        .count();
    rest.iter().all(|p| p.state != State::Validated)
        && open <= 1
        && rest.first().is_none_or(|p| p.state != State::Closed)
        && rest.iter().skip(1).all(|p| p.state == State::Closed)
}

proptest! {
    // PROP-ST39-1: the shape holds after any sequence, and the history only grows.
    #[test]
    fn any_sequence_keeps_the_shape_and_a_growing_history(ops in prop::collection::vec(op(), 0..40)) {
        let mut c = fresh();
        for (t, o) in ops.iter().enumerate() {
            let now = t as u64 + 2;
            let role = c.current().map(|i| c.phases[i].roles[0].clone()).unwrap_or_default();
            let step = match o {
                Op::Submit => c.submit(&role, "s", now),
                Op::Validate => c.decide("validate", now),
                Op::Resume => c.decide("resume", now),
                Op::Reopen(k) => {
                    let name = c.phases.get(*k % c.phases.len().max(1)).map(|p| p.name.clone()).unwrap_or_default();
                    c.reopen(&name, now)
                }
                Op::Amend(n) => {
                    let list: Vec<Spec> = (0..*n).map(|i| Spec::new(&format!("n{t}-{i}"), &["r"], i % 2 == 0)).collect();
                    c.amend(&list, now)
                }
            };
            if let Ok(s) = step {
                prop_assert!(s.next.history.len() > c.history.len());
                prop_assert_eq!(&s.next.history[..c.history.len()], &c.history[..]);
                c = s.next;
            }
            prop_assert!(shape_holds(&c), "{:?}", states(&c));
        }
    }
}
