//! ST-197 T-1: the task machine and the plan rules (RG-197-5, 6, 17; law TR-01, INV-04, REF-04).

use anvil_agents::chantier::{Chantier, Spec, State, builtin_full, builtin_light};
use anvil_agents::machine::owed_launch;
use anvil_agents::refusal::*;
use anvil_agents::work::{
    Moved, TaskInput, TaskMove,
    TaskStatus::{self, *},
    WorkTask, move_task, replan, skips_a_step, validate_plan,
};
use anvil_ctdd::rt::{case, examples, when};

const ALL: [TaskStatus; 4] = [Todo, InProgress, Done, Blocked];

/// The table of the story, cell by cell: `Some(true)` = a move, `None` = refused.
fn legal(from: TaskStatus, to: TaskStatus) -> bool {
    matches!(
        (from, to),
        (Todo, InProgress)
            | (Todo, Blocked)
            | (InProgress, Done)
            | (InProgress, Blocked)
            | (Blocked, InProgress)
            | (Done, InProgress)
    ) || from == to
}

fn refused_id(r: Result<Moved, anvil_agents::refusal::Refusal>) -> &'static str {
    match r {
        Ok(m) => panic!("expected a refusal, got {m:?}"),
        Err(e) => e.id,
    }
}

// CTDD: TR-01, RG-197-6
#[test]
fn every_cell_of_the_table_is_decided() {
    for from in ALL {
        for to in ALL {
            let mv = TaskMove { from, to };
            let r = move_task(mv, 500, 100);
            // TR-01: production moves the task exactly when the table does
            let same = r.is_ok() == legal(from, to);
            assert!(when("TR-01", case(&(mv, 500u64, 100u64)), same));
            if legal(from, to) {
                assert!(r.is_ok(), "{from:?} -> {to:?} must pass");
            } else {
                assert_eq!(
                    refused_id(r),
                    "task_transition_refused",
                    "{from:?} -> {to:?}"
                );
            }
        }
    }
}

// CTDD: TR-01, RG-197-6
#[test]
fn the_illegal_cells_are_exactly_these_six() {
    let refused: Vec<_> = ALL
        .iter()
        .flat_map(|&f| ALL.iter().map(move |&t| (f, t)))
        .filter(|&(f, t)| move_task(TaskMove { from: f, to: t }, 500, 100).is_err())
        .collect();
    assert_eq!(
        refused,
        vec![
            (Todo, Done),
            (InProgress, Todo),
            (Done, Todo),
            (Done, Blocked),
            (Blocked, Todo),
            (Blocked, Done)
        ]
    );
}

// CTDD: TR-01, RG-197-6
#[test]
fn done_goes_back_to_in_progress_and_keeps_started() {
    assert_eq!(
        move_task(
            TaskMove {
                from: Done,
                to: InProgress
            },
            900,
            100
        )
        .unwrap(),
        Moved {
            at: 900,
            started: 100
        }
    );
}

// CTDD: TR-01, RG-197-6
#[test]
fn a_same_state_move_is_a_note_update_that_advances_at() {
    assert_eq!(
        move_task(
            TaskMove {
                from: InProgress,
                to: InProgress
            },
            900,
            100
        )
        .unwrap(),
        Moved {
            at: 900,
            started: 100
        }
    );
    assert_eq!(
        move_task(
            TaskMove {
                from: Todo,
                to: Todo
            },
            900,
            0
        )
        .unwrap(),
        Moved {
            at: 900,
            started: 0
        }
    );
    assert_eq!(
        move_task(
            TaskMove {
                from: Blocked,
                to: Blocked
            },
            900,
            0
        )
        .unwrap(),
        Moved {
            at: 900,
            started: 0
        }
    );
}

// CTDD: INV-04, RG-197-6
#[test]
fn started_is_set_on_the_first_in_progress() {
    assert_eq!(
        move_task(
            TaskMove {
                from: Todo,
                to: InProgress
            },
            700,
            0
        )
        .unwrap(),
        Moved {
            at: 700,
            started: 700
        }
    );
    // blocked before it ever ran: the first move to in_progress still sets it
    assert_eq!(
        move_task(
            TaskMove {
                from: Blocked,
                to: InProgress
            },
            800,
            0
        )
        .unwrap(),
        Moved {
            at: 800,
            started: 800
        }
    );
}

// CTDD: INV-04, RG-197-6
#[test]
fn started_is_never_overwritten() {
    assert_eq!(
        move_task(
            TaskMove {
                from: Blocked,
                to: InProgress
            },
            800,
            123
        )
        .unwrap(),
        Moved {
            at: 800,
            started: 123
        }
    );
    assert_eq!(
        move_task(
            TaskMove {
                from: Todo,
                to: InProgress
            },
            800,
            123
        )
        .unwrap(),
        Moved {
            at: 800,
            started: 123
        }
    );
    assert_eq!(
        move_task(
            TaskMove {
                from: InProgress,
                to: Done
            },
            800,
            123
        )
        .unwrap(),
        Moved {
            at: 800,
            started: 123
        }
    );
}

// CTDD: INV-04
#[test]
fn a_task_in_progress_or_done_has_a_start_time_after_any_legal_move() {
    for from in ALL {
        for to in ALL {
            // inputs honouring the invariant on the way in
            let started = if matches!(from, InProgress | Done) {
                50
            } else {
                0
            };
            if let Ok(m) = move_task(TaskMove { from, to }, 77, started) {
                if matches!(to, InProgress | Done) {
                    assert!(m.started > 0, "{from:?} -> {to:?}");
                }
                assert_eq!(m.at, 77);
            }
        }
    }
    // the law's boundary values of `started`, taken as the time before the move
    for e in examples("INV-04") {
        let before: u64 = e.get("work_task.started").parse().unwrap();
        let mv = TaskMove {
            from: Blocked,
            to: InProgress,
        };
        let want = if before == 0 { 77 } else { before };
        assert_eq!(move_task(mv, 77, before).unwrap().started, want);
    }
    // (from, to, now, started before, started after)
    let rows = [
        (Todo, Todo, 77, 0, 0),
        (Todo, Blocked, 77, 0, 0),
        (Todo, InProgress, 77, 0, 77),
        (Todo, InProgress, 700, 0, 700),
        (Blocked, InProgress, 800, 0, 800),
        (Blocked, InProgress, 800, 123, 123),
        (Blocked, Blocked, 900, 50, 50),
        (InProgress, InProgress, 900, 50, 50),
        (InProgress, Done, 800, 123, 123),
        (InProgress, Blocked, 800, 123, 123),
        (Done, Done, 900, 50, 50),
        (Done, InProgress, 900, 100, 100),
    ];
    for (from, to, now, before, after) in rows {
        let mv = TaskMove { from, to };
        let m = move_task(mv, now, before).unwrap();
        assert_eq!(m.started, after, "{from:?} -> {to:?}");
        assert!(when(
            "INV-04",
            case(&(mv, now, before)),
            !matches!(to, InProgress | Done) || m.started > 0
        ));
    }
}

// CTDD: REF-04
#[test]
fn todo_to_done_is_refused_and_names_the_id() {
    let mv = TaskMove {
        from: Todo,
        to: Done,
    };
    // the refusal depends on neither the clock nor the start time
    for now in [0u64, 1, 500, 900, u64::MAX] {
        for started in [0u64, 1, 500] {
            assert!(when("REF-04", case(&mv), skips_a_step(mv)));
            assert_eq!(
                refused_id(move_task(mv, now, started)),
                "task_transition_refused",
                "{now} {started}"
            );
        }
    }
    assert_eq!(TASK_TRANSITION_REFUSED, "task_transition_refused");
}

// CTDD: REF-04
#[test]
fn only_todo_to_done_skips_a_step() {
    for from in ALL {
        for to in ALL {
            assert_eq!(
                skips_a_step(TaskMove { from, to }),
                (from, to) == (Todo, Done),
                "{from:?} -> {to:?}"
            );
        }
    }
}

// CTDD: REF-04, RG-197-6
#[test]
fn status_words_are_the_four_and_nothing_else() {
    for (w, s) in [
        ("todo", Todo),
        ("in_progress", InProgress),
        ("done", Done),
        ("blocked", Blocked),
    ] {
        assert_eq!(TaskStatus::parse(w), Some(s));
        assert_eq!(s.word(), w);
    }
    for bad in ["", "Todo", "removed", "in-progress", "finished"] {
        assert_eq!(TaskStatus::parse(bad), None, "{bad:?}");
    }
}

// CTDD: TR-01, RG-197-6
#[test]
fn removed_is_no_status_word_and_no_move_target() {
    assert_eq!(TaskStatus::parse("removed"), None);
    for from in ALL {
        assert_eq!(
            refused_id(move_task(TaskMove { from, to: Removed }, 500, 100)),
            "task_transition_refused",
            "{from:?}"
        );
    }
}

#[test]
fn refusal_ids_are_literal() {
    assert_eq!(TASK_TRANSITION_REFUSED, "task_transition_refused");
    assert_eq!(TASK_UNKNOWN, "task_unknown");
    assert_eq!(TASK_INVALID, "task_invalid");
    assert_eq!(PLAN_INVALID, "plan_invalid");
    assert_eq!(TASK_PHASE_REFUSED, "task_phase_refused");
}

fn input(id: &str, note: &str) -> TaskInput {
    TaskInput {
        id: id.into(),
        note: note.into(),
        pr: None,
    }
}

fn tasks(n: usize) -> Vec<TaskInput> {
    (1..=n).map(|i| input(&format!("T-{i}"), "x")).collect()
}

fn plan_err(t: &[TaskInput], e: &str, d: &str, w: &str) -> &'static str {
    validate_plan(t, e, d, w).expect_err("refused").id
}

// CTDD: RG-197-5
#[test]
fn a_valid_plan_passes() {
    assert!(validate_plan(&tasks(3), "S", "one PR", "none").is_ok());
    assert!(validate_plan(&[input("T-0", ""), input("T-10", "a")], "", "", "").is_ok());
}

// CTDD: RG-197-5
#[test]
fn the_task_count_is_one_to_sixty() {
    assert!(validate_plan(&tasks(1), "", "", "").is_ok());
    assert!(validate_plan(&tasks(60), "", "", "").is_ok());
    assert_eq!(plan_err(&tasks(61), "", "", ""), "task_invalid");
    assert_eq!(plan_err(&[], "", "", ""), "task_invalid");
}

// CTDD: RG-197-5
#[test]
fn a_task_id_is_t_dash_digits() {
    for bad in [
        "", "T-", "T-a", "t-1", "T1", "T-1a", " T-1", "T--1", "T-1\n", "T-١",
    ] {
        assert_eq!(
            plan_err(&[input(bad, "x")], "", "", ""),
            "task_invalid",
            "{bad:?}"
        );
    }
}

// CTDD: RG-197-5
#[test]
fn task_ids_are_unique() {
    let dup = [input("T-1", "a"), input("T-2", "b"), input("T-1", "c")];
    assert_eq!(plan_err(&dup, "", "", ""), "task_invalid");
}

// CTDD: RG-197-5
#[test]
fn a_note_is_cut_refused_past_200_characters() {
    assert!(validate_plan(&[input("T-1", &"a".repeat(200))], "", "", "").is_ok());
    assert_eq!(
        plan_err(&[input("T-1", &"a".repeat(201))], "", "", ""),
        "task_invalid"
    );
    // characters, not bytes
    assert!(validate_plan(&[input("T-1", &"é".repeat(200))], "", "", "").is_ok());
    assert_eq!(
        plan_err(&[input("T-1", &"é".repeat(201))], "", "", ""),
        "task_invalid"
    );
}

// CTDD: RG-197-5
#[test]
fn effort_delivery_and_watch_are_at_most_200_characters() {
    let ok = "a".repeat(200);
    let long = "a".repeat(201);
    assert!(validate_plan(&tasks(1), &ok, &ok, &ok).is_ok());
    assert_eq!(plan_err(&tasks(1), &long, "", ""), "plan_invalid");
    assert_eq!(plan_err(&tasks(1), "", &long, ""), "plan_invalid");
    assert_eq!(plan_err(&tasks(1), "", "", &long), "plan_invalid");
}

fn wt(id: &str, status: TaskStatus, note: &str, at: u64, started: u64) -> WorkTask {
    WorkTask {
        id: id.into(),
        status,
        note: note.into(),
        at,
        started,
        pr: None,
    }
}

// CTDD: TR-01, RG-197-5
#[test]
fn a_replan_keeps_status_started_and_at_of_a_kept_id() {
    let old = [
        wt("T-1", Done, "old one", 300, 100),
        wt("T-2", InProgress, "old two", 400, 200),
        wt("T-3", Blocked, "old three", 500, 0),
    ];
    let new = [
        TaskInput {
            id: "T-1".into(),
            note: "new one".into(),
            pr: Some(2),
        },
        input("T-2", "new two"),
        input("T-3", "new three"),
    ];
    let got = replan(&old, &new, 9000);
    assert_eq!(
        got,
        vec![
            WorkTask {
                id: "T-1".into(),
                status: Done,
                note: "new one".into(),
                at: 300,
                started: 100,
                pr: Some(2)
            },
            wt("T-2", InProgress, "new two", 400, 200),
            wt("T-3", Blocked, "new three", 500, 0),
        ]
    );
}

// CTDD: TR-01, RG-197-5
#[test]
fn a_replan_removes_an_absent_id_from_any_state_and_adds_new_ones_as_todo() {
    let old = [
        wt("T-1", Todo, "a", 1, 0),
        wt("T-2", InProgress, "b", 2, 2),
        wt("T-3", Done, "c", 3, 3),
        wt("T-4", Blocked, "d", 4, 0),
    ];
    let got = replan(&old, &[input("T-9", "fresh"), input("T-3", "c")], 9000);
    assert_eq!(
        got,
        vec![
            wt("T-9", Todo, "fresh", 9000, 0),
            wt("T-3", Done, "c", 3, 3)
        ]
    );
}

// CTDD: TR-01, RG-197-5
#[test]
fn a_replan_to_the_same_list_changes_nothing_but_notes() {
    let old = [wt("T-1", Done, "same", 300, 100)];
    assert_eq!(replan(&old, &[input("T-1", "same")], 9000), old.to_vec());
}

mod props {
    use super::*;
    use proptest::prelude::*;

    fn status() -> impl Strategy<Value = TaskStatus> {
        prop::sample::select(ALL.to_vec())
    }

    proptest! {
        // CTDD: INV-04
        #[test]
        fn a_legal_move_keeps_the_invariant(from in status(), to in status(), now in 1u64..1_000_000, s in 1u64..1_000_000) {
            let started = if matches!(from, InProgress | Done) { s } else { 0 };
            if let Ok(m) = move_task(TaskMove { from, to }, now, started) {
                if matches!(to, InProgress | Done) {
                    prop_assert!(m.started > 0);
                }
                if started > 0 {
                    prop_assert_eq!(m.started, started);
                }
                prop_assert_eq!(m.at, now);
            }
        }
    }
}

// ---- ST-197 T-2: the launch message names the store actions (RG-197-16) ----

/// The message owed by a full cycle at `phase` in progress, for work item `name`.
fn launch_message(cycle: &[Spec], phase: &str, name: &str, story: Option<&str>) -> String {
    let mut c = Chantier::create(cycle, "system", 1);
    while c.phases[c.current().unwrap()].name != phase {
        let role = c.phases[c.current().unwrap()].roles[0].clone();
        c = c.submit_with(&role, "s", "c", &[], 2).unwrap().next;
        c = c.decide("validate", 3).unwrap().next;
    }
    owed_launch(&c, name, story).expect("a launch").message
}

const HEAD: &str = "Files to read:\n\
    - AGENTS.md, section \"Agents and tokens\"\n";

/// The literal message of a launch of `st-9` in round 1: the head, then `rest`.
fn want(phase: &str, role: &str, rest: &str) -> String {
    format!("Work item st-9, phase {phase}, round 1, role {role}.\n{HEAD}{rest}")
}

fn full(phase: &str) -> String {
    launch_message(&builtin_full(), phase, "st-9", Some("ST-9"))
}

// CTDD: RG-197-25
#[test]
fn the_sheet_message_submits_the_sheet_then_tells_the_planner_to_record_the_tasks() {
    let rest = "Documents (Anvil store):\n\
        - submit: agents.story.doc.submit {kind: sheet}\n\
        Record the tasks with agents.story.plan.set.\n";
    assert_eq!(full("sheet"), want("sheet", "planner", rest));
}

// CTDD: RG-197-25
#[test]
fn the_da_message_reads_the_sheet_and_submits_da() {
    let rest = "Documents (Anvil store):\n\
        - read: agents.story.doc.show {story: st-9, kind: sheet}\n\
        - submit: agents.story.doc.submit {kind: da}\n";
    assert_eq!(full("da"), want("da", "devil-advocate", rest));
}

// CTDD: RG-197-25
#[test]
fn the_skeleton_message_reads_sheet_and_da_and_moves_the_tasks() {
    let rest = "Documents (Anvil store):\n\
        - read: agents.story.doc.show {story: st-9, kind: sheet}\n\
        - read: agents.story.doc.show {story: st-9, kind: da}\n\
        Move your tasks with agents.story.task.set.\n";
    assert_eq!(full("skeleton"), want("skeleton", "skeleton", rest));
}

// CTDD: RG-197-25
#[test]
fn the_code_message_names_the_skeleton_files_reads_sheet_and_da_and_submits_nothing() {
    let rest = "- the skeleton files committed by the skeleton phase\n\
        Documents (Anvil store):\n\
        - read: agents.story.doc.show {story: st-9, kind: sheet}\n\
        - read: agents.story.doc.show {story: st-9, kind: da}\n\
        Move your tasks with agents.story.task.set.\n";
    assert_eq!(full("code"), want("code", "codeur", rest));
}

// CTDD: RG-197-25
#[test]
fn the_review_message_reads_sheet_and_da_and_submits_review() {
    let rest = "Documents (Anvil store):\n\
        - read: agents.story.doc.show {story: st-9, kind: sheet}\n\
        - read: agents.story.doc.show {story: st-9, kind: da}\n\
        - submit: agents.story.doc.submit {kind: review}\n";
    assert_eq!(full("review"), want("review", "reviewer", rest));
}

// CTDD: RG-197-25
#[test]
fn a_light_cycle_has_no_da_to_read() {
    let light = |phase| launch_message(&builtin_light(), phase, "st-9", Some("ST-9"));
    let rest = "Documents (Anvil store):\n\
        - read: agents.story.doc.show {story: st-9, kind: sheet}\n\
        Move your tasks with agents.story.task.set.\n";
    assert_eq!(light("code"), want("code", "codeur", rest));
    let rest = "Documents (Anvil store):\n\
        - read: agents.story.doc.show {story: st-9, kind: sheet}\n\
        - submit: agents.story.doc.submit {kind: review}\n";
    assert_eq!(light("review"), want("review", "reviewer", rest));
}

// CTDD: RG-197-25
#[test]
fn a_fix_round_reads_the_review_and_carries_the_pilots_note() {
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    for (role, by) in [
        ("planner", "s-1"),
        ("devil-advocate", "s-2"),
        ("skeleton", "s-3"),
        ("codeur", "s-4"),
    ] {
        c = c.submit_with(role, by, "c", &[], 2).unwrap().next;
        c = c.decide("validate", 3).unwrap().next;
    }
    c = c.submit_with("reviewer", "s-5", "c", &[], 4).unwrap().next;
    let back = c.decide_with("back-code", "fix the edge", 5).unwrap().next;
    let got = owed_launch(&back, "st-9", Some("ST-9")).expect("a launch");
    assert_eq!(
        got.message,
        format!(
            "Work item st-9, phase code, round 2, role codeur.\n{HEAD}\
             - the skeleton files committed by the skeleton phase\n\
             Documents (Anvil store):\n\
             - read: agents.story.doc.show {{story: st-9, kind: sheet}}\n\
             - read: agents.story.doc.show {{story: st-9, kind: da}}\n\
             - read: agents.story.doc.show {{story: st-9, kind: review}}\n\
             Move your tasks with agents.story.task.set.\n\
             Pilot's note: fix the edge\n"
        )
    );
}

// CTDD: RG-197-25
#[test]
fn another_role_or_a_work_item_with_no_story_is_told_neither() {
    let writer = [Spec::new("sheet", &["story-writer"], true)];
    let got = launch_message(&writer, "sheet", "st-9", Some("ST-9"));
    let rest = "Documents (Anvil store):\n\
        - submit: agents.story.doc.submit {kind: sheet}\n";
    assert_eq!(got, want("sheet", "story-writer", rest));
    let got = launch_message(&builtin_full(), "code", "x", None);
    assert_eq!(
        got,
        "Work item x, phase code, round 1, role codeur.\n\
         Files to read:\n- AGENTS.md, section \"Agents and tokens\"\n"
    );
}

// CTDD: RG-197-25: a phase done again reads what was handed over, never a document that is not there
#[test]
fn a_phase_done_again_reads_the_documents_handed_over_so_far() {
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    c = c.submit_with("planner", "s-1", "c", &[], 2).unwrap().next;
    let said = |c: &Chantier| owed_launch(c, "st-9", Some("ST-9")).unwrap().message;
    let resumed = c.decide_with("resume", "split T-2", 3).unwrap().next;
    let rest = "Documents (Anvil store):\n\
        - read: agents.story.doc.show {story: st-9, kind: sheet}\n\
        - submit: agents.story.doc.submit {kind: sheet}\n\
        Record the tasks with agents.story.plan.set.\n\
        Pilot's note: split T-2\n";
    assert_eq!(
        said(&resumed),
        want("sheet", "planner", rest).replace("round 1", "round 2")
    );
    c = c.decide("validate", 3).unwrap().next;
    c = c
        .submit_with("devil-advocate", "s-2", "c", &[], 4)
        .unwrap()
        .next;
    let back = c.decide_with("back-sheet", "", 5).unwrap().next;
    let rest = "Documents (Anvil store):\n\
        - read: agents.story.doc.show {story: st-9, kind: sheet}\n\
        - read: agents.story.doc.show {story: st-9, kind: da}\n\
        - submit: agents.story.doc.submit {kind: sheet}\n\
        Record the tasks with agents.story.plan.set.\n";
    assert_eq!(
        said(&back),
        want("sheet", "planner", rest).replace("round 1", "round 2")
    );
}

// CTDD: RG-197-25: the devil's advocate document of a dropped phase is not read
#[test]
fn a_cycle_made_light_no_longer_reads_da() {
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    for role in ["planner", "devil-advocate"] {
        c = c.submit_with(role, "s", "c", &[], 2).unwrap().next;
        c = c.decide("validate", 3).unwrap().next;
    }
    c.phases
        .retain(|p| !matches!(p.name.as_str(), "da" | "skeleton"));
    c.phases[1].state = State::InProgress;
    let said = owed_launch(&c, "st-9", Some("ST-9")).unwrap().message;
    let rest = "Documents (Anvil store):\n\
        - read: agents.story.doc.show {story: st-9, kind: sheet}\n\
        Move your tasks with agents.story.task.set.\n";
    assert_eq!(said, want("code", "codeur", rest));
}
