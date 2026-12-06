//! ST-38b T-3: the adapter's reading of the conversation id, the working directory and the
//! effective model, on recorded fixtures (rows 16, 77). No process is started.

use arbitre_agents::adapters::claude_code::*;
use arbitre_agents::launcher::{Capability, Launcher};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn the_listing_gives_the_conversation_id_and_the_working_directory() {
    let all = parse_agents(&fixture("agents.json")).unwrap();
    assert_eq!(
        all[0].session_id.as_deref(),
        Some("977a93cc-e60e-43c8-bba0-813e7deb7d38")
    );
    assert_eq!(all[0].cwd.as_deref(), Some("/w/s7"));
    // an entry without them is kept
    assert_eq!(
        (all[1].session_id.clone(), all[1].cwd.clone()),
        (None, None)
    );
}

#[test]
fn the_effective_model_is_the_last_own_assistant_line_with_a_real_model() {
    // row 77: a subagent line (haiku), a synthetic line and a system line follow the session's own
    // sonnet line; the first line of the tail is cut in half and skipped
    assert_eq!(
        model_from_transcript(&fixture("transcript_tail.jsonl")).as_deref(),
        Some("claude-sonnet-5-5")
    );
    let user_only = r#"{"type":"user","message":{"role":"user"}}"#;
    assert_eq!(model_from_transcript(user_only), None);
    assert_eq!(model_from_transcript(""), None);
    assert_eq!(model_from_transcript("not json\n{"), None);
}

fn home_with(tag: &str, session: &str, text: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("oa-home-{tag}-{}", std::process::id()));
    let proj = dir.join("projects").join("-some-cwd");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::write(proj.join(format!("{session}.jsonl")), text).unwrap();
    dir
}

#[test]
fn the_transcript_is_found_under_any_project_and_missing_or_odd_ids_give_none() {
    let home = home_with("find", "abc-123", &fixture("transcript_tail.jsonl"));
    assert_eq!(
        effective_model_in(&home, "abc-123").as_deref(),
        Some("claude-sonnet-5-5")
    );
    assert_eq!(effective_model_in(&home, "missing"), None);
    assert_eq!(effective_model_in(&home, ""), None);
    // an id that climbs out of the project directory would find this file
    std::fs::write(
        home.join("projects/escape.jsonl"),
        fixture("transcript_tail.jsonl"),
    )
    .unwrap();
    assert_eq!(effective_model_in(&home, "../escape"), None);
    assert_eq!(effective_model_in(&home.join("nowhere"), "abc-123"), None);
}

#[test]
fn only_the_last_sixty_four_kilobytes_are_read() {
    // the own line is older than 64 KB: not seen (the stated ceiling); a newer one is
    let old = r#"{"type":"assistant","message":{"model":"claude-opus-5-1"}}"#;
    let filler = format!("{{\"type\":\"user\",\"x\":\"{}\"}}\n", "z".repeat(1000));
    let mut text = format!("{old}\n{}", filler.repeat(70));
    let home = home_with("tail", "t1", &text);
    assert_eq!(effective_model_in(&home, "t1"), None);
    text.push_str(&format!("{}\n", old.replace("opus-5-1", "haiku-4-5")));
    let home = home_with("tail2", "t2", &text);
    assert_eq!(
        effective_model_in(&home, "t2").as_deref(),
        Some("claude-haiku-4-5")
    );
}

#[test]
fn the_simulator_shows_the_conversation_and_answers_the_scripted_model() {
    use arbitre_agents::launcher::{LaunchSpec, SimLauncher};
    use std::time::Duration;
    let sim = SimLauncher::new();
    let spec = LaunchSpec {
        name: "oa-s-1".into(),
        copy: "/c".into(),
        ..LaunchSpec::default()
    };
    sim.launch(&spec).unwrap();
    let seen = sim.read(Duration::from_secs(1)).unwrap();
    let sid = seen[0].session_id.clone().unwrap();
    assert_eq!(seen[0].cwd.as_deref(), Some("/c"));
    assert_eq!(sim.effective_model(&sid), None);
    sim.set_model("oa-s-1", "claude-opus-5-1");
    assert_eq!(
        sim.effective_model(&sid).as_deref(),
        Some("claude-opus-5-1")
    );
    sim.set_model("oa-s-1", "claude-sonnet-5-5");
    assert_eq!(
        sim.effective_model(&sid).as_deref(),
        Some("claude-sonnet-5-5")
    );
    assert_eq!(sim.effective_model("other"), None);
}

#[test]
fn the_adapter_reports_that_it_reads_the_model() {
    let caps = ClaudeCode::new("claude").capabilities();
    assert!(caps.contains(&Capability::ModelEffective));
    // the push needs these three; no launcher reaches a busy session
    for c in [Capability::SendReply, Capability::Resume, Capability::Stop] {
        assert!(caps.contains(&c), "{c:?}");
    }
    assert!(!caps.contains(&Capability::ReplyToBusy));
}
