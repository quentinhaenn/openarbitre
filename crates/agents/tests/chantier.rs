//! Phases, cycle, state machine, gate, end (ST-39 T-1; matrix rows 1 to 4, 8 to 22, 24, 25,
//! 28, 29, 36 to 38 at rule level; PROP-ST39-1, 3).

use anvil_agents::chantier::{
    Actor, Alert, Applied, Call, Chantier, Confirm, End, PilotEvent, Spec, State, builtin_full,
    builtin_light, decode_specs, encode_specs, validate_cycle,
};
use anvil_agents::reconcile::Held;
use anvil_agents::refusal::*;
use anvil_agents::work::DocKind;
use proptest::prelude::*;

/// Six-phase fixture the machine tests were written on (ST-39); the built-ins are tested below.
fn legacy() -> Vec<Spec> {
    vec![
        Spec::new("story", &["story-writer"], true),
        Spec::new("specs", &["specificateur", "architecte"], true),
        Spec::new("plan", &["planner"], true),
        Spec::new("da", &["devil-advocate"], true),
        Spec::new("code", &["skeleton", "codeur"], true),
        Spec::new("review", &["reviewer"], true),
    ]
}

fn fresh() -> Chantier {
    Chantier::create(&legacy(), "system", 1)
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
fn builtin_cycles_order_roles_and_validity() {
    let full = builtin_full();
    let names: Vec<&str> = full.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["sheet", "da", "skeleton", "code", "review"]);
    assert_eq!(
        full[0].roles,
        ["planner", "story-writer", "specificateur", "architecte"]
    );
    assert_eq!(full[3].roles, ["codeur"]);
    assert!(full.iter().all(|s| s.pilot));
    assert_eq!(validate_cycle(&full), Ok(()));
    let light = builtin_light();
    let names: Vec<&str> = light.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["sheet", "code", "review"]);
    assert_eq!(light[0], full[0]);
    assert!(light.iter().all(|s| s.pilot));
    assert_eq!(validate_cycle(&light), Ok(()));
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
    let mut cycle = legacy();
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
    let clash = [Spec::new("specs", &["planner"], true)];
    let e = c.amend(&clash, 7).unwrap_err();
    assert_eq!((e.id, e.field.as_str()), (PHASE_INVALID, "phases[0].name"));
    // 12 phases in all
    let many: Vec<Spec> = (0..10)
        .map(|i| Spec::new(&format!("p{i}"), &["planner"], true))
        .collect();
    assert_eq!(id(c.amend(&many, 7)), PHASE_INVALID); // 3 validated + 10 > 12
    assert!(c.amend(&many[..9], 7).is_ok());
}

#[test]
fn cycle_validation_boundaries_row_8() {
    let p = |i: usize| Spec::new(&format!("p{i}"), &["planner"], true);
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
    // role words of cards (ST-192: a cycle names no role without a card)
    let words = [
        "planner",
        "specificateur",
        "architecte",
        "story-writer",
        "devil-advocate",
        "skeleton",
        "codeur",
        "reviewer",
        "orchestrator",
    ];
    let roles = |n: usize| words[..n].iter().map(|w| w.to_string()).collect::<Vec<_>>();
    let with = |n| Spec {
        name: "a".into(),
        roles: roles(n),
        pilot: true,
    };
    assert_eq!(validate_cycle(&[with(8)]), Ok(()));
    assert_eq!(id(validate_cycle(&[with(9)])), PHASE_INVALID);
    let name = |n: usize| Spec::new(&"a".repeat(n), &["planner"], true);
    assert_eq!(validate_cycle(&[name(32)]), Ok(()));
    assert_eq!(id(validate_cycle(&[name(33)])), PHASE_INVALID);
    assert_eq!(
        id(validate_cycle(&[Spec::new("Bad", &["planner"], true)])),
        PHASE_INVALID
    );
    assert_eq!(
        id(validate_cycle(&[Spec::new(
            "a",
            &["planner", "planner"],
            true
        )])),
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
        id(f.amend(&[Spec::new("x", &["planner"], true)], 10)),
        CHANTIER_ENDED
    );
    assert_eq!(id(f.submit("reviewer", "s", 10)), CHANTIER_ENDED);
    assert_eq!(id(f.decide("validate", 10)), CHANTIER_ENDED);
    assert_eq!(id(f.launch_allowed("reviewer")), CHANTIER_ENDED);
    let o = upto(5).finish(End::OutsideCycle, "pilot", 9);
    assert_eq!(o.alert, Alert::CycleBypassed);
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
    let b = legacy();
    assert_eq!(decode_specs(&encode_specs(&b)), Ok(b));
    assert!(decode_specs("garbage").is_err());
    // well-formed JSON but 13 phases: no longer a valid cycle
    let big: Vec<Spec> = (0..13)
        .map(|i| Spec::new(&format!("p{i}"), &["planner"], true))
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
                    let list: Vec<Spec> = (0..*n).map(|i| Spec::new(&format!("n{t}-{i}"), &["planner"], i % 2 == 0)).collect();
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

// ---- ST-52 PR 3: the note of "Request changes" (RG-ST52-9, cases 33, 35 to 38, 41) ----

fn waiting_plan() -> Chantier {
    upto(2).submit("planner", "s-a", 5).unwrap().next
}

fn note_of(c: &Chantier) -> String {
    c.history.last().unwrap().note.clone()
}

fn noted(raw: &str) -> Chantier {
    waiting_plan().decide_with("resume", raw, 6).unwrap().next
}

#[test]
fn a_note_is_stored_on_the_resumed_entry_and_nowhere_else_case_33() {
    let c = noted("tighten T-2");
    let last = c.history.last().unwrap();
    assert_eq!(
        (last.kind.as_str(), last.note.as_str()),
        ("resumed", "tighten T-2")
    );
    assert!(
        c.history[..c.history.len() - 1]
            .iter()
            .all(|e| e.note.is_empty())
    );
    assert_eq!(states(&c)[2], "in_progress");
}

#[test]
fn no_note_or_a_blank_one_stores_nothing_case_35() {
    for raw in ["", " \n\t ", "\u{7}\u{200b}"] {
        assert_eq!(note_of(&noted(raw)), "", "{raw:?}");
    }
    let fields = waiting_plan().decide("resume", 6).unwrap().next.fields();
    let history = &fields.iter().find(|(k, _)| *k == "history").unwrap().1;
    assert!(!history.contains("note"), "{history}");
}

#[test]
fn the_cap_is_500_characters_after_cleaning_and_refuses_never_cuts_case_36() {
    let ok = "é".repeat(500);
    assert_eq!(note_of(&noted(&ok)), ok);
    let r = waiting_plan()
        .decide_with("resume", &"é".repeat(501), 6)
        .unwrap_err();
    assert_eq!((r.id, r.field.as_str()), (PHASE_INVALID, "note"));
    assert_eq!(note_of(&noted(&format!("{}x", " ".repeat(501)))), "x");
}

#[test]
fn a_note_is_one_line_without_control_characters_case_37() {
    assert_eq!(note_of(&noted("a\r\n b\u{7}\tc")), "a b c");
}

#[test]
fn a_note_goes_with_resume_or_back_only_case_38() {
    let w = waiting_plan();
    let r = w.decide_with("validate", "please", 6).unwrap_err();
    assert_eq!((r.id, r.field.as_str()), (PHASE_INVALID, "note"));
    assert_eq!(
        id(w.decide_with("nope", "please", 6)),
        PHASE_TRANSITION_REFUSED
    );
    // back-<phase> keeps the pilot's note on its `reopened` entry (ST-76 RG-76-3)
    let back = w
        .decide_with("back-specs", "  fix\tthe  spec ", 6)
        .unwrap()
        .next;
    let e = back.history.last().unwrap();
    assert_eq!(
        (e.kind.as_str(), e.phase.as_str(), e.note.as_str()),
        ("reopened", "specs", "fix the spec")
    );
    let r = w
        .decide_with("back-specs", &"é".repeat(501), 6)
        .unwrap_err();
    assert_eq!((r.id, r.field.as_str()), (PHASE_INVALID, "note"));
    // without a note the options behave as before
    assert!(w.decide_with("validate", "  ", 6).is_ok());
    assert!(w.decide_with("back-specs", "", 6).is_ok());
}

#[test]
fn the_other_refusals_come_before_the_note_ones() {
    assert_eq!(
        id(upto(2).decide_with("resume", "x", 6)),
        PHASE_TRANSITION_REFUSED
    );
    let long = "x".repeat(501);
    assert_eq!(
        id(upto(6).decide_with("resume", &long, 6)),
        PHASE_TRANSITION_REFUSED
    );
}

#[test]
fn the_submitter_is_the_last_session_that_handed_the_phase_over() {
    let w = waiting_plan();
    assert_eq!(w.submitter("plan"), Some("s-a"));
    assert_eq!(w.submitter("specs"), Some("s-1"));
    assert_eq!(w.submitter("da"), None);
    let r = w.decide("resume", 6).unwrap().next;
    let again = r.submit("planner", "s-b", 7).unwrap().next;
    assert_eq!(again.submitter("plan"), Some("s-b"));
    assert_eq!(fresh().submitter("story"), None);
}

#[test]
fn the_note_survives_the_record_and_an_old_history_decodes_case_41() {
    let c = noted("tighten");
    let fields = c.fields();
    let get = |k: &str| fields.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    assert_eq!(Chantier::decode(get), Ok(Some(c.clone())));
    let with = |h: &'static str| {
        move |n: &str| {
            if n == "history" {
                Some(h.to_string())
            } else {
                get(n)
            }
        }
    };
    let old = r#"[{"at":1,"kind":"created","phase":"","by":"system"}]"#;
    let d = Chantier::decode(with(old)).unwrap().unwrap();
    assert_eq!(d.history[0].note, "");
    let bad = r#"[{"at":1,"kind":"resumed","phase":"plan","by":"pilot","note":3}]"#;
    assert!(Chantier::decode(with(bad)).is_err());
}

#[test]
fn the_alert_is_a_kind_and_a_pilot_decision_clears_it_rg_76_7() {
    let get = |text: &'static str| {
        move |k: &str| match k {
            "phases" => Some(encode_phases(&upto(2))),
            "alert" => Some(text.to_string()),
            _ => None,
        }
    };
    let alert = |t: &'static str| Chantier::decode(get(t)).map(|c| c.unwrap().alert);
    assert_eq!(alert("").unwrap(), Alert::None);
    assert_eq!(alert("cycle_bypassed").unwrap(), Alert::CycleBypassed);
    assert_eq!(alert("cap_reached").unwrap(), Alert::CapReached);
    assert_eq!(alert("cycle_lightened").unwrap(), Alert::CycleLightened);
    assert!(alert("other").is_err());
    for kind in [Alert::CapReached, Alert::CycleLightened] {
        let mut w = waiting_plan();
        w.alert = kind;
        assert_eq!(w.decide("validate", 6).unwrap().next.alert, Alert::None);
        let mut r = upto(2);
        r.alert = kind;
        assert_eq!(r.reopen("plan", 6).unwrap().next.alert, Alert::None);
        assert_eq!(r.amend(&[], 6).unwrap().next.alert, Alert::None);
    }
}

fn encode_phases(c: &Chantier) -> String {
    c.fields()
        .into_iter()
        .find(|(k, _)| *k == "phases")
        .unwrap()
        .1
}

#[test]
fn entry_base_and_warnings_round_trip_and_old_entries_decode_rg_76_3() {
    let sub = upto(2).submit("planner", "s-a", 5).unwrap().next;
    let confirm = Confirm {
        light: false,
        lightened: false,
    };
    let mut sheet = Chantier::create(&builtin_full(), "system", 1);
    sheet = sheet
        .submit_with("planner", "s-a", "abc123", &[], 2)
        .unwrap()
        .next;
    sheet = sheet
        .decide_in("validate", "", false, Some(&confirm), 3)
        .unwrap()
        .next;
    let fields = sheet.fields();
    let get = |k: &str| fields.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    let back = Chantier::decode(get).unwrap().unwrap();
    assert_eq!(back, sheet);
    assert_eq!(back.history[1].base, "abc123");
    // an entry with neither field (stored before ST-76) reads with empty ones
    assert!(
        sub.history
            .iter()
            .all(|e| e.base.is_empty() && e.warnings.is_empty())
    );
    let history = fields
        .iter()
        .find(|(k, _)| *k == "history")
        .unwrap()
        .1
        .clone();
    assert!(history.contains(r#""base":"abc123""#), "{history}");
}

#[test]
fn light_drops_da_and_skeleton_and_goes_with_the_sheet_only_rg_76_2() {
    let confirm = |light| Confirm {
        light,
        lightened: light,
    };
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    c = c.submit("planner", "s", 2).unwrap().next;
    let r = c
        .decide_in("resume", "", false, Some(&confirm(true)), 3)
        .unwrap_err();
    assert_eq!((r.id, r.field.as_str()), (PHASE_INVALID, "cycle"));
    let l = c
        .decide_in("validate", "", false, Some(&confirm(true)), 3)
        .unwrap()
        .next;
    let names: Vec<&str> = l.phases.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["sheet", "code", "review"]);
    assert_eq!(l.phases[1].state, State::InProgress);
    assert_eq!(l.alert, Alert::CycleLightened);
    // a phase that is not the sheet takes no confirmation
    let w = waiting_plan();
    let r = w
        .decide_in("validate", "", false, Some(&confirm(false)), 6)
        .unwrap_err();
    assert_eq!((r.id, r.field.as_str()), (PHASE_INVALID, "cycle"));
}

#[test]
fn resume_on_an_in_progress_phase_needs_idle_and_bumps_the_round_rg_76_6() {
    let c = upto(2);
    assert_eq!(id(c.decide_with("resume", "", 6)), PHASE_TRANSITION_REFUSED);
    let n = c.decide_in("resume", "again", true, None, 6).unwrap().next;
    assert_eq!(
        (n.phases[2].round, n.phases[2].state),
        (1, State::InProgress)
    );
    assert_eq!(n.history.last().unwrap().note, "again");
    // idle never lets validate or back act on an in-progress phase
    assert_eq!(
        id(c.decide_in("validate", "", true, None, 6)),
        PHASE_TRANSITION_REFUSED
    );
    assert_eq!(
        id(c.decide_in("back-story", "", true, None, 6)),
        PHASE_TRANSITION_REFUSED
    );
}

// CTDD: RG-192-18
#[test]
fn a_cycle_naming_a_role_without_a_card_is_refused_at_declaration() {
    let with = |roles: &[&str]| validate_cycle(&[Spec::new("a", roles, true)]);
    let e = with(&["planner", "developer"]).unwrap_err();
    assert_eq!(
        (e.id, e.field.as_str()),
        ("role_has_no_card", "phases[0].roles")
    );
    // `my-agent` is a card name, not a role word of a session
    assert_eq!(with(&["my-agent"]).unwrap_err().id, "role_has_no_card");
    // a card role on every place of a phase, and every role word of the table, passes
    assert_eq!(with(&["planner", "reviewer"]), Ok(()));
    for role in ["setup", "inbox-triager", "orchestrator", "story-writer"] {
        assert_eq!(with(&[role]), Ok(()), "{role}");
    }
    // the shape errors keep coming first
    assert_eq!(with(&[]).unwrap_err().id, PHASE_INVALID);
}

#[test]
fn the_last_submitter_is_the_last_session_whatever_the_phase_st_197() {
    assert_eq!(fresh().last_submitter(), None, "nothing submitted");
    let c = upto(2);
    assert_eq!(c.last_submitter(), Some("s-1"));
    let w = c.submit("planner", "s-a", 6).unwrap().next;
    assert_eq!(w.last_submitter(), Some("s-a"), "a later phase wins");
    let back = w.decide("resume", 7).unwrap().next;
    assert_eq!(
        back.last_submitter(),
        Some("s-a"),
        "a resume is not a submit"
    );
    let again = back.submit("planner", "s-b", 8).unwrap().next;
    assert_eq!(
        again.last_submitter(),
        Some("s-b"),
        "the latest of the same phase"
    );
}

// ---- ST-216 T-9: `Resume { held }` (RG-216-23) ----

fn resume_apply(c: &Chantier, held: Held, rev: u64) -> Result<Applied, Refusal> {
    let ev = PilotEvent::Resume {
        note: "",
        cites: &[],
        held,
    };
    let call = Call {
        actor: Actor::Pilot,
        rev,
        payload: "p",
        lazy_digest: "",
        now: 10,
    };
    c.apply(&ev, &call)
}

fn lost() -> Held {
    Held::Lost("s-7".into())
}

#[test]
fn apply_resume_lost_is_session_lost_after_table_cell() {
    let c = fresh();
    let e = resume_apply(&c, lost(), 1).expect_err("a lost record");
    assert_eq!((e.id, e.field.as_str()), (SESSION_LOST, "session"));
    assert!(e.reason.contains("s-7"), "{}", e.reason);
    // the table cell comes first: no phase waits or runs, so `resume` is refused by the table
    let done = upto(6);
    assert_eq!(done.current(), None);
    let e = resume_apply(&done, lost(), done.rev()).expect_err("table");
    assert_eq!(e.id, PHASE_TRANSITION_REFUSED);
}

#[test]
fn stale_rev_wins_over_session_lost() {
    let c = fresh();
    let e = resume_apply(&c, lost(), 0).expect_err("stale");
    assert_eq!(e.id, REV_STALE);
    // an ended work item is refused before the held check as well
    let ended = c.finish(End::Ended, "pilot", 5);
    assert_eq!(
        resume_apply(&ended, lost(), ended.rev())
            .expect_err("ended")
            .id,
        CHANTIER_ENDED
    );
}

#[test]
fn resume_on_to_validate_accepted_unless_lost() {
    let waiting = fresh().submit("story-writer", "s-1", 2).unwrap().next;
    assert_eq!(states(&waiting)[0], "to_validate");
    for held in [Held::Free, Held::Live] {
        let Ok(Applied::Step(s)) = resume_apply(&waiting, held.clone(), 2) else {
            panic!("{held:?}: accepted")
        };
        assert_eq!(s.next.history.last().unwrap().kind, "resumed");
        assert_eq!(
            s.next.phases[0].round, waiting.phases[0].round,
            "a waiting phase keeps its round"
        );
    }
    let e = resume_apply(&waiting, lost(), 2).expect_err("lost");
    assert_eq!(e.id, SESSION_LOST);
}

#[test]
fn resume_on_in_progress_follows_held() {
    let c = fresh();
    let Ok(Applied::Step(s)) = resume_apply(&c, Held::Free, 1) else {
        panic!("free: accepted")
    };
    assert_eq!(s.next.phases[0].round, 1, "the round is bumped");
    let e = resume_apply(&c, Held::Live, 1).expect_err("a live session of the attempt");
    assert_eq!(e.id, PHASE_TRANSITION_REFUSED);
    assert!(
        e.reason.contains("resume needs every session ended"),
        "{}",
        e.reason
    );
}

// CTDD: RG-197-26
#[test]
fn handed_over_is_the_commit_of_a_validated_phase_of_the_cycle() {
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    for (role, name, base) in [
        ("planner", "sheet", "c1"),
        ("devil-advocate", "da", "c2"),
        ("skeleton", "skeleton", "c3"),
    ] {
        c = c.submit_with(role, "s", base, &[], 2).unwrap().next;
        assert_eq!(c.handed_over(name), None, "{name} waits for the pilot");
        c = c.decide("validate", 3).unwrap().next;
        assert_eq!(c.handed_over(name), Some(base));
    }
    // back to the sheet, then Light: the old skeleton is no longer of the cycle
    let back = c.reopen("sheet", 4).unwrap().next;
    assert_eq!(back.handed_over("skeleton"), None);
    let again = back.submit_with("planner", "s", "c4", &[], 5).unwrap().next;
    let light = Confirm {
        light: true,
        lightened: false,
    };
    let c = again.decide_in("validate", "", false, Some(&light), 6);
    let c = c.unwrap().next;
    assert_eq!(c.handed_over("sheet"), Some("c4"));
    assert_eq!(c.handed_over("skeleton"), None);
}

// CTDD: RG-197-26: a phase no pilot validates, and a hand-over with no commit
#[test]
fn handed_over_covers_a_phase_validated_by_its_submit() {
    let cycle = [
        Spec::new("skeleton", &["skeleton"], false),
        Spec::new("code", &["codeur"], true),
    ];
    let c = Chantier::create(&cycle, "system", 1);
    let with = c.submit_with("skeleton", "s", "c3", &[], 2).unwrap().next;
    assert_eq!(with.handed_over("skeleton"), Some("c3"));
    let without = c.submit("skeleton", "s", 2).unwrap().next;
    assert_eq!(without.handed_over("skeleton"), Some(""));
}

// ST-209 G1: a phase that owns a document never runs without the pilot's approval
#[test]
fn a_document_phase_without_the_pilot_is_refused() {
    for kind in DocKind::ALL {
        let list = [
            Spec::new("code", &["codeur"], true),
            Spec::new(kind.word(), &["planner"], false),
        ];
        let e = validate_cycle(&list).expect_err(kind.word());
        assert_eq!(
            (e.id, e.field.as_str()),
            (PHASE_INVALID, "phases[1].pilot"),
            "{}",
            kind.word()
        );
        let c = Chantier::create(&[Spec::new("x", &["codeur"], true)], "system", 1);
        let e = c.amend(&list, 2).expect_err("amend");
        assert_eq!(e.field, "phases[1].pilot");
        assert!(decode_specs(&encode_specs(&list)).is_err(), "stored");
    }
    let auto = [
        Spec::new("skeleton", &["skeleton"], false),
        Spec::new("code", &["codeur"], false),
    ];
    assert!(validate_cycle(&auto).is_ok());
}

// ---- ST-253 RG-253-3: the budget of the record ----

// CTDD: RG-253-3
#[test]
fn a_budget_roundtrips_through_the_record_fields() {
    // red against the stub: the fields do not encode the budget yet
    let mut c = fresh();
    c.budget = Some(500);
    let f = c.fields();
    let get = |k: &str| f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    let back = Chantier::decode(get).unwrap().unwrap();
    assert_eq!(back.budget, Some(500), "the budget is encoded: {f:?}");
    assert_eq!(back, c);
}

/// Green against the stub: an old record decodes with no budget (RG-253-3 plumbing).
#[test]
fn an_old_record_decodes_with_no_budget() {
    // green against the stub: the field is optional, an old record reads as no budget
    let c = fresh();
    let f = c.fields();
    assert!(!f.iter().any(|(k, _)| *k == "budget"));
    let get = |k: &str| f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    let back = Chantier::decode(get).unwrap().unwrap();
    assert_eq!(back.budget, None);
    assert_eq!(back, c);
}
