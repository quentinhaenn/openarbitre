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
fn a_session_does_not_inherit_the_google_client_secret() {
    let mut cmd = std::process::Command::new("claude");
    scrub(&mut cmd);
    let removed: Vec<_> = cmd
        .get_envs()
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    assert_eq!(removed, ["ARBITRE_GOOGLE_CLIENT_SECRET"]);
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
        tools: None,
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
fn tools_add_restricted_and_the_list_once_and_none_adds_neither() {
    let confined = LaunchSpec {
        name: "oa-s".into(),
        tools: Some("Read,Grep,Glob".into()),
        prompt: Some("go".into()),
        ..LaunchSpec::default()
    };
    let args = launch_args(&confined);
    let at = args.iter().position(|a| a == "--restricted").unwrap();
    assert_eq!(
        args[at..at + 3],
        ["--restricted", "--tools", "Read,Grep,Glob"]
    );
    assert_eq!(args.iter().filter(|a| *a == "--restricted").count(), 1);
    assert_eq!(args.iter().filter(|a| *a == "--tools").count(), 1);
    // the prompt stays last, after `--`; our MCP set stays the only one
    assert_eq!(args[args.len() - 2..], ["--", "go"]);
    assert!(args.contains(&"--strict-mcp-config".to_string()));
    let mode =
        |a: &[String]| a[a.iter().position(|x| x == "--permission-mode").unwrap() + 1].clone();
    assert_eq!(mode(&args), "dontAsk");
    let plain = launch_args(&LaunchSpec::default());
    assert_eq!(mode(&plain), "default");
    assert!(!plain.contains(&"--restricted".to_string()));
    assert!(!plain.contains(&"--tools".to_string()));
}

#[test]
fn an_empty_tool_list_is_passed_as_an_empty_argument_and_stays_confined() {
    // ST-94: the triager has no built-in tool, only the MCP set.
    let spec = LaunchSpec {
        name: "oa-s".into(),
        tools: Some(String::new()),
        ..LaunchSpec::default()
    };
    let args = launch_args(&spec);
    let at = args.iter().position(|a| a == "--restricted").unwrap();
    assert_eq!(args[at..at + 3], ["--restricted", "--tools", ""]);
    let mode = args.iter().position(|x| x == "--permission-mode").unwrap();
    assert_eq!(args[mode + 1], "dontAsk");
}
