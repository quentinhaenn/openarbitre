//! ST-251 T-5: the local contract run of the Vibe adapter. It starts real sessions (cheapest
//! Mistral model, low effort) in a scratch repository and a temporary store, both created and
//! removed by the test, reads a session's result, resumes it and stops another mid-run. Run by
//! hand, never in CI:
//! `cargo test -p anvil --all-features --test agents_vibe_live -- --ignored --nocapture`.
//! Needs a Mistral Vibe login; the poll reads both tools, so `claude` must answer too. Vibe
//! needs no trust step.
mod support;

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::Value as Json;
use support::agents::*;
use support::*;

/// The mandate of the first session, word for word.
const PROMPT: &str = "Create the file hello.txt holding the single word anvil, commit it with git add then git commit -m hello (two calls), then answer with the single word done.";

#[test]
#[ignore = "ST-251: local, needs a Mistral Vibe login"]
fn a_real_vibe_session_does_its_mandate_and_gives_its_result() {
    scratch(run_live);
}

/// `run` against a scratch repository and store, both created here and removed afterwards.
fn scratch(run: fn(Live, &Path, &str)) {
    let home = std::env::var("HOME").unwrap();
    let root = tmp("vibe-live");
    let repo = root.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&repo, &["config", k, v]);
    }
    // a long command of the closed list, for the stop
    std::fs::write(repo.join("Makefile"), "wait-st251:\n\ttail -f Makefile\n").unwrap();
    git(&repo, &["add", "Makefile"]);
    git(&repo, &["commit", "-q", "-m", "one"]);
    // The store, the copies and the session files live in the same directory, removed at the end.
    let (store, repo_s) = (root.join("anvil.db"), repo.to_str().unwrap().to_string());
    let vars: Vec<(OsString, OsString)> = vec![("HOME".into(), home.into())];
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
    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}

/// Polls `refresh` then `list` until `done` holds of the session's row; panics with the last
/// row after `secs`.
fn until(live: Live, id: &str, secs: u64, done: impl Fn(&Json) -> bool) -> Json {
    let start = Instant::now();
    let mut last = Json::Null;
    let mut seen = (String::new(), String::new());
    while start.elapsed() < Duration::from_secs(secs) {
        let (code, r) = live(&["agents", "session", "refresh"]);
        assert_eq!(code, 0, "refresh: {r}");
        let (_, l) = live(&["agents", "session", "list"]);
        let row = match l["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"].as_str() == Some(id))
        {
            Some(r) => r.clone(),
            None => panic!("no row of {id} in {l}"),
        };
        let now = (
            row["state"].as_str().unwrap_or("").to_string(),
            row["run_end"].as_str().unwrap_or("").to_string(),
        );
        if now != seen {
            println!("{:?}: state {} run_end {}", start.elapsed(), now.0, now.1);
            seen = now;
        }
        last = row.clone();
        if done(&row) {
            return row;
        }
        std::thread::sleep(Duration::from_secs(3));
    }
    panic!("not settled within {secs}s: {last}");
}

/// The processes that run the second session's long command, empty when none.
fn tail_pids() -> String {
    let out = Command::new("pgrep")
        .args(["-f", "^(make wait-st251|tail -f Makefile)"])
        .output()
        .expect("pgrep");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn run_live(live: Live, store: &Path, repo: &str) {
    assert_eq!(live(&["module", "enable", "--module", "agents"]).0, 0);
    // ST-134: a launch needs a project that owns the repository; RG-192-10: the role's card
    // accepted for it. The declaration mirrors the live test of Claude; the launch carries
    // its own model and effort (RG-2).
    own_repo(store, repo);
    accept_cards(store, "p");
    declare(store, "story-writer", "mistral-5-0-nano", "low");

    // 1. the mandate: a file, its commit, an answer
    let (code, d) = live(&[
        "agents",
        "session",
        "launch",
        "--chantier",
        "vibe-live",
        "--repo",
        repo,
        "--role",
        "story-writer",
        "--model",
        "mistral-5-0-nano",
        "--effort",
        "low",
        "--prompt",
        PROMPT,
    ]);
    assert_eq!(code, 0, "launch: {d}");
    println!("launch: {d}");
    let id = d["session"].as_str().unwrap().to_string();

    until(live, &id, 180, |r| r["run_end"].as_str() != Some("working"));
    let (code, d) = live(&["agents", "session", "result", "--id", &id]);
    assert_eq!(code, 0, "result: {d}");
    println!("result after the first run: {d}");
    assert_eq!(d["tool"].as_str(), Some("vibe"), "{d}");
    assert_eq!(d["end"].as_str(), Some("finished"), "{d}");
    assert!(
        d["answer"]
            .as_str()
            .is_some_and(|a| a.to_lowercase().contains("done")),
        "{d}"
    );
    assert_eq!(d["runs"].as_i64(), Some(1), "{d}");
    assert!(d["tokens_in"].as_i64().is_some_and(|n| n > 0), "{d}");
    assert!(d["ran_ms"].as_i64().is_some_and(|n| n > 0), "{d}");
    assert_eq!(d["handed_over"].as_bool(), Some(false), "{d}");
    let (head, base) = (
        d["head"].as_str().unwrap_or(""),
        d["base"].as_str().unwrap_or(""),
    );
    assert!(!head.is_empty() && head != base, "{d}");
    assert_eq!(d["clean"].as_bool(), Some(true), "{d}");
    let hello = std::fs::read_to_string(Path::new(d["copy"].as_str().unwrap()).join("hello.txt"))
        .expect("hello.txt in the copy");
    assert!(hello.contains("anvil"), "{hello:?}");

    // 2. the resume: a stopped session only (RG-ST38b-2.2), as agents_wake_live.rs does
    let (code, d) = live(&["agents", "session", "stop", "--id", &id]);
    assert_eq!(code, 0, "stop before the resume: {d}");
    let (code, d) = live(&[
        "agents",
        "session",
        "resume",
        "--id",
        &id,
        "--prompt",
        "Call the tool mcp__anvil__agents_report once with chantier `vibe-live` and point [\"live=hello read\"]. Then answer with the content of hello.txt only.",
    ]);
    assert_eq!(code, 0, "resume: {d}");
    println!("resume: {d}");

    until(live, &id, 180, |r| r["run_end"].as_str() != Some("working"));
    let (code, d) = live(&["agents", "session", "result", "--id", &id]);
    assert_eq!(code, 0, "result after the resume: {d}");
    println!("result after the resume: {d}");
    assert_eq!(d["runs"].as_i64(), Some(2), "{d}");
    assert!(
        d["answer"].as_str().is_some_and(|a| a.contains("anvil")),
        "{d}"
    );

    // the session reached Anvil's own tools with its identity: it returned something
    assert_eq!(d["handed_over"].as_bool(), Some(true), "{d}");

    // 3. the stop: a second session interrupted mid-run, no child left
    let (code, d) = live(&[
        "agents",
        "session",
        "launch",
        "--chantier",
        "vibe-stop",
        "--repo",
        repo,
        "--role",
        "story-writer",
        "--model",
        "mistral-5-0-nano",
        "--effort",
        "low",
        "--prompt",
        "Run the shell command `make wait-st251` once, in the foreground, and answer with its output.",
    ]);
    assert_eq!(code, 0, "second launch: {d}");
    println!("second launch: {d}");
    let id2 = d["session"].as_str().unwrap().to_string();

    until(live, &id2, 60, |r| {
        r["run_end"].as_str() == Some("working")
            && r["state"].as_str() == Some("active")
            && !tail_pids().is_empty()
    });
    let (code, d) = live(&["agents", "session", "stop", "--id", &id2]);
    assert_eq!(code, 0, "stop: {d}");
    println!("stop: {d}");

    let row = until(live, &id2, 30, |r| r["run_end"].as_str() != Some("working"));
    assert_eq!(row["state"].as_str(), Some("stopped"), "{row}");
    assert_eq!(row["run_end"].as_str(), Some("interrupted"), "{row}");
    let left = tail_pids();
    assert!(left.is_empty(), "a child of the run is left: {left}");

    let (code, d) = live(&["agents", "session", "result", "--id", &id2]);
    assert_eq!(code, 0, "result of the stopped session: {d}");
    println!("result of the stopped session: {d}");
    assert_eq!(d["end"].as_str(), Some("interrupted"), "{d}");
}
