//! ST-38b A-6: the live contract run of resume, the copy note, the transcript model, stop on an
//! idle session and `--bg` with the sandbox. It starts at most three real sessions (cheapest
//! model, low effort, $0.10 cap each) in a scratch repository, then stops and removes them.
//! Run by hand, never in CI:
//! `cargo test -p arbitre --all-features --test agents_wake_live -- --ignored --nocapture`.
//! Needs a Claude Code login and the scratch repository of `agents_session_live.rs`
//! (`$ARBITRE_LIVE_DIR`, default `$HOME/Documents`, `/arbitre-live/repo`), opened once with
//! `claude` to accept the trust prompt. Findings are printed; paste them in the PR 2 conversation.
mod support;

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use arbitre_core::{Author, Change, LocalChange, RecordId, Store, ready};
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::*;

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
#[ignore = "ST-38b: live, needs Claude Code login"]
fn a_real_session_is_resumed_reports_its_model_and_a_sandboxed_one_starts() {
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
    let root = std::env::temp_dir().join(format!("arbitre-live-wake-{}", std::process::id()));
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
        run_live(&live, &store, &repo_s);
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

/// Polls until the session is idle or waiting; returns its row.
fn until_idle(live: Live, id: &str) -> Json {
    let start = Instant::now();
    loop {
        let (code, r) = live(&["agents", "session", "refresh"]);
        assert_eq!(code, 0, "refresh: {r}");
        let (_, l) = live(&["agents", "session", "list"]);
        let row = l["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id)
            .unwrap()
            .clone();
        let state = row["state"].as_str().unwrap();
        if matches!(state, "inactive" | "waiting_permission" | "stopped") {
            return row;
        }
        assert!(
            start.elapsed() < Duration::from_secs(120),
            "never idle: {row}"
        );
        std::thread::sleep(Duration::from_secs(3));
    }
}

fn launch(live: Live, repo: &str, chantier: &str, extra: &[&str]) -> (String, String) {
    let mut a = vec![
        "agents",
        "session",
        "launch",
        "--chantier",
        chantier,
        "--repo",
        repo,
        "--role",
        "story-writer",
        "--prompt",
        "Reply with the single word ok. Use no tool.",
    ];
    a.extend(extra);
    let (code, d) = live(&a);
    assert_eq!(code, 0, "launch: {d}");
    (
        d["session"].as_str().unwrap().to_string(),
        d["tool_ref"].as_str().unwrap().to_string(),
    )
}

fn tool_listing() -> String {
    let raw = Command::new("claude")
        .args(["agents", "--json", "--all"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&raw.stdout).into_owned()
}

fn run_live(live: Live, store: &Path, repo: &str) {
    assert_eq!(live(&["module", "enable", "--module", "agents"]).0, 0);
    declare(store, "story-writer", "haiku", "low");
    let mut refs = Vec::new();
    let (id, tool_ref) = launch(live, repo, "wake", &[]);
    refs.push(tool_ref.clone());
    let row = until_idle(live, &id);
    println!(
        "1. idle: state {} model_effective {} gap {}",
        row["state"], row["model_effective"], row["model_gap"]
    );
    let model = row["model_effective"].as_str().unwrap();
    println!("   FINDING transcript model read: {model}");

    let (code, d) = live(&["agents", "session", "stop", "--id", &id]);
    println!("2. stop on an idle session: code {code} {d}");
    assert_eq!(code, 0, "stop on an idle session");
    let (_, l) = live(&["agents", "session", "refresh"]);
    println!("   after stop: {l}");

    let (code, d) = live(&[
        "agents",
        "session",
        "resume",
        "--id",
        &id,
        "--prompt",
        "Reply with the single word again. Use no tool.",
    ]);
    println!("3. resume with a positional message: code {code} {d}");
    assert_eq!(code, 0, "resume: {d}");
    let new_ref = d["tool_ref"].as_str().unwrap().to_string();
    refs.push(new_ref.clone());
    println!(
        "   FINDING via: {} (same reference: {})",
        d["via"],
        new_ref == tool_ref
    );
    let row = until_idle(live, &id);
    println!("   after the wake: {} links {}", row["state"], row["links"]);
    let listing = tool_listing();
    let entry = serde_json::from_str::<Json>(&listing)
        .ok()
        .and_then(|l| l.as_array().cloned())
        .and_then(|l| l.into_iter().find(|e| e["id"] == new_ref.as_str()));
    println!("   FINDING the tool's entry now: {entry:?}");
    println!(
        "   FINDING the name and the saved settings are kept (copy case): name {:?}",
        entry.as_ref().map(|e| e["name"].clone())
    );

    let (id2, ref2) = launch(live, repo, "wake-sandbox", &["--sandbox", "yes"]);
    refs.push(ref2);
    let row = until_idle(live, &id2);
    println!(
        "4. --bg with the sandbox: state {} sandbox {}",
        row["state"], row["sandbox"]
    );
    assert!(matches!(
        row["state"].as_str(),
        Some("inactive" | "waiting_permission")
    ));

    for i in [&id, &id2] {
        let _ = live(&["agents", "session", "stop", "--id", i]);
    }
    for r in refs {
        let _ = Command::new("claude").args(["rm", &r]).output();
    }
}
