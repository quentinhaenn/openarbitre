//! ST-38a T-8: the local contract run of the Claude Code adapter (A6). It starts one real
//! session (cheapest model, low effort, $0.10 cap) in a scratch repository, reads its state,
//! stops it and removes everything. Run by hand, never in CI:
//! `cargo test -p arbitre --all-features --test agents_session_live -- --ignored --nocapture`.
//! Needs a Claude Code login and a scratch repository the tool trusts: `$ARBITRE_LIVE_DIR`
//! (default `$HOME/Documents`)`/arbitre-live/repo`, created by the test if absent, then opened
//! once with `claude` to accept the trust prompt (the tool refuses an untrusted repository).
mod support;

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use arbitre_core::{Author, Change, LocalChange, RecordId, Store, ready};
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::*;

/// No 10 s limit: a real launch takes as long as the tool does.
fn run_untimed(c: &mut Command) -> Run {
    let out = c.output().unwrap();
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn sh(dir: &Path, program: &str, args: &[&str]) {
    let out = Command::new(program)
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(out.status.success(), "{program} {args:?}: {out:?}");
}

type Live<'a> = &'a dyn Fn(&[&str]) -> (i32, Json);

#[test]
#[ignore = "ST-38a: local, needs Claude Code login"]
fn a_real_session_starts_is_seen_and_stops() {
    scratch(run_live);
}

/// `run` against a scratch repository and store, both cleaned up afterwards.
fn scratch(run: fn(Live, &Path, &str)) {
    let home = std::env::var("HOME").unwrap();
    let parent = std::env::var("ARBITRE_LIVE_DIR").unwrap_or(format!("{home}/Documents"));
    let repo = Path::new(&parent).join("arbitre-live").join("repo");
    if !repo.join(".git").exists() {
        std::fs::create_dir_all(&repo).unwrap();
        sh(&repo, "git", &["init", "-q", "-b", "main"]);
        for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
            sh(&repo, "git", &["config", k, v]);
        }
        sh(
            &repo,
            "git",
            &["commit", "-q", "--allow-empty", "-m", "one"],
        );
    }
    // The store and the copies live in a temporary directory, removed at the end.
    let root = std::env::temp_dir().join(format!("arbitre-live-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let (store, repo_s) = (root.join("arbitre.db"), repo.to_str().unwrap().to_string());
    let vars: Vec<(OsString, OsString)> = vec![
        ("ARBITRE_CLAUDE_BUDGET_USD".into(), "0.10".into()),
        ("HOME".into(), home.clone().into()),
    ];
    let live = |args: &[&str]| -> (i32, Json) {
        let args = [args, &["--json"]].concat();
        let r = run_untimed(&mut on(&store, &vars, &args));
        let d = doc(&r);
        (r.code, if r.code == 0 { success(&d) } else { d })
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run(&live, &store, &repo_s);
    }));
    let _ = std::fs::remove_dir_all(&root);
    sh(&repo, "git", &["worktree", "prune"]);
    let branches = Command::new("git")
        .current_dir(&repo)
        .args(["branch", "--list", "oa/*", "--format=%(refname:short)"])
        .output()
        .unwrap();
    for b in String::from_utf8_lossy(&branches.stdout).lines() {
        sh(&repo, "git", &["branch", "-D", b]);
    }
    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}

fn declare(store: &Path, role: &str, model: &str, effort: &str) {
    let s = SqliteStore::open(store, &Options::default()).unwrap();
    let lcs: Vec<LocalChange> = [("model", model), ("effort", effort), ("set_at", "1")]
        .iter()
        .map(|(k, v)| LocalChange {
            record: RecordId {
                module: "agents".into(),
                category: "role".into(),
                id: role.into(),
            },
            change: Change::field(k, v.as_bytes()),
            author: Author::System,
        })
        .collect();
    ready(s.apply_local(1, &lcs)).expect("role");
}

fn run_live(live: &dyn Fn(&[&str]) -> (i32, Json), store: &Path, repo: &str) {
    assert_eq!(live(&["module", "enable", "--module", "agents"]).0, 0);
    // the model and the effort are the role's (ST-38b); the pilot's declaration is written directly
    declare(store, "story-writer", "haiku", "low");
    let t0 = Instant::now();
    let (code, d) = live(&[
        "agents",
        "session",
        "launch",
        "--chantier",
        "contract",
        "--repo",
        repo,
        "--role",
        "story-writer",
        "--prompt",
        "Reply with the single word ok. Use no tool.",
    ]);
    assert_eq!(code, 0, "launch: {d}");
    println!("launch took {:?}: {d}", t0.elapsed());
    let (id, tool_ref) = (
        d["session"].as_str().unwrap().to_string(),
        d["tool_ref"].as_str().unwrap().to_string(),
    );

    let t = Instant::now();
    let raw = Command::new("claude")
        .args(["agents", "--json", "--all"])
        .output()
        .unwrap();
    println!("`claude agents --json --all` took {:?}", t.elapsed());
    assert!(raw.status.success());

    let mut seen = Vec::new();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(90) {
        let (code, r) = live(&["agents", "session", "refresh"]);
        assert_eq!(code, 0, "refresh: {r}");
        let (_, l) = live(&["agents", "session", "list"]);
        let row = l["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id.as_str())
            .unwrap()
            .clone();
        let state = row["state"].as_str().unwrap().to_string();
        if seen.last() != Some(&state) {
            println!(
                "{:?}: {state} (watched: {})",
                start.elapsed(),
                row["watched"]
            );
            seen.push(state.clone());
        }
        if matches!(state.as_str(), "inactive" | "waiting_permission") {
            break;
        }
        std::thread::sleep(Duration::from_secs(3));
    }
    let known = seen
        .iter()
        .any(|s| matches!(s.as_str(), "active" | "inactive" | "waiting_permission"));

    let (code, s) = live(&["agents", "session", "stop", "--id", &id]);
    let stopped = code == 0;
    live(&["agents", "session", "refresh"]);
    let (_, l) = live(&["agents", "session", "list"]);
    println!("after stop: {}", l["sessions"][0]["state"]);
    // cleanup of the tool's side, whatever happened above
    let _ = Command::new("claude").args(["rm", &tool_ref]).output();
    assert!(known, "no real state seen: {seen:?}");
    assert!(stopped, "stop: {s}");
}

/// Raw `field = value` of every write to `agents/usage/*`, in order.
fn usage_writes(store: &Path) -> Vec<(String, String)> {
    let (all, _) = snapshot(store);
    let fields = all
        .into_iter()
        .filter(|(_, w)| w.record.category == "usage");
    fields
        .filter_map(|(_, w)| match w.change {
            Change::Field { name, value } => Some((
                format!("{name:?}"),
                String::from_utf8_lossy(&value.0).into_owned(),
            )),
            Change::Delete => None,
        })
        .collect()
}

#[test]
#[ignore = "ST-43 A-1 live run"]
fn a_background_session_reports_the_usage_through_the_status_line_command() {
    scratch(run_usage);
}

/// A-1: two haiku sessions (sandbox on, off), one message each; prints the gauges and the usage
/// writes, asserts nothing. The four questions and the next step: `docs/decisions/ST-43-usage.md`.
fn run_usage(live: Live, store: &Path, repo: &str) {
    assert_eq!(live(&["module", "enable", "--module", "agents"]).0, 0);
    declare(store, "story-writer", "haiku", "low");
    for sandbox in ["yes", "no"] {
        let (code, d) = live(&[
            "agents",
            "session",
            "launch",
            "--chantier",
            &format!("usage-{sandbox}"),
            "--repo",
            repo,
            "--role",
            "story-writer",
            "--sandbox",
            sandbox,
            "--prompt",
            "Reply with the single word ok. Use no tool.",
        ]);
        assert_eq!(code, 0, "launch: {d}");
        let (id, tool_ref) = (
            d["session"].as_str().unwrap(),
            d["tool_ref"].as_str().unwrap(),
        );
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(90) {
            live(&["agents", "session", "refresh"]);
            let (_, l) = live(&["agents", "session", "list"]);
            let row = l["sessions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["id"] == id)
                .unwrap();
            if matches!(
                row["state"].as_str(),
                Some("inactive" | "waiting_permission")
            ) {
                break;
            }
            std::thread::sleep(Duration::from_secs(3));
        }
        let (_, shown) = live(&["agents", "limits", "show"]);
        println!("sandbox {sandbox}: gauges {}", shown["gauges"]);
        println!("sandbox {sandbox}: usage writes {:?}", usage_writes(store));
        println!("sandbox {sandbox}: watched {}", shown["watched"]);
        live(&["agents", "session", "stop", "--id", id]);
        let _ = Command::new("claude").args(["rm", tool_ref]).output();
    }
}
