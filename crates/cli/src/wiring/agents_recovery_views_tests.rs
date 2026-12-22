//! ST-216 T-17 (RG-216-11 show, 26, 27, D-3): `pr`, `decision_warnings`, `merged_outside` on
//! `chantier.list`/`show` and the reconcile report. Sim forge, no network. Red until phase 7.
//! Delta: `show.warnings` already carries the submit warnings (text), so the decision warnings
//! are served as `decision_warnings: [{id, message}]`.

use anvil_agents::chantier::End;
use anvil_core::{ForgeKind, ForgeObject, ForgeState, PortError};

use super::super::super::pr_of;
use super::*;

const SHOW: &str = "agents.chantier.show";
const LISTC: &str = "agents.chantier.list";
const REVIEW_AT: &str = "acme/app#7";

fn object_at(state: ForgeState) -> ForgeObject {
    ForgeObject {
        state,
        version: 1,
        head: None,
        base: None,
        passed: false,
    }
}

/// `c` with a review at `REVIEW_AT` in `state`, one ended session (nothing owed).
fn reviewed(tag: &str, state: ForgeState) -> Fx {
    let (f, _) = world(tag, &[]);
    plant(&f, "s-7", 1, ENDED);
    f.put_field("chantier", C, "review", REVIEW_AT);
    f.forge.put(ForgeKind::Review, REVIEW_AT, object_at(state));
    f
}

fn int_of(v: &Value, k: &str) -> Option<i64> {
    match v {
        Value::Object(o) => o.get(k).map(|x| match x {
            Value::Int(n) => *n,
            other => panic!("{k} is not an integer: {other:?}"),
        }),
        other => panic!("{other:?}"),
    }
}

fn show(f: &Fx) -> Value {
    f.run(SHOW, &[("chantier", C)], &[]).expect("show")
}

fn row_c(f: &Fx) -> Value {
    let out = f.run(LISTC, &[], &[]).expect("list");
    rows(&out, "chantiers")
        .into_iter()
        .find(|r| cell(r, "chantier") == C)
        .expect("the row of c")
}

fn merged_outside(out: &Value) -> Vec<String> {
    names(out, "merged_outside")
}

fn flag(v: &Value, k: &str) -> bool {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::Bool(b)) => *b,
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

// ---- pr (RG-216-26) ----

#[test]
fn pr_rows() {
    let rows: [(&str, Option<u64>); 11] = [
        ("acme/app#7", Some(7)),
        ("", None),
        ("acme/app", None),
        ("acme/app#", None),
        ("acme/app#07", Some(7)),
        ("x#12#34", Some(34)),
        ("x#12#", None),
        ("x#12a", None),
        ("x#-3", None),
        ("x#99999999999999999999", None),
        ("https://forge.example/acme/app/pull/7", None),
    ];
    for (review, want) in rows {
        assert_eq!(pr_of(review), want, "{review:?}");
    }
}

#[test]
fn pr_is_an_integer_not_text() {
    let (f, _) = world("vw-pr", &[]);
    f.put_field("chantier", C, "review", REVIEW_AT);
    assert_eq!(int_of(&show(&f), "pr"), Some(7));
    assert_eq!(int_of(&row_c(&f), "pr"), Some(7));
    for review in ["", "acme/app", "acme/app#"] {
        f.put_field("chantier", C, "review", review);
        let (s, l) = (show(&f), row_c(&f));
        for v in [&s, &l] {
            let Value::Object(o) = v else { panic!() };
            assert!(!o.contains_key("pr"), "{review:?}: null is absent");
        }
    }
}

// ---- warnings (RG-216-11) ----

#[test]
fn show_warnings_decision_missing_and_unexpected() {
    let (f, _) = world("vw-warn", &[]);
    let in_progress = f.get(C);
    let ok = |f: &Fx| rows(&show(f), "decision_warnings");
    assert_eq!(
        ok(&f).len(),
        0,
        "an item in progress with no decision is fine"
    );
    // to_validate with no open decision item
    let open = f.hand_over(C, "planner");
    f.put_field("chantier", C, "decision", "");
    let missing = ok(&f);
    assert_eq!(missing.len(), 1, "{missing:?}");
    assert_eq!(cell(&missing[0], "id"), "decision_missing");
    assert_ne!(cell(&missing[0], "message"), "");
    // to_validate with its decision open: nothing to say
    f.put_field("chantier", C, "decision", &open);
    assert_eq!(ok(&f).len(), 0);
    // in progress again while its decision is still open
    f.put(C, &in_progress);
    let unexpected = ok(&f);
    assert_eq!(unexpected.len(), 1, "{unexpected:?}");
    assert_eq!(cell(&unexpected[0], "id"), "decision_unexpected");
    // the same text the reconcile report gives
    let rep = rows(&reconcile(&f, By::Pilot), "warnings");
    assert_eq!(cell(&rep[0], "message"), cell(&unexpected[0], "message"));
    // the submit warnings of `show` keep their key and shape
    assert!(matches!(
        show(&f),
        Value::Object(o) if matches!(o.get("warnings"), Some(Value::List(_)))
    ));
}

// ---- merged_outside (RG-216-27, D-3) ----

#[test]
fn merged_review_is_reported_and_store_byte_equal_twice() {
    let f = reviewed("vw-merged", ForgeState::Merged);
    let before = snapshot(&f);
    let first = reconcile(&f, By::Pilot);
    assert_eq!(merged_outside(&first), [C]);
    assert_eq!(snapshot(&f), before, "no end, entry, field, item or alert");
    let second = reconcile(&f, By::Pilot);
    assert_eq!(merged_outside(&second), [C], "the same output twice");
    assert_eq!(snapshot(&f), before);
    assert_eq!(f.get(C).end, End::None);
    assert!(flag(&show(&f), "merged_outside"));
}

#[test]
fn open_or_unreadable_review_is_not_reported() {
    for (n, state) in [ForgeState::Open, ForgeState::Closed]
        .into_iter()
        .enumerate()
    {
        let f = reviewed(&format!("vw-open-{n}"), state);
        let before = snapshot(&f);
        assert_eq!(
            merged_outside(&reconcile(&f, By::Pilot)),
            Vec::<String>::new()
        );
        assert!(!flag(&show(&f), "merged_outside"));
        assert_eq!(snapshot(&f), before);
    }
    let f = reviewed("vw-unreadable", ForgeState::Merged);
    f.forge.fail_next(PortError::Unreachable);
    assert_eq!(
        merged_outside(&reconcile(&f, By::Pilot)),
        Vec::<String>::new()
    );
    f.forge.fail_next(PortError::Failed("down".into()));
    assert!(
        !flag(&show(&f), "merged_outside"),
        "unreadable is not merged"
    );
    let f = reviewed("vw-gone", ForgeState::Merged);
    f.put_field("chantier", C, "review", "acme/app#99"); // the forge knows no such review
    assert_eq!(
        merged_outside(&reconcile(&f, By::Pilot)),
        Vec::<String>::new()
    );
}

#[test]
fn closed_without_merge_is_never_merged_outside() {
    let f = reviewed("vw-closed", ForgeState::Closed);
    assert_eq!(
        merged_outside(&reconcile(&f, By::Pilot)),
        Vec::<String>::new()
    );
    assert!(!flag(&show(&f), "merged_outside"));
    f.forge
        .set_state(ForgeKind::Review, REVIEW_AT, ForgeState::Merged);
    assert_eq!(
        merged_outside(&reconcile(&f, By::Pilot)),
        [C],
        "merged then does count"
    );
}

#[test]
fn no_review_is_not_reported() {
    let (f, _) = world("vw-none", &[]);
    plant(&f, "s-7", 1, ENDED);
    assert_eq!(
        merged_outside(&reconcile(&f, By::Pilot)),
        Vec::<String>::new()
    );
    assert!(!flag(&show(&f), "merged_outside"));
}

#[test]
fn system_tick_does_not_call_the_forge() {
    let f = reviewed("vw-system", ForgeState::Merged);
    assert_eq!(
        merged_outside(&reconcile(&f, By::System)),
        Vec::<String>::new()
    );
    // a read the system tick made would have used this failure up
    f.forge.fail_next(PortError::Unreachable);
    assert_eq!(
        merged_outside(&reconcile(&f, By::System)),
        Vec::<String>::new()
    );
    assert_eq!(
        merged_outside(&reconcile(&f, By::Pilot)),
        Vec::<String>::new(),
        "the failure was still waiting: the tick never read"
    );
    assert_eq!(merged_outside(&reconcile(&f, By::Pilot)), [C]);
}

#[test]
fn pilot_end_after_merged_outside_ends_the_item() {
    let f = reviewed("vw-end", ForgeState::Merged);
    assert_eq!(merged_outside(&reconcile(&f, By::Pilot)), [C]);
    f.run("agents.chantier.end", &[("chantier", C)], &[])
        .expect("the pilot ends it");
    assert_eq!(
        f.get(C).end,
        End::OutsideCycle,
        "merged before every phase validated"
    );
}

#[test]
fn show_merged_outside_bool_from_one_read() {
    let f = reviewed("vw-show", ForgeState::Merged);
    let before = snapshot(&f);
    assert!(flag(&show(&f), "merged_outside"));
    assert_eq!(snapshot(&f), before, "a read writes nothing");
    f.forge
        .set_state(ForgeKind::Review, REVIEW_AT, ForgeState::Open);
    assert!(!flag(&show(&f), "merged_outside"));
    // the list rows do not read the forge
    f.forge.fail_next(PortError::Unreachable);
    let l = row_c(&f);
    let Value::Object(o) = &l else { panic!() };
    assert!(!o.contains_key("merged_outside"));
    assert!(
        !flag(&show(&f), "merged_outside"),
        "the waiting failure is read by show, not the list"
    );
}
