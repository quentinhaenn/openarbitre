//! ST-207 PR 1b, T-8 and T-9: the probe through the binary, the Observer, the isolated probe environment and the
//! synthetic / redacted fixtures (RG-ST207-19, 30, 31, 34, 37, 48). Every command sets `ANVIL_CLAUDE` explicitly to
//! its own fake; no test resolves `claude` from `PATH`.

mod support;

#[path = "../../diff/tests/interpret_common/mod.rs"]
mod common;
#[path = "support/fake_claude.rs"]
mod fake_claude;
#[path = "support/probe_env.rs"]
mod probe_env;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use support::network::{Attempt, Mode, Observer};
use support::*;

use fake_claude::{Fake, Mode as Fm};

const LIVE_REQUEST: &str = include_str!("../src/wiring/fixtures/interpret/live-request.json");

/// An answer that validates against `live-request.json`: one decision citing its one fragment.
fn valid_answer() -> String {
    let frag = common::fid("synthetic/lib.rs", 1, "new", 1);
    format!(
        r#"{{"schema":1,"decisions":[{{"id":"d-a","category":"other","importance":"low","before":{{"text":"b","basis":"inferred"}},"after":{{"text":"a","basis":"inferred"}},"rationale":"unknown","alternatives":[],"risks":[],"questions":[],"fragments":["{frag}"],"evidence":[]}}]}}"#
    )
}

struct Rig {
    store: PathBuf,
    observer: Observer,
    fake: Fake,
}

fn rig(tag: &str, mode: Fm, net: Mode) -> Rig {
    let dir = tmp(tag);
    let fake = Fake::new(&dir, mode);
    Rig {
        store: dir.join("anvil.db"),
        observer: Observer::start(net),
        fake,
    }
}

/// `anvil <args> --json --store <store>` with the Observer's proxy variables and `ANVIL_CLAUDE` set explicitly.
fn command(r: &Rig, args: &[&str]) -> Command {
    let mut vars: Vec<(OsString, OsString)> = r.observer.env();
    vars.push(("ANVIL_CLAUDE".into(), r.fake.bin.clone().into()));
    let mut a = args.to_vec();
    a.push("--json");
    let mut c = on(&r.store, &vars, &a);
    // The runner's own credentials never reach the fake, which dumps its env to disk.
    for name in CREDENTIALS {
        c.env_remove(name);
    }
    c
}

const CREDENTIALS: [&str; 4] = [
    "CLAUDE_CODE_OAUTH_TOKEN",
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
];

#[test]
fn the_probe_command_removes_the_runners_credentials() {
    let r = rig("probe-creds", Fm::Answer(valid_answer()), Mode::Cut);
    let c = command(&r, &["test", "ai-probe"]);
    let envs: std::collections::BTreeMap<_, _> = c.get_envs().collect();
    for name in CREDENTIALS {
        assert_eq!(envs.get(std::ffi::OsStr::new(name)), Some(&None), "{name}");
    }
}

fn probe(r: &Rig, extra: &[&str]) -> Run {
    let mut a = vec!["test", "ai-probe"];
    a.extend(extra);
    run(&mut command(r, &a))
}

fn anthropic() -> Attempt {
    Attempt {
        host: "api.anthropic.com".into(),
        port: 443,
    }
}

// ---------------------------------------------------------------- T-8

#[test]
fn the_probe_sends_the_synthetic_request_verbatim_and_reports_ok() {
    let r = rig("probe-ok", Fm::Answer(valid_answer()), Mode::Cut);
    let out = probe(&r, &[]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let d = success(&doc(&out));
    assert_eq!(
        (d["outcome"].as_str(), d["attempts"].as_i64()),
        (Some("ok"), Some(1))
    );
    assert_eq!(r.fake.dumped_str("stdin"), LIVE_REQUEST.trim_end());
    assert_eq!(r.fake.spawns(), 1);
}

#[test]
#[ignore = "ST-207 T-10 free step: opens a TCP connection to api.anthropic.com:443, run with ANVIL_LIVE_NETWORK=1 after step 0"]
fn the_child_reaches_the_observer_for_api_anthropic_com_only() {
    if std::env::var("ANVIL_LIVE_NETWORK").as_deref() != Ok("1") {
        eprintln!(
            "skipped: set ANVIL_LIVE_NETWORK=1 to open a real connection to api.anthropic.com:443"
        );
        return;
    }
    // Open mode: the proxy tunnels, so this opens a bare TCP connection to the host when the network is up.
    let r = rig("probe-open", Fm::NetConnect, Mode::Open);
    let out = probe(&r, &[]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let seen = r.observer.take();
    assert!(
        !seen.is_empty(),
        "traffic is recorded: the proxy variables reached the child"
    );
    assert!(seen.iter().all(|a| *a == anthropic()), "{seen:?}");
}

#[test]
fn cut_mode_ends_unreachable_after_one_attempt() {
    let r = rig("probe-cut", Fm::NetConnect, Mode::Cut);
    let out = probe(&r, &[]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let d = success(&doc(&out));
    assert_eq!(
        (d["outcome"].as_str(), d["attempts"].as_i64()),
        (Some("ai_unreachable"), Some(1))
    );
    assert_eq!(r.observer.take(), [anthropic()]);
    assert_eq!(r.fake.spawns(), 1);
}

#[test]
fn deterministic_reads_make_no_attempt() {
    let r = rig("reads", Fm::NetConnect, Mode::Cut);
    for args in [["test", "read"], ["test", "noop"]] {
        let out = run(&mut command(&r, &args));
        assert_eq!(out.code, 0, "{args:?}: {}{}", out.stdout, out.stderr);
    }
    assert!(r.observer.take().is_empty());
    assert_eq!(r.fake.spawns(), 0);
}

#[test]
fn a_sandbox_store_refuses_the_probe_before_any_spawn() {
    let dir = tmp("probe-sandbox");
    let sb = dir.join("sb");
    let init = anvil(&dir, &["sandbox", "init", "--store", sb.to_str().unwrap()]);
    assert_eq!(init.code, 0, "{}", init.stderr);
    let mut r = rig("probe-sandbox-fake", Fm::Ok, Mode::Cut);
    r.store = sb.join("anvil.db");
    let out = probe(&r, &[]);
    assert_eq!(
        (out.code, failure(&doc(&out)).2.as_str()),
        (1, "sandbox_no_write")
    );
    assert_eq!(r.fake.spawns(), 0);
}

#[test]
fn without_anvil_claude_the_probe_is_not_configured_and_spawns_nothing() {
    let r = rig("probe-unset", Fm::Ok, Mode::Cut);
    let mut c = command(&r, &["test", "ai-probe"]);
    c.env_remove("ANVIL_CLAUDE");
    let out = run(&mut c);
    assert_eq!(
        (out.code, failure(&doc(&out)).2.as_str()),
        (3, "ai_not_configured")
    );
    assert_eq!(r.fake.spawns(), 0);
}

#[test]
fn every_command_sets_anvil_claude_to_its_own_fake() {
    // An `ANVIL_CLAUDE` inherited from the shell can never win: the helper overrides it on every command.
    let r = rig("explicit", Fm::Ok, Mode::Cut);
    let c = command(&r, &["test", "ai-probe"]);
    let set = c
        .get_envs()
        .find(|(k, _)| *k == "ANVIL_CLAUDE")
        .and_then(|(_, v)| v.map(PathBuf::from));
    assert_eq!(set, Some(r.fake.bin.clone()));
}

#[test]
fn the_new_ids_come_out_with_their_category() {
    // request_too_large: a refusal (exit 1), no spawn.
    let r = rig("id-big", Fm::Ok, Mode::Cut);
    let out = probe(&r, &["--pad", "200001"]);
    assert_eq!(
        (out.code, failure(&doc(&out)).2.as_str()),
        (1, "request_too_large")
    );
    assert_eq!((r.fake.spawns(), r.fake.version_calls()), (0, 0));
    // The request at the cap is accepted.
    let out = probe(&r, &["--pad", "200000"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    // confinement_unsafe: a tool error (exit 3); the temp dir is inside a git repository.
    let r = rig("id-unsafe", Fm::Ok, Mode::Cut);
    let repo = tmp("id-unsafe-repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::create_dir_all(repo.join("tmp")).unwrap();
    let mut c = command(&r, &["test", "ai-probe"]);
    c.env("TMPDIR", repo.join("tmp"));
    let out = run(&mut c);
    assert_eq!(
        (out.code, failure(&doc(&out)).2.as_str()),
        (3, "confinement_unsafe")
    );
    assert_eq!(r.fake.spawns(), 0);
    // output_invalid: a tool error (exit 3) whose message names the failing check.
    let r = rig(
        "id-invalid",
        Fm::Answer(r#"{"schema":2,"decisions":[]}"#.into()),
        Mode::Cut,
    );
    let out = probe(&r, &[]);
    let d = doc(&out);
    assert_eq!((out.code, failure(&d).2.as_str()), (3, "output_invalid"));
    assert!(
        d["error"]["message"].as_str().unwrap().contains("V2"),
        "{d}"
    );
    assert_eq!(r.fake.spawns(), 1, "never retried");
}

// ---------------------------------------------------------------- T-9: probe isolation, fixtures

fn seeded_parent(real_home: &str) -> Vec<(String, String)> {
    vec![
        ("HOME".into(), real_home.into()),
        ("PATH".into(), format!("{real_home}/bin:/usr/bin")),
        ("CLAUDE_CODE_OAUTH_TOKEN".into(), "oauth-canary".into()),
        ("ANTHROPIC_API_KEY".into(), "sk-ant-canary".into()),
        ("CLAUDE_CONFIG_DIR".into(), format!("{real_home}/.claude")),
        ("HTTPS_PROXY".into(), "http://127.0.0.1:9".into()),
        ("GH_TOKEN".into(), "gh-canary".into()),
    ]
}

#[test]
fn probe_env_holds_no_credential_and_no_real_path() {
    let real = "/Users/real-pilot";
    let bin = dummy_claude("probe-bin");
    let p = probe_env::probe_env(&seeded_parent(real), &bin, true);
    let got: std::collections::BTreeMap<_, _> = p.env.iter().cloned().collect();
    let mut want: Vec<&str> = vec![
        "ANTHROPIC_API_KEY",
        "CLAUDE_CONFIG_DIR",
        "HOME",
        "HTTPS_PROXY",
        "PATH",
    ];
    want.extend(probe_env::FIXED.iter().map(|(k, _)| *k));
    want.sort_unstable();
    assert_eq!(got.keys().map(String::as_str).collect::<Vec<_>>(), want);
    assert_eq!(got["ANTHROPIC_API_KEY"], "invalid");
    assert_eq!(
        got["PATH"],
        p.bin_dir.display().to_string(),
        "PATH is that one directory"
    );
    assert_eq!(got["HTTPS_PROXY"], "http://127.0.0.1:9");
    for (k, v) in &p.env {
        assert!(!v.contains(real), "{k} holds the real home path");
    }
    let home = PathBuf::from(&got["HOME"]);
    assert!(home.starts_with(std::env::temp_dir()), "{home:?}");
    assert!(home.is_dir());
    assert_eq!(
        std::fs::read_dir(&home).unwrap().count(),
        0,
        "HOME is empty"
    );
    assert!(Path::new(&got["CLAUDE_CONFIG_DIR"]).starts_with(&home));
    let without_key = probe_env::probe_env(&seeded_parent(real), &bin, false);
    assert!(
        without_key
            .env
            .iter()
            .all(|(k, _)| k != "ANTHROPIC_API_KEY")
    );
}

#[test]
fn probe_home_is_removed_on_drop() {
    let p = probe_env::probe_env(&[], &dummy_claude("probe-drop"), false);
    let (home, bin) = (p.home.clone(), p.bin_dir.clone());
    assert!(home.exists() && bin.exists());
    drop(p);
    assert!(!home.exists() && !bin.exists());
}

/// A stand-in for the `claude` binary: an executable file under a fresh directory that also holds a decoy.
fn dummy_claude(tag: &str) -> PathBuf {
    let dir = tmp(tag);
    std::fs::write(dir.join("decoy"), "x").unwrap();
    let f = dir.join("claude-real-name");
    std::fs::write(&f, "#!/bin/sh\n").unwrap();
    f
}

/// F-10 (pilot, 2026-12-21): the probe `PATH` is one directory with one symlink to the binary: no `/usr/bin`
/// (`security` lives there), no `/bin`, no sibling of the binary.
#[test]
fn the_probe_path_is_one_directory_holding_only_a_link_to_the_binary() {
    let bin = dummy_claude("probe-path");
    let p = probe_env::probe_env(&seeded_parent("/Users/real-pilot"), &bin, false);
    let path = p.env.iter().find(|(k, _)| k == "PATH").unwrap().1.clone();
    assert!(!path.contains(':'), "one directory: {path}");
    assert!(
        !path
            .split('/')
            .any(|c| c == "bin" || c == "usr" || c == "sbin"),
        "{path}"
    );
    let dir = PathBuf::from(&path);
    assert!(dir.starts_with(std::env::temp_dir()), "{dir:?}");
    assert!(!dir.starts_with(&p.home), "HOME stays empty: {dir:?}");
    let names: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(names, ["claude"]);
    let link = dir.join("claude");
    assert!(
        std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(std::fs::read_link(&link).unwrap(), bin);
}

/// Runs the `ProbeCheck` fake under `env` (cleared first); `(exit code, probe_fail dump)`.
fn run_probe_check(real_home: &str, env: &[(String, String)]) -> (i32, String) {
    let dir = tmp("probe-check");
    let fake = Fake::new(
        &dir,
        Fm::ProbeCheck {
            real_home: real_home.into(),
        },
    );
    let out = Command::new(&fake.bin)
        .env_clear()
        .envs(env.iter().cloned())
        .output()
        .expect("spawn fake");
    (
        out.status.code().unwrap(),
        fake.dumped_str("probe_fail").trim().to_string(),
    )
}

#[test]
fn the_fake_confirms_the_isolation_from_the_inside() {
    let real = "/Users/real-pilot";
    let p = probe_env::probe_env(&seeded_parent(real), &dummy_claude("probe-inside"), true);
    assert_eq!(run_probe_check(real, &p.env), (0, "0".to_string()));
}

#[test]
fn the_same_fake_exits_nonzero_on_a_production_like_environment() {
    // Wrong case: an env built from production keeps the OAuth variable and the real HOME.
    let real = "/Users/real-pilot";
    let env = probe_env::production_like_env(&seeded_parent(real));
    let (code, flag) = run_probe_check(real, &env);
    assert_eq!((code, flag.as_str()), (3, "1"));
}

#[test]
fn the_live_request_is_synthetic_and_canonical() {
    let text = LIVE_REQUEST.trim_end();
    let v = anvil_core::decode(text).expect("canonical subset");
    assert_eq!(
        anvil_core::encode(&v),
        text,
        "the file is the exact stdin bytes"
    );
    let anvil_core::Value::Object(m) = &v else {
        panic!()
    };
    let anvil_core::Value::List(items) = &m["items"] else {
        panic!()
    };
    assert!(!items.is_empty());
    for it in items {
        let anvil_core::Value::Object(i) = it else {
            panic!()
        };
        let anvil_core::Value::Str(t) = &i["text"] else {
            panic!()
        };
        assert!(t.starts_with("synthetic-"), "{t:?}");
    }
    for case in ["C-04", "C-05", "C-08"] {
        assert!(!text.contains(case), "{case}");
    }
    assert!(
        text.contains(&common::fid("synthetic/lib.rs", 1, "new", 1)),
        "the one fragment id shape"
    );
}

fn home_and_user() -> (String, String) {
    let home = std::env::var("HOME").unwrap_or_default();
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_default();
    (home, user)
}

#[test]
fn the_saved_envelope_fixture_is_redacted() {
    // The placeholder stands in until T-10 saves the real envelope as `envelope-2.1.353.json`.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/wiring/fixtures/interpret");
    let real = dir.join("envelope-2.1.353.json");
    let text = std::fs::read_to_string(if real.exists() {
        real
    } else {
        dir.join("envelope-placeholder.json")
    })
    .unwrap();
    let (home, user) = home_and_user();
    assert_eq!(
        probe_env::redaction_problems(&text, &home, &user),
        Vec::<String>::new()
    );
    assert!(serde_json::from_str::<serde_json::Value>(&text).is_ok());
}

#[test]
fn the_redaction_check_catches_what_it_must_and_redact_fixes_it() {
    let (home, user) = ("/Users/real-pilot", "pilotuser");
    let dirty = r#"{"session_id":"3f2a9c1e-7b4d-4e8a-9d10-5c6b7a8e9f01","path":"/Users/real-pilot/x","who":"pilotuser","mail":"a@b.c","key":"sk-ant-abc","tok":"QUJDREVGR0hJSktMTU5PUFFSU1RVVldY"}"#;
    let problems = probe_env::redaction_problems(dirty, home, user);
    assert_eq!(problems.len(), 6, "{problems:?}");
    let fixed = probe_env::redact(
        r#"{"session_id":"3f2a9c1e-7b4d-4e8a-9d10-5c6b7a8e9f01","path":"/Users/real-pilot/x","who":"pilotuser"}"#,
        home,
        user,
    );
    assert_eq!(
        fixed,
        r#"{"session_id":"00000000-0000-4000-8000-000000000001","path":"/redacted/home/x","who":"redacted-user"}"#
    );
    assert!(probe_env::redaction_problems(&fixed, home, user).is_empty());
    // costs and counts are kept
    assert!(probe_env::redact(r#"{"total_cost_usd":0.0123}"#, home, user).contains("0.0123"));
}
