//! ST-216 T-18: live run of the recovery path (S4, R3). It kills a real `serve` while it launches
//! a real Claude Code session, kills the session, restarts `serve`, makes the tool list unreadable
//! for 5 minutes, declares the session lost then ended, then resumes.
//!
//! PAID and slow: needs the pilot's go (PD-4), one run by hand on a calm machine:
//! `ANVIL_LIVE_PAID=1 cargo test -p anvil --all-features --test agents_recovery_live -- --ignored --nocapture`
//! on a scratch repository outside the working copy (`$ANVIL_LIVE_DIR`, default
//! `$HOME/Documents/anvil-live/recovery`) that the tool trusts. Not yet run: the evidence block of
//! `.ctdd/stories/ST-216/07_review.md` is written after the run.
mod support;

use std::ffi::OsString;
use std::path::Path;
use std::process::{Child, Command};
use std::time::Duration;

use serde_json::Value as Json;
use support::*;

#[path = "support/mvp_store_snapshot.rs"]
mod snapshot;

const COST: &str = "one real haiku session plus a resume, $0.05 cap each ($0.10 total)";

/// Pins every phase role of the planted item to haiku, low effort (pilot: cheapest model, PD-4).
fn pin_haiku(store: &Path) {
    let s = anvil_sqlite::SqliteStore::open(store, &anvil_sqlite::Options::default()).unwrap();
    let roles = [
        "planner",
        "story-writer",
        "specificateur",
        "architecte",
        "codeur",
        "reviewer",
    ];
    let lcs: Vec<anvil_core::LocalChange> = roles
        .iter()
        .flat_map(|r| {
            [("model", "haiku"), ("effort", "low"), ("set_at", "1")].map(|(k, v)| {
                anvil_core::LocalChange {
                    record: anvil_core::RecordId {
                        module: "agents".into(),
                        category: "role".into(),
                        id: (*r).into(),
                    },
                    change: anvil_core::Change::field(k, v.as_bytes()),
                    author: anvil_core::Author::System,
                }
            })
        })
        .collect();
    anvil_core::ready(anvil_core::Store::apply_local(&s, 1, &lcs)).expect("role");
}

/// The paid gate: runs only with `ANVIL_LIVE_PAID=1`; the refusal names the cost.
fn paid_gate(var: Option<&str>) -> Result<(), String> {
    match var {
        Some("1") => Ok(()),
        _ => Err(format!(
            "PAID run ({COST}): set ANVIL_LIVE_PAID=1 with the pilot's go"
        )),
    }
}

#[test]
fn live_test_refuses_to_start_without_anvil_live_paid() {
    let e = paid_gate(None).unwrap_err();
    assert!(e.contains("PAID") && e.contains("$0.10"), "{e}");
    assert!(paid_gate(Some("0")).is_err());
    assert!(paid_gate(Some("1")).is_ok());
}

fn run_untimed(c: &mut Command) -> Run {
    let out = c.output().unwrap();
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn serve(store: &Path, vars: &[(OsString, OsString)]) -> Child {
    on(store, vars, &["serve", "--port", "0"]).spawn().unwrap()
}

fn kill9(c: &mut Child) {
    let _ = Command::new("kill")
        .args(["-9", &c.id().to_string()])
        .status();
    let _ = c.wait();
}

#[test]
#[ignore = "live agent, ST-216"]
fn a_killed_session_and_serve_are_recovered_then_resumed() {
    paid_gate(std::env::var("ANVIL_LIVE_PAID").ok().as_deref()).unwrap();
    let home = std::env::var("HOME").unwrap();
    let parent = std::env::var("ANVIL_LIVE_DIR").unwrap_or(format!("{home}/Documents/anvil-live"));
    let repo = Path::new(&parent).join("recovery");
    assert!(
        repo.join(".git").exists(),
        "scratch repository missing: {repo:?}"
    );
    let root = std::env::temp_dir().join(format!("anvil-live-recovery-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let store = root.join("anvil.db");
    let vars: Vec<(OsString, OsString)> = vec![
        ("ANVIL_CLAUDE_BUDGET_USD".into(), "0.05".into()),
        ("HOME".into(), home.clone().into()),
    ];
    // unreadable tool list: the adapter's binary-path override points at a failing command
    let blind: Vec<(OsString, OsString)> =
        [vars.clone(), vec![("ANVIL_CLAUDE".into(), "false".into())]].concat();
    let go = |v: &[(OsString, OsString)], args: &[&str]| -> (i32, Json) {
        let args = [args, &["--json"]].concat();
        let r = run_untimed(&mut on(&store, v, &args));
        let d = doc(&r);
        (r.code, if r.code == 0 { success(&d) } else { d })
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_eq!(go(&vars, &["module", "enable", "--module", "agents"]).0, 0);
        {
            let s =
                anvil_sqlite::SqliteStore::open(&store, &anvil_sqlite::Options::default()).unwrap();
            snapshot::plant_items_at(&s, "p", "s2", repo.to_str().unwrap());
        }
        pin_haiku(&store);
        let item = "at-10";
        let row = |v: &[(OsString, OsString)]| -> Json {
            let (_, l) = go(v, &["agents", "session", "list", "--project", "p"]);
            l["sessions"]
                .as_array()
                .unwrap()
                .last()
                .cloned()
                .unwrap_or(Json::Null)
        };
        // (1)-(2) the start reconcile of a real serve launches; kill it, then the session
        let mut s1 = serve(&store, &vars);
        std::thread::sleep(Duration::from_secs(3));
        kill9(&mut s1);
        println!("after kill: {}", row(&vars));
        // (3)-(4) restart: the start reconcile handles the record
        let mut s2 = serve(&store, &vars);
        std::thread::sleep(Duration::from_secs(20));
        let after = row(&vars);
        println!("after restart: {after}");
        assert!(
            matches!(after["lifecycle"].as_str(), Some("lost" | "running")),
            "{after}"
        );
        // unreadable list for 5 minutes after one good read, then declare lost and ended
        go(&vars, &["agents", "session", "refresh"]);
        // the serve polls every P_SESSION_SECS and would renew the observation: stop it first
        kill9(&mut s2);
        std::thread::sleep(Duration::from_secs(301));
        go(&blind, &["agents", "session", "refresh"]);
        let id = after["id"].as_str().unwrap().to_string();
        if after["lifecycle"] == "running" {
            assert_eq!(row(&blind)["observation"], "unavailable");
            let (c, d) = go(
                &blind,
                &[
                    "agents",
                    "session",
                    "declare-lost",
                    "--id",
                    &id,
                    "--confirm",
                    "true",
                ],
            );
            assert_eq!(c, 0, "declare-lost: {d}");
        }
        let (c, d) = go(
            &vars,
            &[
                "agents",
                "session",
                "declare-ended",
                "--id",
                &id,
                "--confirm",
                "true",
            ],
        );
        assert_eq!(c, 0, "declare-ended: {d}");
        assert_eq!(row(&vars)["lifecycle"], "ended");
        // (5)-(6) resume: a new attempt, the old session fenced
        // `rev` is required of a pilot write (RG-208-7); `cites` defaults to none
        let (_, shown) = go(
            &vars,
            &[
                "agents",
                "chantier",
                "show",
                "--chantier",
                item,
                "--project",
                "p",
            ],
        );
        let rev = shown["rev"].as_i64().unwrap().to_string();
        let (c, d) = go(
            &vars,
            &[
                "agents",
                "chantier",
                "decide",
                "--chantier",
                item,
                "--project",
                "p",
                "--option",
                "resume",
                "--rev",
                &rev,
            ],
        );
        assert_eq!(c, 0, "resume: {d}");
        std::thread::sleep(Duration::from_secs(20));
        let (_, l) = go(&vars, &["agents", "session", "list", "--project", "p"]);
        println!("after resume: {l}");
        let old = l["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id.as_str())
            .unwrap();
        assert_eq!(old["fenced"], true, "{old}");
    }));
    let _ = std::fs::remove_dir_all(&root);
    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}
