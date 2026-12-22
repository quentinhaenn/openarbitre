//! ST-216 T-2 and T-3: `owed`, `owed_launch`, `prerequisite`, `decision_check`, `resume_sessions`
//! (RG-216-3, 4, 11, 22, 23), literal values.

use anvil_agents::chantier::{Chantier, End, Entry, Spec, builtin_full, builtin_light};
use anvil_agents::machine::{next_launch, owed_launch};
use anvil_agents::reconcile::*;
use anvil_agents::session::{EndedAs, Lifecycle};

/// `[created, submitted(sheet, base c1), validated(pilot)]`: `code` in progress, attempt 3.
fn light_in_code() -> Chantier {
    let c = Chantier::create(&builtin_light(), "system", 1);
    let c = c.submit_with("planner", "s-1", "c1", &[], 2).unwrap().next;
    let c = c.decide("validate", 3).unwrap().next;
    assert_eq!(c.attempt(), 3);
    c
}

fn push(c: &mut Chantier, kind: &str, by: &str) {
    c.history.push(Entry {
        kind: kind.into(),
        by: by.into(),
        ..Entry::default()
    });
}

#[test]
fn owed_rows() {
    let c = light_in_code();
    // attempt 3, no holder
    assert_eq!(owed(&c, &[]), Some(3));
    assert_eq!(owed(&c, &[Some(3)]), None);
    // an older attempt does not hold it
    assert_eq!(owed(&c, &[Some(1)]), Some(3));
    // a pre-S-A1 record holds no attempt
    assert_eq!(owed(&c, &[None]), Some(3));
    // any one holder is enough
    assert_eq!(owed(&c, &[Some(1), None, Some(3)]), None);
    // a phase waiting for the pilot is not owed
    let waiting = Chantier::create(&builtin_light(), "system", 1);
    let waiting = waiting.submit("planner", "s-1", 2).unwrap().next;
    assert_eq!(owed(&waiting, &[]), None);
    // an ended item
    let ended = c.finish(End::Ended, "pilot", 9);
    assert_eq!(owed(&ended, &[]), None);
    // every phase validated: no current phase
    let mut done = Chantier::create(&builtin_light(), "system", 1);
    for role in ["planner", "codeur", "reviewer"] {
        done = done.submit(role, "s", 2).unwrap().next;
        done = done.decide("validate", 3).unwrap().next;
    }
    assert_eq!(owed(&done, &[]), None);
}

#[test]
fn custom_cycle_validated_by_session_is_owed_at_that_entry() {
    let cycle = [
        Spec::new("x", &["rx"], false),
        Spec::new("y", &["ry"], true),
    ];
    let c = Chantier::create(&cycle, "system", 1);
    assert_eq!(owed(&c, &[]), Some(1));
    // x is not a pilot phase: the session's submit validates it and starts y
    let c = c.submit("rx", "s-1", 2).unwrap().next;
    let kinds: Vec<_> = c
        .history
        .iter()
        .map(|e| (e.kind.as_str(), e.by.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [
            ("created", "system"),
            ("submitted", "s-1"),
            ("validated", "s-1")
        ]
    );
    assert_eq!(owed(&c, &[]), Some(3));
    assert_eq!(owed(&c, &[Some(1)]), Some(3));
    assert_eq!(owed(&c, &[Some(3)]), None);
}

const FILES: &str = "Files to read:\n- AGENTS.md, section \"Agents and tokens\"\n";

#[test]
fn created_is_owed_attempt_1() {
    let c = Chantier::create(&builtin_full(), "system", 1);
    let l = owed_launch(&c, "st-1", Some("ST-1")).unwrap();
    assert_eq!(
        (l.attempt, l.role.as_str(), l.base.as_str()),
        (1, "planner", "")
    );
    assert_eq!(
        l.message,
        format!(
            "Work item st-1, phase sheet, round 1, role planner.\n{FILES}\
             Documents (Anvil store):\n\
             - submit: agents.story.doc.submit {{kind: sheet}}\n\
             Record the tasks with agents.story.plan.set.\n"
        )
    );
}

#[test]
fn owed_launch_after_law_saved_is_attempt_3_role_codeur() {
    let mut c = light_in_code();
    // S-A5 appends entries that start no attempt, by anyone
    push(&mut c, "law_saved", "system");
    push(&mut c, "rebound", "s-9");
    let l = owed_launch(&c, "st-9", Some("ST-9")).unwrap();
    assert_eq!(
        (l.attempt, l.role.as_str(), l.base.as_str()),
        (3, "codeur", "c1")
    );
    assert_eq!(
        l.message,
        format!(
            "Work item st-9, phase code, round 1, role codeur.\n{FILES}\
             Documents (Anvil store):\n\
             - read: agents.story.doc.show {{kind: sheet}}\n\
             Move your tasks with agents.story.task.set.\n"
        )
    );
    // next_launch itself still sees no decision as the last entry
    assert_eq!(next_launch(&c, "st-9", Some("ST-9")), None);
}

#[test]
fn owed_launch_is_none_when_nothing_is_in_progress_or_ended() {
    let c = Chantier::create(&builtin_light(), "system", 1);
    let waiting = c.submit("planner", "s-1", 2).unwrap().next;
    assert_eq!(owed_launch(&waiting, "x", None), None);
    let ended = light_in_code().finish(End::Abandoned, "pilot", 9);
    assert_eq!(owed_launch(&ended, "x", None), None);
}

#[test]
fn next_launch_unchanged_after_a_pilot_decision() {
    let sheet = light_in_code();
    let after_validate = owed_launch(&sheet, "st-9", Some("ST-9"));
    assert!(after_validate.is_some());
    assert_eq!(after_validate, next_launch(&sheet, "st-9", Some("ST-9")));
    // a fix round with the pilot's note
    let mut c = sheet;
    c = c.submit_with("codeur", "s-2", "c2", &[], 4).unwrap().next;
    c = c.decide("validate", 5).unwrap().next;
    c = c.submit_with("reviewer", "s-3", "c3", &[], 6).unwrap().next;
    let back = c.decide_with("back-code", "fix the edge", 7).unwrap().next;
    let l = owed_launch(&back, "st-9", Some("ST-9")).unwrap();
    assert_eq!(
        (l.role.as_str(), l.base.as_str(), l.attempt),
        ("codeur", "c3", 7)
    );
    assert!(
        l.message.ends_with(
            "Pilot's note: fix the edge\n- review: agents.story.doc.show {kind: review}\n"
        )
    );
    assert_eq!(Some(l), next_launch(&back, "st-9", Some("ST-9")));
}

#[test]
fn prerequisite_rows() {
    let live = light_in_code();
    assert_eq!(prerequisite(None), Prereq::NotStarted);
    assert_eq!(prerequisite(Some(&live)), Prereq::Open);
    let fin = |e| live.finish(e, "pilot", 9);
    assert_eq!(prerequisite(Some(&fin(End::Ended))), Prereq::Finished);
    assert_eq!(
        prerequisite(Some(&fin(End::OutsideCycle))),
        Prereq::Finished
    );
    assert_eq!(prerequisite(Some(&fin(End::Abandoned))), Prereq::Abandoned);
}

#[test]
fn decision_check_rows() {
    let in_progress = Chantier::create(&builtin_full(), "system", 1);
    let to_validate = in_progress.submit("planner", "s-1", 2).unwrap().next;
    use DecisionCheck::*;
    // waiting for the pilot: the pointer must name an open item
    assert_eq!(decision_check(&to_validate, "", false), Missing);
    assert_eq!(decision_check(&to_validate, "", true), Missing);
    assert_eq!(decision_check(&to_validate, "ph-ab12", false), Missing);
    assert_eq!(decision_check(&to_validate, "ph-ab12", true), Ok);
    // in progress: no open decision expected
    assert_eq!(decision_check(&in_progress, "", false), Ok);
    assert_eq!(decision_check(&in_progress, "ph-ab12", false), Ok);
    assert_eq!(decision_check(&in_progress, "ph-ab12", true), Unexpected);
    // a final item is never flagged
    let ended = to_validate.finish(End::Ended, "pilot", 9);
    assert_eq!(decision_check(&ended, "", false), Ok);
    assert_eq!(decision_check(&ended, "ph-ab12", true), Ok);
}

fn rec(id: &str, attempt: Option<u32>, lifecycle: Lifecycle) -> HeldRec {
    HeldRec {
        id: id.into(),
        attempt,
        lifecycle,
    }
}

#[test]
fn resume_sessions_rows() {
    use Lifecycle::*;
    let ended = Ended(EndedAs::Stopped);
    // any Lost beats Live, whatever the attempt
    let rows = [rec("s-1", Some(5), Running), rec("s-7", Some(3), Lost)];
    assert_eq!(resume_sessions(&rows, 5), Held::Lost("s-7".into()));
    assert_eq!(
        resume_sessions(&[rec("s-7", Some(5), Lost)], 5),
        Held::Lost("s-7".into())
    );
    // a live record of the current attempt (reserved counts)
    assert_eq!(
        resume_sessions(&[rec("s-1", Some(5), Running)], 5),
        Held::Live
    );
    assert_eq!(
        resume_sessions(&[rec("s-1", Some(5), Reserved)], 5),
        Held::Live
    );
    assert_eq!(
        resume_sessions(
            &[rec("s-1", Some(5), ended), rec("s-2", Some(5), Running)],
            5
        ),
        Held::Live
    );
    // older attempts only, or a record with no attempt: free
    assert_eq!(
        resume_sessions(&[rec("s-1", Some(3), Running)], 5),
        Held::Free
    );
    assert_eq!(resume_sessions(&[rec("s-1", None, Running)], 5), Held::Free);
    // every record of the current attempt ended
    let all = [
        rec("s-1", Some(5), ended),
        rec("s-2", Some(5), Ended(EndedAs::NotFound)),
    ];
    assert_eq!(resume_sessions(&all, 5), Held::Free);
    assert_eq!(resume_sessions(&[], 5), Held::Free);
}
