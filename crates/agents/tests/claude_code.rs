//! ST-38a T-7: the Claude Code adapter on recorded fixtures (R-1, R-2); no process is started.

use anvil_agents::adapters::claude_code::*;
use anvil_agents::card::{CARDS, Mode};
use anvil_agents::launcher::{LaunchError, LaunchSpec, ReadError};
use anvil_agents::session::{State, map_observation};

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
                None,
            );
            (o.name.clone(), s, w)
        })
        .collect();
    // the interactive entry has no `id`: skipped
    assert_eq!(
        states,
        [
            ("an-s-1".into(), State::WaitingPermission, false),
            ("an-s-2".into(), State::Active, false),
            ("an-s-3".into(), State::Inactive, false),
            ("an-s-4".into(), State::Inactive, false),
            ("an-s-5".into(), State::Stopped, false),
            ("an-s-6".into(), State::Stopped, false),
        ]
    );
    assert_eq!(all[0].tool_ref, "977a93cc");
}

#[test]
fn removes_the_forge_and_cloud_credentials() {
    let vars = [
        ("GH_TOKEN", "x"),
        ("GITHUB_TOKEN", "y"),
        ("AWS_SECRET_ACCESS_KEY", "s"),
        ("PATH", "/bin"),
        ("HOME", "/h"),
    ];
    assert_eq!(
        inherited_to_remove(&vars),
        ["GH_TOKEN", "GITHUB_TOKEN", "AWS_SECRET_ACCESS_KEY"]
    );
}

#[test]
fn keeps_what_the_tool_needs() {
    let vars = [("ANTHROPIC_API_KEY", "k"), ("CLAUDE_CODE_OAUTH_TOKEN", "t")];
    assert!(inherited_to_remove(&vars).is_empty());
}

#[test]
fn the_session_token_is_not_kept() {
    assert_eq!(
        inherited_to_remove(&[("ANVIL_SESSION_TOKEN", "z")]),
        ["ANVIL_SESSION_TOKEN"]
    );
}

#[test]
fn still_removes_the_google_client_secret() {
    assert_eq!(
        inherited_to_remove(&[("ANVIL_GOOGLE_CLIENT_SECRET", "g")]),
        ["ANVIL_GOOGLE_CLIENT_SECRET"]
    );
}

#[test]
fn matching_is_by_name_not_value() {
    assert!(inherited_to_remove(&[("NOTE", "TOKEN=abc")]).is_empty());
}

#[test]
fn a_name_ending_in_key_is_removed_but_not_one_containing_it() {
    assert_eq!(
        inherited_to_remove(&[("STRIPE_KEY", "a"), ("KEYBOARD", "b")]),
        ["STRIPE_KEY"]
    );
}

#[test]
fn the_name_is_compared_without_case() {
    assert_eq!(
        inherited_to_remove(&[("github_token", "x")]),
        ["github_token"]
    );
}

#[test]
fn scrub_from_marks_the_removals_on_the_command() {
    let mut cmd = std::process::Command::new("claude");
    scrub_from(&mut cmd, [("GH_TOKEN", "x"), ("PATH", "/bin")]);
    let removed: Vec<_> = cmd
        .get_envs()
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    assert_eq!(removed, ["GH_TOKEN"]);
}

// CTDD: RG-192-19
#[test]
fn every_call_of_the_tool_drops_the_session_identity() {
    let mut cmd = std::process::Command::new("claude");
    scrub_from(
        &mut cmd,
        [
            ("ANVIL_SESSION", "s-1"),
            ("ANVIL_SESSION_TOKEN", "t"),
            ("ANVIL_HOME", "/h"),
        ],
    );
    let removed: Vec<_> = cmd
        .get_envs()
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    assert_eq!(removed, ["ANVIL_SESSION", "ANVIL_SESSION_TOKEN"]);
}

#[test]
fn a_dash_led_message_is_prefixed_with_a_space() {
    assert_eq!(
        resume_args("abc", Some("--help")),
        ["--bg", "--resume", "abc", " --help"]
    );
    assert_eq!(
        resume_args("abc", Some("-x")),
        ["--bg", "--resume", "abc", " -x"]
    );
}

#[test]
fn an_ordinary_message_keeps_today_s_vector() {
    assert_eq!(
        resume_args("abc", Some("go")),
        ["--bg", "--resume", "abc", "go"]
    );
    assert_eq!(
        resume_args("abc", Some("")),
        ["--bg", "--resume", "abc", ""]
    );
}

#[test]
fn no_message_is_unchanged() {
    assert_eq!(resume_args("abc", None), ["--bg", "--resume", "abc"]);
}

#[test]
fn an_unknown_vocabulary_is_unknown_and_watched_not_dropped() {
    let all = parse_agents(&fixture("agents_unknown.json")).unwrap();
    assert_eq!(all.len(), 1);
    let o = &all[0];
    assert_eq!(
        map_observation(o.status.as_deref(), o.state.as_deref(), None, None),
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
        Some(("977a93cc".into(), "an-s-1".into()))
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
        prompt: Some("--do it".into()),
        mode: Mode::Auto,
        ..LaunchSpec::default()
    };
    let args = launch_args(&spec);
    assert_eq!(
        args,
        [
            "--bg",
            "--name",
            "an-s-1",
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
            "auto",
            "--",
            "--do it",
        ]
    );
    assert!(!args.join(" ").contains("SECRET-TOKEN"));
    let dont_ask = LaunchSpec {
        mode: Mode::DontAsk,
        ..spec.clone()
    };
    assert_eq!(
        launch_args(&dont_ask)[14..16],
        ["--permission-mode", "dontAsk"]
    );
    assert!(!args.iter().any(|a| a.contains("bypass")));
}

#[test]
fn model_effort_budget_and_prompt_are_optional() {
    let spec = LaunchSpec {
        name: "an-s".into(),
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
        name: "an-s".into(),
        tools: Some("Read,Grep,Glob".into()),
        prompt: Some("go".into()),
        ..LaunchSpec::default()
    };
    let args = launch_args(&confined);
    let at = args.iter().position(|a| a == "--restricted").unwrap();
    assert_eq!(args[at..at + 2], ["--restricted", "--tools=Read,Grep,Glob"]);
    assert_eq!(args.iter().filter(|a| *a == "--restricted").count(), 1);
    assert_eq!(args.iter().filter(|a| a.starts_with("--tools")).count(), 1);
    // the prompt stays last, after `--`; our MCP set stays the only one
    assert_eq!(args[args.len() - 2..], ["--", "go"]);
    assert!(args.contains(&"--strict-mcp-config".to_string()));
    let mode =
        |a: &[String]| a[a.iter().position(|x| x == "--permission-mode").unwrap() + 1].clone();
    assert_eq!(mode(&args), "dontAsk");
    // the default mode fails closed (RG-192-2): never `default`
    let plain = launch_args(&LaunchSpec::default());
    assert_eq!(mode(&plain), "dontAsk");
    let auto = launch_args(&LaunchSpec {
        mode: Mode::Auto,
        ..LaunchSpec::default()
    });
    assert_eq!(mode(&auto), "auto");
    assert_eq!(
        mode(&launch_args(&LaunchSpec {
            mode: Mode::Auto,
            ..confined
        })),
        "auto"
    );
    assert!(!plain.contains(&"--restricted".to_string()));
    assert!(!plain.iter().any(|a| a.starts_with("--tools")));
}

#[test]
fn an_empty_tool_list_is_one_non_empty_argument_and_stays_confined() {
    // ST-94: the triager has no built-in tool, only the MCP set.
    let spec = LaunchSpec {
        name: "an-s".into(),
        tools: Some(String::new()),
        ..LaunchSpec::default()
    };
    let args = launch_args(&spec);
    let at = args.iter().position(|a| a == "--restricted").unwrap();
    assert_eq!(args[at..at + 2], ["--restricted", "--tools="]);
    let mode = args.iter().position(|x| x == "--permission-mode").unwrap();
    assert_eq!(args[mode + 1], "dontAsk");
}

/// The mode word after `--permission-mode`.
fn mode_word(args: &[String]) -> &str {
    let at = args
        .iter()
        .position(|a| a == "--permission-mode")
        .expect("a mode");
    &args[at + 1]
}

// CTDD: INV-01, RG-192-2, RG-192-4
#[test]
fn no_card_launches_in_mode_default_and_tools_follow_the_card() {
    for c in &CARDS {
        let spec = LaunchSpec {
            name: "an-s".into(),
            prompt: Some("go".into()),
            mode: c.mode,
            tools: c.tools.map(String::from),
            ..LaunchSpec::default()
        };
        let args = launch_args(&spec);
        let want = if c.mode == Mode::Auto {
            "auto"
        } else {
            "dontAsk"
        };
        assert_eq!(mode_word(&args), want, "{}", c.role);
        assert!(!args.iter().any(|a| a == "default"), "{}: {args:?}", c.role);
        assert_eq!(
            args.contains(&"--restricted".to_string()),
            c.tools.is_some(),
            "{}",
            c.role
        );
        let tools: Vec<&String> = args.iter().filter(|a| a.starts_with("--tools")).collect();
        match c.tools {
            Some(t) => assert_eq!(tools, [&format!("--tools={t}")], "{}", c.role),
            None => assert!(tools.is_empty(), "{}", c.role),
        }
    }
}
