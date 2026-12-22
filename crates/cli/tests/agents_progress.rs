//! ST-52 T-3: `agents progress list` through the real binary, over a planted store, a planted
//! work item copy and a registered repository (cases 1, 2, 5, 4, 19). The answers (`decide`) are pilot
//! only: tested in-process in `crates/cli/src/wiring/agents_progress_tests.rs`.
mod support;

use std::path::Path;

use anvil_core::{Author, Change, LocalChange, RecordId, Store, ready};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::agents::*;
use support::failure;

fn plant(store: &Path, category: &str, id: &str, field: &str, value: &str) {
    let s = SqliteStore::open(store, &Options::default()).unwrap();
    let record = RecordId {
        module: "agents".into(),
        category: category.into(),
        id: anvil_agents::key::scoped("p", id),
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

fn stories(c: &Ctx) -> Vec<Json> {
    let d = c.ok(&["agents", "progress", "list"]);
    d["stories"].as_array().unwrap().clone()
}

// CTDD: RG-197-8, RG-197-30
#[test]
fn list_merges_the_store_and_the_hand_run_files_cases_1_2_4_5() {
    let c = ctx("progress");
    c.own_repo();
    let home = c.store.parent().unwrap().to_path_buf();
    let rows = ["sheet", "da", "code"].map(|n| {
        let state = if n == "sheet" {
            "to_validate"
        } else {
            "closed"
        };
        serde_json::json!({"name": n, "roles": ["r"], "pilot": true, "state": state, "round": 1})
    });
    let phases = Json::Array(rows.to_vec()).to_string();
    plant(&c.store, "chantier", "st-52", "project", "p");
    plant(&c.store, "chantier", "st-52", "phases", &phases);
    plant(
        &c.store,
        "chantier",
        "st-52",
        "decision",
        "ph-st-52-sheet-1",
    );
    for (id, order, status) in [("T-10", "1", "blocked"), ("T-2", "0", "done")] {
        let key = format!("st-52.{id}");
        for (field, value) in [
            ("project", "p"),
            ("story", "st-52"),
            ("task", id),
            ("order", order),
            ("status", status),
            ("note", "n"),
            ("at", "0"),
            ("started", "0"),
            ("pr", "0"),
        ] {
            plant(&c.store, "story_task", &key, field, value);
        }
    }
    // a copy of the work item with other tasks is never read
    write(
        &home.join("worktrees/st-52/s-1"),
        "ST-52",
        r#"{"phases":{},"tasks":{"T-99":{"status":"done"}}}"#,
    );
    write(
        &c.copy,
        "ST-52",
        r#"{"phases":{"1_story":{"status":"done"}}}"#,
    );
    write(
        &c.copy,
        "ST-60",
        r#"{"current_phase":"2_specs","phases":{"1_story":{"status":"done"},"2_specs":{"status":"pending"}}}"#,
    );
    write(&c.copy, "ST-61", "not json");

    let rows = stories(&c);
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
            Some("sheet"),
            Some("plan"),
            Some("ph-st-52-sheet-1")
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
    assert_eq!(rows[1]["repo"], c.copy());
    assert_eq!(rows[1]["steps"][1]["state"], "in_progress");
    assert_eq!(rows[2]["unreadable"], true);
    assert_eq!(rows[1]["unreadable"], false);
}

// CTDD: RG-197-30
#[test]
fn a_repo_input_is_an_unknown_argument() {
    let c = ctx("progress-input");
    let (code, d) = c.go(&["agents", "progress", "list", "--repo", "/x"]);
    assert_ne!(code, 0, "{d}");
    assert_eq!(failure(&d).2, "unknown_option");
}

// CTDD: RG-197-30
#[test]
fn a_session_reads_the_hand_run_stories_of_its_project_only() {
    use anvil_memory::ops::{self, Ctx as MemCtx};
    let c = ctx("progress-scope");
    c.own_repo();
    let other = c.store.parent().unwrap().join("other");
    std::fs::create_dir_all(&other).unwrap();
    git(&other, &["init", "-q", "-b", "main"]);
    let other = other.display().to_string();
    {
        let clock = anvil_core::SimClock::new(1_800_000_000_000);
        let mem = MemCtx::new(&clock, Author::UiUser, "declare");
        let s = SqliteStore::open(&c.store, &Options::default()).unwrap();
        let repos = [other.clone()];
        ready(ops::set_project(&s, &mem, "q", "employer", &repos)).unwrap();
    }
    write(
        &c.copy,
        "ST-P",
        r#"{"phases":{"1_story":{"status":"done"}}}"#,
    );
    write(
        Path::new(&other),
        "ST-Q",
        r#"{"phases":{"1_story":{"status":"done"}}}"#,
    );
    accept_cards(&c.store, "q");
    let card = anvil_agents::card::card_of("inbox-triager", "q")
        .map(anvil_agents::card::digest)
        .unwrap();
    // sha256 of "tok"
    let digest = "1a7674eb4ee78df7e1ac439a93c3fa8e3c945784d4dec9fd8e3011738b2f1d62";
    for (field, value) in [
        ("chantier", "st-1"),
        ("repo", other.as_str()),
        ("role", "inbox-triager"),
        ("state", "active"),
        ("digest", digest),
        ("card", card.as_str()),
    ] {
        session_field(&c.store, "s-q", field, value);
    }
    let vars = [("ANVIL_SESSION", "s-q"), ("ANVIL_SESSION_TOKEN", "tok")];
    let names = |d: &Json| -> Vec<String> {
        let rows = d["stories"].as_array().unwrap();
        rows.iter()
            .map(|r| r["story"].as_str().unwrap().to_string())
            .collect()
    };
    let (code, mine) = c.with(&["agents", "progress", "list"], &vars);
    assert_eq!(code, 0, "{mine}");
    assert_eq!(names(&mine), ["ST-Q"]);
    assert_eq!(
        names(&c.ok(&["agents", "progress", "list"])),
        ["ST-P", "ST-Q"]
    );
}

fn session_field(store: &Path, id: &str, field: &str, value: &str) {
    let s = SqliteStore::open(store, &Options::default()).unwrap();
    let record = RecordId {
        module: "agents".into(),
        category: "session".into(),
        id: id.into(),
    };
    let lc = LocalChange {
        record,
        change: Change::field(field, value.as_bytes()),
        author: Author::System,
    };
    ready(s.apply_local(NOW + 50_000, &[lc])).expect("plant");
}
