//! ST-52 T-3: `agents progress list` through the real binary, over a planted store, a planted
//! work item copy and temp repositories (cases 1, 2, 5, 4, 19). The answers (`decide`) are pilot
//! only: tested in-process in `crates/cli/src/wiring/agents_progress_tests.rs`.
mod support;

use std::path::Path;

use arbitre_core::{Author, Change, LocalChange, RecordId, Store, ready};
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::agents::*;

fn plant(store: &Path, id: &str, field: &str, value: &str) {
    let s = SqliteStore::open(store, &Options::default()).unwrap();
    let record = RecordId {
        module: "agents".into(),
        category: "chantier".into(),
        id: id.into(),
    };
    let change = Change::field(field, value.as_bytes());
    let author = Author::System;
    let lc = LocalChange {
        record,
        change,
        author,
    };
    ready(s.apply_local(NOW + 50_000, &[lc])).expect("plant");
}

fn write(root: &Path, story: &str, text: &str) {
    let d = root.join(".ctdd/stories").join(story);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("state.json"), text).unwrap();
}

fn stories(c: &Ctx, repos: &[&Path]) -> Vec<Json> {
    let mut args = vec!["agents", "progress", "list"];
    let paths: Vec<String> = repos.iter().map(|p| p.display().to_string()).collect();
    for p in &paths {
        args.extend(["--repo", p.as_str()]);
    }
    let d = c.ok(&args);
    d["stories"].as_array().unwrap().clone()
}

#[test]
fn list_merges_the_store_and_the_repository_files_cases_1_2_4_5() {
    let c = ctx("progress");
    let home = c.store.parent().unwrap().to_path_buf();
    let rows = ["story", "specs", "plan", "da"].map(|n| {
        let state = if n == "plan" {
            "to_validate"
        } else if n == "da" {
            "closed"
        } else {
            "validated"
        };
        serde_json::json!({"name": n, "roles": ["r"], "pilot": true, "state": state, "round": 1})
    });
    plant(
        &c.store,
        "st-52",
        "phases",
        &Json::Array(rows.to_vec()).to_string(),
    );
    plant(&c.store, "st-52", "decision", "ph-st-52-plan-1");
    write(
        &home.join("worktrees/st-52/s-1"),
        "ST-52",
        r#"{"phases":{},"tasks":{"T-10":{"status":"blocked","note":"n","at":"t"},"T-2":{"status":"done"}}}"#,
    );
    let repo = home.join("repo");
    write(
        &repo,
        "ST-52",
        r#"{"phases":{"1_story":{"status":"done"}}}"#,
    );
    write(
        &repo,
        "ST-60",
        r#"{"current_phase":"2_specs","phases":{"1_story":{"status":"done"},"2_specs":{"status":"pending"}}}"#,
    );
    write(&repo, "ST-61", "not json");

    let rows = stories(&c, &[&repo]);
    let names: Vec<&str> = rows.iter().map(|r| r["story"].as_str().unwrap()).collect();
    assert_eq!(names, ["st-52", "ST-60", "ST-61"]);
    let r = &rows[0];
    assert_eq!(
        (
            r["source"].as_str(),
            r["current"].as_str(),
            r["waiting"].as_str(),
            r["decision"].as_str()
        ),
        (
            Some("store"),
            Some("plan"),
            Some("plan"),
            Some("ph-st-52-plan-1")
        )
    );
    let tasks: Vec<&str> = r["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(tasks, ["T-2", "T-10"]);
    assert_eq!(r["tasks"][1]["status"], "blocked");
    assert_eq!(rows[1]["source"], "repo");
    assert_eq!(rows[1]["steps"][1]["state"], "in_progress");
    assert_eq!(rows[2]["unreadable"], true);
    assert_eq!(rows[1]["unreadable"], false);
}

#[test]
fn a_relative_repo_is_refused_case_19() {
    let c = ctx("progress-input");
    assert_eq!(
        c.refused(&["agents", "progress", "list", "--repo", "relative"]),
        "input_invalid"
    );
}
