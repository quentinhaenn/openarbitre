//! `diff.verdict.set` and `.list` on the CLI and MCP surfaces (ST-27 T-3; cases 8, 9, 31 and the
//! conformance rows). The serve routes are in `src/serve/tests_verdict.rs`. The stored summary
//! carries no `decisions` until ST-26 PR 4, so `list` ends in `decisions_unavailable` here: the
//! same document on both surfaces is the same refusal.

mod support;

use std::path::{Path, PathBuf};

use arbitre_core::{Author, Change, LocalChange, RecordId, Store, ready};
use arbitre_diff::summary::Summary;
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::{Value as Json, json};
use support::surfaces::mcp::Client;
use support::*;

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const PR: &str = "acme/app#7";

/// A store with `diff` enabled and the summary of `HEAD` stored (no `decisions`).
fn seeded(tag: &str) -> PathBuf {
    let store = support::store(&tmp(tag));
    let r = run(&mut on(
        &store,
        &[],
        &["module", "enable", "--module", "diff"],
    ));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let s = SqliteStore::open(&store, &Options::default()).expect("open");
    let summary = Summary {
        head: HEAD.into(),
        base: "c".repeat(40),
        rules: vec![],
        zones: vec![],
    };
    let local = LocalChange {
        record: RecordId {
            module: "diff".into(),
            category: "summary".into(),
            id: HEAD.into(),
        },
        change: Change::field("body", &summary.to_body()),
        author: Author::System,
    };
    ready(s.apply_local(1_000, &[local])).expect("seed");
    store
}

fn cli(store: &Path, args: &[&str]) -> Run {
    run(&mut on(store, &[], args))
}

fn set_args() -> Vec<&'static str> {
    [
        "diff",
        "verdict",
        "set",
        "--pr",
        PR,
        "--head",
        HEAD,
        "--decision",
        "d",
        "--state",
        "accepted",
        "--json",
    ]
    .into()
}

fn list_args() -> Vec<&'static str> {
    [
        "diff", "verdict", "list", "--pr", PR, "--head", HEAD, "--json",
    ]
    .into()
}

#[test]
fn case08_cli_does_not_offer_set_and_refuses_it_by_name() {
    let store = seeded("v-cli");
    let before = snapshot(&store);
    let help = cli(&store, &["diff", "verdict", "--help"]);
    assert!(
        help.stdout.contains("list") && !help.stdout.contains("set"),
        "{}",
        help.stdout
    );
    let r = cli(&store, &set_args());
    assert_eq!(
        failure(&doc(&r)),
        ("refusal".into(), 1, "pilot_only".into())
    );
    assert_eq!(snapshot(&store), before, "nothing written");
}

#[test]
fn case09_mcp_lists_list_not_set_and_refuses_set_by_name() {
    let store = seeded("v-mcp");
    let before = snapshot(&store);
    let mut c = Client::spawn(&mut on(&store, &[], &["mcp"]));
    c.handshake();
    let tools = c.tools();
    assert!(tools.iter().any(|t| t == "diff_verdict_list"), "{tools:?}");
    assert!(!tools.iter().any(|t| t == "diff_verdict_set"), "{tools:?}");
    let args = json!({"pr": PR, "head": HEAD, "decision": "d", "state": "accepted"});
    let r = c.call("diff_verdict_set", args);
    assert_eq!(r["isError"], true, "{r}");
    assert_eq!(r["structuredContent"]["error"]["id"], "pilot_only");
    c.close();
    assert_eq!(snapshot(&store), before, "nothing written");
}

#[test]
fn case31_list_is_the_same_document_on_cli_and_mcp_and_writes_nothing() {
    let store = seeded("v-list");
    let before = snapshot(&store);
    let r = cli(&store, &list_args());
    let on_cli: Json = doc(&r);
    let mut c = Client::spawn(&mut on(&store, &[], &["mcp"]));
    c.handshake();
    let r = c.call("diff_verdict_list", json!({"pr": PR, "head": HEAD}));
    assert_eq!(r["structuredContent"], on_cli);
    c.close();
    assert_eq!(failure(&on_cli).2, "decisions_unavailable");
    assert_eq!(snapshot(&store), before, "INV-166");
}

#[test]
fn the_pilot_action_list_names_set_and_not_list() {
    let store = seeded("v-pilot");
    let r = cli(&store, &["test", "pilot-actions", "--json"]);
    let names = success(&doc(&r))["names"].clone();
    let names: Vec<&str> = names
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Json::as_str)
        .collect();
    assert!(names.contains(&"diff.verdict.set"), "{names:?}");
    assert!(!names.contains(&"diff.verdict.list"), "{names:?}");
}
