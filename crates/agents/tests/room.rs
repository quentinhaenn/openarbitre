//! ST-2541 T-1, T-2, T-3, T-4, T-5, T-6: the red tests of the pure room rules (RG-254-20..25).
//! Red until the coder writes the rules; each test is tagged `// CTDD: RG-254-<n>` directly
//! above `#[test]`. The facts are given, never the real machine.

use anvil_agents::chantier::{Chantier, Spec};
use anvil_agents::delegation::{After, Class, Continued, after_run};
use anvil_agents::provider::RunEnd;
use anvil_agents::reconcile::{
    Caller, Class as RClass, DecisionCheck, Facts, ItemFacts, class_of, plan_reconcile,
};
use anvil_agents::room::*;

/// The facts of a machine with room to spare.
fn roomy() -> MachineFacts {
    MachineFacts {
        total_memory_gb: Some(16),
        disk_free_gb: Some(100),
        load_per_core: Some(0.5),
        pressure: Some(Pressure::Normal),
    }
}

/// The limits of a pilot who set nothing: the defaults.
fn defaults() -> MachineLimits {
    MachineLimits::default()
}

// ---- RG-254-20: the facts and the pilot's limits ----

// CTDD: RG-254-20
#[test]
fn the_limits_read_the_pilot_setting_with_their_defaults() {
    let d = defaults();
    assert_eq!(d.memory_share_pct, 50);
    assert_eq!(d.session_memory_gb, 4);
    assert_eq!(d.disk_free_floor_gb, 20);
    assert_eq!(d.load_per_core_max, 1.5);
    assert_eq!(d.pressure_max, Pressure::High);
    // red against the stub: the stored values are ignored
    let set = MachineLimits::from_texts(
        Some("25"),
        Some("8"),
        Some("10"),
        Some("0.5"),
        Some("critical"),
    );
    assert_eq!(set.memory_share_pct, 25);
    assert_eq!(set.session_memory_gb, 8);
    assert_eq!(set.disk_free_floor_gb, 10);
    assert_eq!(set.load_per_core_max, 0.5);
    assert_eq!(set.pressure_max, Pressure::Critical);
    // an absent or invalid value reads as the default
    for bad in [None, Some(""), Some("x"), Some("-1")] {
        let l = MachineLimits::from_texts(bad, bad, bad, bad, bad);
        assert_eq!(l, defaults(), "{bad:?}");
    }
    let l = MachineLimits::from_texts(Some("0"), Some("4"), Some("20"), Some("1.5"), Some("high"));
    assert_eq!(l.memory_share_pct, 50, "a share of 0 is invalid");
}

// Plumbing, green against the stub: the levels and their words (RG-254-20).
#[test]
fn the_pressure_levels_are_ordered_and_read_their_words() {
    assert!(Pressure::Normal < Pressure::High);
    assert!(Pressure::High < Pressure::Critical);
    assert_eq!(Pressure::parse("normal"), Some(Pressure::Normal));
    assert_eq!(Pressure::parse("high"), Some(Pressure::High));
    assert_eq!(Pressure::parse("critical"), Some(Pressure::Critical));
    assert_eq!(Pressure::parse("low"), None);
    assert_eq!(Pressure::Critical.as_str(), "critical");
}

// CTDD: RG-254-20
#[test]
fn the_pressure_of_macos_reads_its_three_levels_and_nothing_else() {
    // kern.memorystatus_vm_pressure_level: 1 normal, 2 warning, 4 critical
    assert_eq!(Pressure::of_macos(1), Some(Pressure::Normal));
    assert_eq!(Pressure::of_macos(2), Some(Pressure::High));
    assert_eq!(Pressure::of_macos(4), Some(Pressure::Critical));
    // kern.memorystatus_level is a percentage: read by mistake, it must block nothing
    for other in [0, 3, 64, 100, -1] {
        assert_eq!(Pressure::of_macos(other), None, "{other}");
    }
}

// ---- RG-254-21: no room, no start ----

// CTDD: RG-254-21
#[test]
fn a_start_fits_while_every_fact_is_within_its_limit() {
    // green against the stub: everything fits
    assert_eq!(fits(&roomy(), &defaults(), 0, true), Ok(()));
    assert_eq!(fits(&roomy(), &defaults(), 1, true), Ok(()));
    // red against the stub: the memory of the running sessions plus one more crosses the share
    // 16 GB total, 50 % share = 8 GB, sessions of 4 GB: two running plus one more does not fit
    assert_eq!(fits(&roomy(), &defaults(), 2, true), Err(Reason::Memory));
    assert_eq!(
        fits(&roomy(), &defaults(), 1, true),
        Ok(()),
        "two in total fit"
    );
    assert_eq!(fits(&roomy(), &defaults(), 2, false), Ok(()), "no one more");
}

// CTDD: RG-254-21
#[test]
fn the_first_failing_check_wins_in_the_order_memory_disk_processor_pressure() {
    let mut f = roomy();
    // disk under the floor
    f.disk_free_gb = Some(19);
    assert_eq!(fits(&f, &defaults(), 0, true), Err(Reason::Disk));
    f.disk_free_gb = Some(20);
    assert_eq!(fits(&f, &defaults(), 0, true), Ok(()), "at the floor fits");
    // load over the ceiling
    f.load_per_core = Some(1.6);
    assert_eq!(fits(&f, &defaults(), 0, true), Err(Reason::Processor));
    f.load_per_core = Some(1.5);
    assert_eq!(
        fits(&f, &defaults(), 0, true),
        Ok(()),
        "at the ceiling fits"
    );
    // pressure over the max
    f.pressure = Some(Pressure::Critical);
    assert_eq!(fits(&f, &defaults(), 0, true), Err(Reason::Pressure));
    f.pressure = Some(Pressure::High);
    assert_eq!(fits(&f, &defaults(), 0, true), Ok(()), "at the max fits");
    // memory first: all four failing reads memory
    let mut all = roomy();
    all.total_memory_gb = Some(4);
    all.disk_free_gb = Some(0);
    all.load_per_core = Some(9.0);
    all.pressure = Some(Pressure::Critical);
    assert_eq!(fits(&all, &defaults(), 1, true), Err(Reason::Memory));
}

// CTDD: RG-254-21
#[test]
fn the_first_session_is_never_refused_for_memory() {
    // 4 GB of 7 is above the half: a small machine still runs one session, never two
    let mut small = roomy();
    small.total_memory_gb = Some(7);
    assert_eq!(fits(&small, &defaults(), 0, true), Ok(()));
    assert_eq!(fits(&small, &defaults(), 1, true), Err(Reason::Memory));
    // the other facts still bind it
    small.disk_free_gb = Some(19);
    assert_eq!(fits(&small, &defaults(), 0, true), Err(Reason::Disk));
}

// CTDD: RG-254-21
#[test]
fn a_fact_unknown_passes_its_check_and_blocks_nothing() {
    let unknown = MachineFacts::default();
    assert_eq!(fits(&unknown, &defaults(), 100, true), Ok(()));
    // one unknown fact passes its own check, the others still bind
    let mut f = roomy();
    f.total_memory_gb = None;
    assert_eq!(fits(&f, &defaults(), 100, true), Ok(()), "memory unknown");
    f.disk_free_gb = Some(0);
    assert_eq!(fits(&f, &defaults(), 0, true), Err(Reason::Disk));
}

// CTDD: RG-254-21
#[test]
fn machine_full_is_a_transient_refusal_so_the_tick_retries() {
    // da A6: the condition is transient — room frees up — so the report row reads right and
    // the owed launch is retried; red against the closed table, which reads it terminal.
    assert_eq!(class_of(MACHINE_FULL), RClass::Transient);
}

// ---- RG-254-22: the hold word and its reason ----

// CTDD: RG-254-22
#[test]
fn an_item_waiting_for_a_start_holds_machine_with_the_reason() {
    // red against the stub: no item is ever held
    assert_eq!(
        machine_hold(true, Err(Reason::Memory)),
        Some(("machine", Reason::Memory))
    );
    assert_eq!(
        machine_hold(true, Err(Reason::Pressure)),
        Some(("machine", Reason::Pressure))
    );
    // not waiting: no hold, whatever the verdict
    assert_eq!(machine_hold(false, Err(Reason::Disk)), None);
    // room: no hold
    assert_eq!(machine_hold(true, Ok(())), None);
}

// CTDD: RG-254-22
#[test]
fn the_machine_row_of_after_run_sits_after_the_budget_and_before_the_question() {
    let row = |budget_spent: bool, question_waiting: bool, machine: Option<Reason>| {
        after_run(
            RunEnd::Finished,
            Continued::default(),
            false,
            false,
            budget_spent,
            question_waiting,
            Class::Unknown,
            machine,
        )
    };
    // red against the stub: the verdict is ignored
    assert_eq!(
        row(false, false, Some(Reason::Memory)),
        After::Hold("machine")
    );
    // the budget precedes the machine
    assert_eq!(
        row(true, false, Some(Reason::Memory)),
        After::Hold("budget")
    );
    // the machine precedes the question
    assert_eq!(row(false, true, Some(Reason::Disk)), After::Hold("machine"));
    // no room fact: as today
    assert_eq!(row(false, true, None), After::Hold("question"));
    assert_eq!(row(false, false, None), After::Continue);
}

// ---- RG-254-23: nobody starves ----

// CTDD: RG-254-23
#[test]
fn the_wait_order_is_longest_waiting_first_whatever_the_name() {
    use std::cmp::Ordering::*;
    // red against the stub: the name order, whatever the wait — the longer wait (the smaller
    // owed_since) sorts first, whatever the name
    assert_eq!(by_wait(("b", Some(100)), ("a", Some(200))), Less);
    assert_eq!(by_wait(("a", Some(200)), ("b", Some(100))), Greater);
    // ties by key
    assert_eq!(by_wait(("b", Some(100)), ("a", Some(100))), Greater);
    assert_eq!(by_wait(("a", Some(100)), ("b", Some(100))), Less);
    // absent sorts last
    assert_eq!(by_wait(("a", None), ("z", Some(1))), Greater);
    assert_eq!(by_wait(("z", Some(1)), ("a", None)), Less);
    assert_eq!(by_wait(("b", None), ("a", None)), Greater);
}

fn item(key: &str, owed_since: Option<u64>) -> ItemFacts {
    ItemFacts {
        key: key.into(),
        name: key.into(),
        owed: Some(1),
        owed_since,
        refused: None,
        decision_ok: DecisionCheck::Ok,
        merged: None,
    }
}

fn facts(items: Vec<ItemFacts>) -> Facts {
    Facts {
        now: 70_000,
        caller: Caller::System,
        read_ok: true,
        items,
        sessions: Vec::new(),
    }
}

// CTDD: RG-254-23
#[test]
fn the_plan_launches_in_wait_order_not_name_order() {
    // through the production path: plan_reconcile emits the Launch actions
    let f = facts(vec![
        item("a", Some(200)),
        item("b", Some(100)),
        item("c", None),
    ]);
    let plan = plan_reconcile(&f);
    let launches: Vec<&str> = plan
        .iter()
        .filter_map(|a| match a {
            anvil_agents::reconcile::Action::Launch { chantier, .. } => Some(chantier.as_str()),
            _ => None,
        })
        .collect();
    // red against the stub: the name order a, b, c
    assert_eq!(
        launches,
        vec!["b", "a", "c"],
        "longest-waiting first, absent last"
    );
}

// CTDD: RG-254-23
#[test]
fn owed_since_reads_the_entry_that_started_the_current_attempt() {
    // da A1: the `at` of the last created/validated/resumed/reopened/amended entry — the same
    // table Chantier::attempt reads; bound.rs pins the attempt as that entry's position in the
    // history. Built through the production paths so the expectations cannot drift from
    // bound.rs; red against the stub, which reads none.
    let specs = [
        Spec::new("sheet", &["planner"], true),
        Spec::new("code", &["codeur"], true),
    ];
    let c = Chantier::create(&specs, "pilot", 1000);
    assert_eq!(c.attempt(), 1);
    assert_eq!(
        owed_since(&c),
        Some(1000),
        "the created entry starts attempt 1"
    );
    // a submitted entry starts no attempt
    let c = c.submit("planner", "s-1", 2000).unwrap().next;
    assert_eq!(c.attempt(), 1, "a submit starts no attempt (bound.rs)");
    assert_eq!(owed_since(&c), Some(1000));
    // a validated entry starts the next attempt: [created, submitted, validated] reads
    // attempt 3, the position of the validated entry (bound.rs)
    let c = c.decide("validate", 3000).unwrap().next;
    assert_eq!(c.attempt(), 3);
    assert_eq!(
        owed_since(&c),
        Some(3000),
        "the validated entry starts the code attempt"
    );
    // no current phase: none
    let done = Chantier::create(&[Spec::new("sheet", &["planner"], true)], "pilot", 1000)
        .submit("planner", "s-1", 2000)
        .unwrap()
        .next
        .decide("validate", 3000)
        .unwrap()
        .next;
    assert_eq!(done.attempt(), 0, "no phase is current (bound.rs)");
    assert_eq!(owed_since(&done), None);
}

// ---- RG-254-24: the disk is given back ----

fn freed(copy: &str) -> FreedFacts {
    FreedFacts {
        copy: copy.into(),
        handed_over: true,
        run_ended_stopped: false,
        in_use: false,
        target_ignored: true,
    }
}

// CTDD: RG-254-24
#[test]
fn a_copy_is_a_candidate_only_when_every_fact_allows_it() {
    // red against the stub: no copy is ever a candidate
    assert_eq!(
        freed_candidates(&[freed("/c/one")]),
        vec!["/c/one".to_string()]
    );
    // the run ended and it is stopped: the other branch of the disjunction
    let mut f = freed("/c/two");
    f.handed_over = false;
    f.run_ended_stopped = true;
    assert_eq!(freed_candidates(&[f]), vec!["/c/two".to_string()]);
    // neither: no candidate
    let mut f = freed("/c/three");
    f.handed_over = false;
    assert_eq!(freed_candidates(&[f]), Vec::<String>::new());
    // each fact forbids alone
    for (name, bad) in [
        (
            "in use",
            FreedFacts {
                in_use: true,
                ..freed("/c/x")
            },
        ),
        (
            "not ignored",
            FreedFacts {
                target_ignored: false,
                ..freed("/c/x")
            },
        ),
    ] {
        assert_eq!(freed_candidates(&[bad]), Vec::<String>::new(), "{name}");
    }
}

// ---- RG-254-25: agents.machine.show ----

// CTDD: RG-254-25
#[test]
fn the_show_aggregation_serves_the_verdict_and_each_held_item() {
    let waiting = vec!["st-1".to_string(), "st-2".to_string()];
    // red against the stub: everything fits and no item is held
    let view = shown(roomy(), defaults(), 0, &waiting);
    assert_eq!(view.verdict, Ok(()));
    assert_eq!(view.held, Vec::new());
    // no room: the verdict names the reason and each waiting item is held with it
    let mut full = roomy();
    full.total_memory_gb = Some(4);
    let view = shown(full, defaults(), 1, &waiting);
    assert_eq!(view.verdict, Err(Reason::Memory));
    assert_eq!(
        view.held,
        vec![
            HeldWait {
                item: "st-1".into(),
                reason: Reason::Memory
            },
            HeldWait {
                item: "st-2".into(),
                reason: Reason::Memory
            },
        ]
    );
    // the facts and the limits are served as given
    assert_eq!(view.facts, full);
    assert_eq!(view.limits, defaults());
}
