//! ST-38b T-2, T-3, T-5, T-6 at rule level: the resume checks, the push text, the delivery plan,
//! the adapter's resume and the simulator (matrix rows 21, 23, 31, 41 to 44, 54, 56, 57).

use arbitre_agents::adapters::claude_code::{parse_resumed, resume_args};
use arbitre_agents::launcher::{
    Capability, LaunchError, LaunchSpec, Launcher, Mode, Resumed, SimLauncher,
};
use arbitre_agents::session::State;
use arbitre_agents::wake::*;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn id<T>(r: Result<T, arbitre_agents::session::Refused>) -> &'static str {
    r.err().map_or("ok", |e| e.id)
}

#[test]
fn only_a_stopped_or_lost_session_with_a_reference_is_resumed_when_the_tool_can() {
    let caps = [Capability::Resume];
    for (s, want) in [
        (State::Stopped, "ok"),
        (State::NotFound, "ok"),
        (State::Active, "session_running"),
        (State::Inactive, "session_running"),
        (State::WaitingPermission, "session_running"),
        (State::Unknown, "session_running"),
    ] {
        assert_eq!(id(check_resume(s, true, &caps)), want, "{s:?}");
    }
    assert_eq!(
        id(check_resume(State::Stopped, false, &caps)),
        "session_no_reference"
    );
    assert_eq!(
        id(check_resume(State::Stopped, true, &[])),
        "launcher_cannot_resume"
    );
    // first failure wins: no capability beats a running state
    assert_eq!(
        id(check_resume(State::Active, false, &[])),
        "launcher_cannot_resume"
    );
    let e = check_resume(State::Inactive, true, &caps).unwrap_err();
    assert_eq!(
        e.message,
        "the session is inactive: stop it first with agents.session.stop"
    );
    let e = check_resume(State::Unknown, true, &caps).unwrap_err();
    assert!(e.message.contains("not known"), "{}", e.message);
}

#[test]
fn a_text_is_one_to_a_thousand_characters_cleaned_and_a_prompt_never_starts_with_a_dash() {
    assert_eq!(clean_text("a", "text_invalid", false).unwrap(), "a");
    assert_eq!(
        clean_text(&"a".repeat(1000), "text_invalid", false)
            .unwrap()
            .len(),
        1000
    );
    assert_eq!(
        id(clean_text(&"a".repeat(1001), "text_invalid", false)),
        "text_invalid"
    );
    assert_eq!(id(clean_text("", "text_invalid", false)), "text_invalid");
    assert_eq!(
        id(clean_text("\u{7}\u{1b}[31m", "text_invalid", false)),
        "text_invalid"
    );
    assert_eq!(clean_text("a\u{7}b", "text_invalid", false).unwrap(), "ab");
    assert_eq!(
        id(clean_text("--x", "prompt_invalid", true)),
        "prompt_invalid"
    );
    assert_eq!(clean_text("--x", "text_invalid", false).unwrap(), "--x");
    // the dash is judged after the control characters are removed
    assert_eq!(
        id(clean_text("\u{7}-x", "prompt_invalid", true)),
        "prompt_invalid"
    );
}

#[test]
fn the_four_texts_are_literal_one_line_and_end_with_the_key() {
    let key = "push-0123456789abcdef";
    let go = PushKind::Authorized {
        gesture: "g-1",
        next: "go given; run it with agents gesture run --gesture <id>",
    };
    assert_eq!(
        push_text(&go, key),
        "OpenArbitre: the pilot gave the go on gesture g-1. go given; run it with agents gesture run --gesture <id> [push-0123456789abcdef]"
    );
    let chose = PushKind::Answered {
        gesture: "g-2",
        option: "b",
        label: "production",
    };
    assert_eq!(
        push_text(&chose, key),
        "OpenArbitre: the pilot chose option b (production) on gesture g-2. [push-0123456789abcdef]"
    );
    let back = PushKind::SentBack {
        gesture: "g-3",
        note: "redo it",
    };
    assert_eq!(
        push_text(&back, key),
        "OpenArbitre: the pilot sent gesture g-3 back: redo it. [push-0123456789abcdef]"
    );
    let msg = PushKind::Pilot { text: "hello" };
    assert_eq!(
        push_text(&msg, key),
        "OpenArbitre: message from the pilot: hello [push-0123456789abcdef]"
    );
    assert_eq!(
        [go.word(), chose.word(), back.word(), msg.word()],
        ["authorized", "answered", "sent_back", "pilot"]
    );
}

#[test]
fn a_note_is_cut_at_five_hundred_and_the_whole_text_at_a_thousand_with_the_key_kept() {
    let key = "push-0123456789abcdef";
    let note = "Z".repeat(600);
    let t = push_text(
        &PushKind::SentBack {
            gesture: "g",
            note: &note,
        },
        key,
    );
    assert_eq!(t.matches('Z').count(), 500, "{t}");
    let long = "m".repeat(1000);
    let t = push_text(&PushKind::Pilot { text: &long }, key);
    assert_eq!(t.chars().count(), 1000);
    assert!(t.starts_with("OpenArbitre: message from the pilot: m"));
    assert!(t.ends_with(" [push-0123456789abcdef]"));
}

#[test]
fn control_characters_never_reach_the_pushed_text() {
    let t = push_text(
        &PushKind::Pilot {
            text: "a\nb\u{7}\u{1b}[31mc",
        },
        "k",
    );
    assert_eq!(t, "OpenArbitre: message from the pilot: abc [k]");
}

#[test]
fn the_delivery_plan_has_one_answer_per_state() {
    assert_eq!(plan_delivery(State::Stopped), Delivery::Wake);
    assert_eq!(plan_delivery(State::Inactive), Delivery::StopThenWake);
    for s in [
        State::Active,
        State::WaitingPermission,
        State::Unknown,
        State::NotFound,
    ] {
        assert_eq!(plan_delivery(s), Delivery::Wait(s));
    }
}

#[test]
fn a_push_fails_at_five_tries_and_alerts_at_ten_minutes_once() {
    assert!(!failed_now(4));
    assert!(failed_now(5));
    assert!(!undelivered(1_000, 1_000 + 599_999, false));
    assert!(undelivered(1_000, 1_000 + 600_000, false));
    assert!(!undelivered(1_000, 1_000 + 600_000, true));
    // a clock that went back does not alert
    assert!(!undelivered(5_000, 1_000, false));
}

#[test]
fn the_reservation_stamp_expires_after_one_hundred_and_twenty_seconds() {
    assert!(resuming(Some(1_000), 1_000 + 119_999));
    assert!(!resuming(Some(1_000), 1_000 + 120_000));
    assert!(!resuming(None, 5));
}

#[test]
fn the_resume_vector_has_no_flag_and_the_message_comes_last() {
    assert_eq!(
        resume_args("977a93cc", Some("OpenArbitre: hi [k]")),
        ["--bg", "--resume", "977a93cc", "OpenArbitre: hi [k]"]
    );
    assert_eq!(
        resume_args("977a93cc", None),
        ["--bg", "--resume", "977a93cc"]
    );
}

#[test]
fn the_tool_answers_of_s7_parse_as_the_same_session_or_a_copy() {
    assert_eq!(
        parse_resumed(&fixture("resume_same.txt")),
        Some(Resumed {
            tool_ref: "977a93cc".into(),
            copy: false
        })
    );
    assert_eq!(
        parse_resumed(&fixture("resume_copy.txt")),
        Some(Resumed {
            tool_ref: "63c182f9".into(),
            copy: true
        })
    );
    let flags = "note: background session 977a93cc keeps its own saved options, so the flags you passed started a copy as bd68bbd4.";
    assert_eq!(
        parse_resumed(flags).map(|r| (r.tool_ref, r.copy)),
        Some(("bd68bbd4".into(), true))
    );
    assert_eq!(parse_resumed("something else"), None);
    assert_eq!(parse_resumed(""), None);
}

fn spec(name: &str) -> LaunchSpec {
    LaunchSpec {
        name: name.into(),
        copy: "/c".into(),
        ..LaunchSpec::default()
    }
}

#[test]
fn the_simulator_wakes_an_ended_session_in_place_and_copies_a_running_one() {
    let sim = SimLauncher::new();
    let r1 = sim.launch(&spec("oa-s-1")).unwrap();
    sim.stop(&r1).unwrap();
    let woke = sim.resume(&r1, Some("hi")).unwrap();
    assert_eq!(
        woke,
        Resumed {
            tool_ref: r1.clone(),
            copy: false
        }
    );
    let seen = sim.read(std::time::Duration::from_secs(1)).unwrap();
    assert_eq!(seen[0].state.as_deref(), Some("blocked"));
    // now running: the tool starts a copy beside it
    let copy = sim.resume(&r1, None).unwrap();
    assert!(copy.copy);
    assert_ne!(copy.tool_ref, r1);
    assert_eq!(
        sim.resumed(),
        vec![(r1.clone(), Some("hi".to_string())), (r1.clone(), None)]
    );
    assert_eq!(
        sim.resume("nope", None),
        Err(LaunchError::Refused("no session nope".into()))
    );
}

#[test]
fn the_simulator_refuses_a_resume_as_scripted() {
    let sim = SimLauncher::new();
    let r = sim.launch(&spec("oa-s-1")).unwrap();
    sim.set_mode(Mode::Refuse("no".into()));
    assert_eq!(sim.resume(&r, None), Err(LaunchError::Refused("no".into())));
    sim.set_mode(Mode::Untrusted);
    assert_eq!(sim.resume(&r, None), Err(LaunchError::Untrusted));
}

#[test]
fn a_forced_copy_and_a_scripted_change_after_a_read_work() {
    let sim = SimLauncher::new();
    let r = sim.launch(&spec("oa-s-1")).unwrap();
    sim.script("oa-s-1", 0, "idle", "done", "");
    sim.script_after_reads("oa-s-1", 2, "busy", "blocked", "");
    let state = |sim: &SimLauncher| {
        sim.read(std::time::Duration::from_secs(1)).unwrap()[0]
            .status
            .clone()
    };
    assert_eq!(state(&sim).as_deref(), Some("idle"));
    assert_eq!(state(&sim).as_deref(), Some("busy"));
    assert_eq!(sim.reads(), 2);
    sim.stop(&r).unwrap();
    sim.set_force_copy(true);
    assert!(sim.resume(&r, None).unwrap().copy);
}
