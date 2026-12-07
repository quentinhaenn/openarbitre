//! ST-38a T-7: the Claude Code adapter on recorded fixtures (R-1, R-2); no process is started.

use arbitre_agents::adapters::claude_code::*;
use arbitre_agents::launcher::{LaunchError, LaunchSpec, ReadError};
use arbitre_agents::session::{State, map_observation};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn the_listing_fixture_maps_to_the_s7_states() {
    let all = parse_agents(&fixture("agents.json")).unwrap();
    let states: Vec<(String, State, bool)> = all
        .iter()
        .map(|o| {
            let (s, w) = map_observation(
                o.status.as_deref(),
                o.state.as_deref(),
                o.waiting_for.as_deref(),
            );
            (o.name.clone(), s, w)
        })
        .collect();
    // the interactive entry has no `id`: skipped
    assert_eq!(
        states,
        [
            ("oa-s-1".into(), State::WaitingPermission, false),
            ("oa-s-2".into(), State::Active, false),
            ("oa-s-3".into(), State::Inactive, false),
            ("oa-s-4".into(), State::Inactive, false),
            ("oa-s-5".into(), State::Stopped, false),
            ("oa-s-6".into(), State::Stopped, false),
        ]
    );
    assert_eq!(all[0].tool_ref, "977a93cc");
}

#[test]
fn an_unknown_vocabulary_is_unknown_and_watched_not_dropped() {
    let all = parse_agents(&fixture("agents_unknown.json")).unwrap();
    assert_eq!(all.len(), 1);
    let o = &all[0];
    assert_eq!(
        map_observation(o.status.as_deref(), o.state.as_deref(), None),
        (State::Unknown, true)
    );
}

#[test]
fn garbage_and_non_arrays_are_unparsable_never_an_empty_list() {
    assert!(matches!(
        parse_agents(&fixture("garbage.txt")),
        Err(ReadError::Unparsable(_))
    ));
    assert!(matches!(parse_agents("{}"), Err(ReadError::Unparsable(_))));
    assert_eq!(parse_agents("[]"), Ok(vec![]));
}

#[test]
fn the_launch_stdout_and_the_trust_refusal_parse() {
    assert_eq!(
        parse_backgrounded(&fixture("backgrounded.txt")),
        Some(("977a93cc".into(), "oa-s-1".into()))
    );
    assert_eq!(parse_backgrounded("nothing"), None);
    assert_eq!(
        launch_failure(&fixture("untrusted.txt"), ""),
        LaunchError::Untrusted
    );
    assert_eq!(
        launch_failure("\nError: bad flag --x\nmore", ""),
        LaunchError::Refused("Error: bad flag --x".into())
    );
}

#[test]
fn the_argument_vector_is_exact_and_never_carries_the_token() {
    let spec = LaunchSpec {
        name: tool_name("s-1"),
        copy: "/c".into(),
        model: Some("haiku".into()),
        effort: Some("low".into()),
        sandbox: true,
        settings_file: "/d/sessions/s-1/settings.json".into(),
        mcp_config: "/d/sessions/s-1/mcp.json".into(),
        env: vec![
            ("ARBITRE_SESSION".into(), "s-1".into()),
            ("ARBITRE_SESSION_TOKEN".into(), "SECRET-TOKEN".into()),
        ],
        prompt: Some("--do it".into()),
        max_budget_usd: None,
    };
    let args = launch_args(&spec);
    assert_eq!(
        args,
        [
            "--bg",
            "--name",
            "oa-s-1",
            "--model",
            "haiku",
            "--effort",
            "low",
            "--strict-mcp-config",
            "--mcp-config",
            "/d/sessions/s-1/mcp.json",
            "--settings",
            "/d/sessions/s-1/settings.json",
            "--setting-sources",
            "project",
            "--permission-mode",
            "default",
            "--",
            "--do it",
        ]
    );
    assert!(!args.join(" ").contains("SECRET-TOKEN"));
    assert!(!args.iter().any(|a| a.contains("bypass")));
}

#[test]
fn model_effort_budget_and_prompt_are_optional() {
    let spec = LaunchSpec {
        name: "oa-s".into(),
        max_budget_usd: Some("0.10".into()),
        ..LaunchSpec::default()
    };
    let args = launch_args(&spec);
    assert!(!args.contains(&"--model".to_string()));
    assert!(!args.contains(&"--".to_string()));
    let at = args.iter().position(|a| a == "--max-budget-usd").unwrap();
    assert_eq!(args[at + 1], "0.10");
}

#[test]
fn attach_is_the_attach_verb_and_the_reference_alone() {
    // ST-51: the reference is one argument, never on a shell line.
    assert_eq!(attach_args("da18de76"), ["attach", "da18de76"]);
    let adapter = ClaudeCode::new("/opt/claude");
    let (program, args) = arbitre_agents::launcher::Launcher::attach(&adapter, "ab 12").unwrap();
    assert_eq!(program, "/opt/claude");
    assert_eq!(args, ["attach", "ab 12"]);
}
