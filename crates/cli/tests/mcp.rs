//! Acceptance of `anvil mcp` through the binary (ST-07 T-6; matrix US-1 to US-5).

mod support;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use anvil_core::Author;
use serde_json::{Value as Json, json};
use support::network::{Mode, Observer};
use support::surfaces::mcp::Client;
use support::*;

type Vars = Vec<(OsString, OsString)>;

fn enabled(tag: &str) -> PathBuf {
    let store = tmp(tag).join("anvil.db");
    cli(&store, &["module", "enable", "--module", "fake-a"]);
    store
}

fn cli(store: &Path, args: &[&str]) -> Run {
    let r = run(&mut on(store, &[], args));
    assert_eq!(r.code, 0, "{args:?}: {}", r.stderr);
    r
}

fn start(store: &Path, vars: &Vars) -> Client {
    let mut c = Client::spawn(&mut on(store, vars, &["mcp"]));
    c.handshake();
    c
}

fn doc(r: &Json) -> &Json {
    &r["structuredContent"]
}

fn error_id(r: &Json) -> (&str, u64) {
    assert_eq!(r["isError"], true, "{r}");
    let e = &doc(r)["error"];
    (
        e["id"].as_str().expect("id"),
        e["code"].as_u64().expect("code"),
    )
}

fn authors(store: &Path) -> Vec<Author> {
    snapshot(store).0.iter().map(|(_, w)| w.author).collect()
}

#[test]
fn initialize_negotiates_and_names_the_server() {
    // US-1: handshake.
    let store = tmp("mcp-init").join("anvil.db");
    let mut c = Client::spawn(&mut on(&store, &[], &["mcp"]));
    let r = c.rpc("initialize", json!({"protocolVersion": "2024-11-05"}));
    assert_eq!(r["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(r["result"]["serverInfo"]["name"], "anvil");
    assert_eq!(r["result"]["capabilities"], json!({"tools": {}}));
    let r = c.rpc("initialize", json!({"protocolVersion": "1999-01-01"}));
    assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(c.rpc("ping", json!({}))["result"], json!({}));
    let (code, rest, _) = c.close();
    assert_eq!((code, rest.as_str()), (0, ""));
}

#[test]
fn list_on_an_absent_store_creates_nothing_and_hides_pilot_and_mcp() {
    // US-1, P-12, INV-ST07-1, INV-ST07-6.
    let store = tmp("mcp-list").join("anvil.db");
    let mut c = start(&store, &vec![]);
    let r = c.rpc("tools/list", json!({}));
    let tools = r["result"]["tools"].as_array().expect("tools");
    let names: Vec<_> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"anvil_module_list"), "{names:?}");
    assert!(
        names
            .iter()
            .all(|n| !n.starts_with("fake") && !n.contains("mcp")),
        "{names:?}"
    );
    let t = tools
        .iter()
        .find(|t| t["name"] == "anvil_module_list")
        .unwrap();
    assert_eq!(t["annotations"]["readOnlyHint"], true);
    assert_eq!(t["inputSchema"]["type"], "object");
    assert!(t["description"].as_str().is_some_and(|d| !d.is_empty()));
    let w = tools
        .iter()
        .find(|t| t["name"] == "anvil_test_write")
        .unwrap();
    assert_eq!(w["annotations"]["readOnlyHint"], false);
    c.close();
    assert!(!store.exists(), "tools/list must not create the store");
    let help = cli(&store, &["--help"]);
    assert!(!help.stdout.contains("mcp"), "{}", help.stdout);
}

#[test]
fn enabled_state_is_read_at_each_request() {
    // US-1, PROP-ST07-2, RG-ST07-2.5: disabled then enabled by the CLI while the server runs.
    let store = tmp("mcp-live").join("anvil.db");
    let mut c = start(&store, &vec![]);
    assert!(!c.tools().iter().any(|t| t == "fake-a_put"));
    let r = c.call("fake-a_put", json!({"key": "k", "value": "v"}));
    assert_eq!(error_id(&r), ("module_not_enabled", 4));
    assert!(
        !store.exists() || snapshot(&store).0.is_empty(),
        "nothing written"
    );
    cli(&store, &["module", "enable", "--module", "fake-a"]);
    assert!(c.tools().iter().any(|t| t == "fake-a_put"));
    assert!(
        !c.tools().iter().any(|t| t == "fake-a_approve"),
        "pilot-only not listed"
    );
    let r = c.call("fake-a_put", json!({"key": "k", "value": "v"}));
    assert_eq!(r["isError"], false, "{r}");
    assert_eq!(doc(&r)["data"], json!({"key": "k", "value": "v"}));
    cli(&store, &["module", "disable", "--module", "fake-a"]);
    assert!(!c.tools().iter().any(|t| t == "fake-a_put"));
    c.close();
}

#[test]
fn pilot_only_by_name_is_refused_unless_the_module_is_disabled() {
    // RG-ST07-2.5, P-11.
    let store = tmp("mcp-pilot").join("anvil.db");
    let mut c = start(&store, &vec![]);
    let r = c.call("fake-a_approve", json!({"key": "k"}));
    assert_eq!(error_id(&r), ("module_not_enabled", 4));
    cli(&store, &["module", "enable", "--module", "fake-a"]);
    let before = snapshot(&store).0.len();
    let r = c.call("fake-a_approve", json!({"key": "k"}));
    assert_eq!(error_id(&r), ("pilot_only", 1));
    assert_eq!(snapshot(&store).0.len(), before, "nothing written");
    c.close();
}

#[test]
fn a_session_cannot_call_the_inbox_gestures() {
    // ST-94: triage, edit, accept, dismiss and delete are pilot gestures.
    let store = tmp("mcp-inbox-pilot").join("anvil.db");
    let mut c = start(&store, &vec![]);
    let before = snapshot(&store).0.len();
    for (tool, args) in [
        ("inbox_triage", json!({"id": "x", "to": "drop"})),
        ("inbox_edit", json!({"id": "x", "text": "t"})),
        ("inbox_accept", json!({"ids": ["x"], "stamps": [1]})),
        ("inbox_dismiss", json!({"ids": ["x"]})),
        ("inbox_delete", json!({"ids": ["x"]})),
    ] {
        let r = c.call(tool, args);
        assert_eq!(error_id(&r), ("pilot_only", 1), "{tool}");
    }
    assert_eq!(snapshot(&store).0.len(), before, "nothing written");
    c.close();
}

#[test]
fn invalid_arguments_are_documents_and_write_nothing() {
    // US-2, INV-ST07-3.
    let store = enabled("mcp-args");
    let before = snapshot(&store).0.len();
    let mut c = start(&store, &vec![]);
    for (args, id) in [
        (
            json!({"key": "k", "value": "v", "bogus": 1}),
            "unknown_option",
        ),
        (json!({"key": "k"}), "missing_option"),
        (json!({"key": "k", "value": 3}), "invalid_value"),
        (json!({"key": "k", "value": null}), "invalid_value"),
        (json!("k"), "invalid_value"),
    ] {
        assert_eq!(error_id(&c.call("fake-a_put", args)), (id, 2));
    }
    assert_eq!(snapshot(&store).0.len(), before);
    c.close();
}

#[test]
fn protocol_errors_and_a_panic_do_not_stop_the_server() {
    // US-2, PROP-ST07-6, JSON-RPC errors.
    let store = enabled("mcp-proto");
    let mut c = start(&store, &vec![]);
    let r = c.rpc("tools/call", json!({"name": "nope", "arguments": {}}));
    assert_eq!(r["error"]["code"], -32602);
    assert_eq!(c.rpc("resources/list", json!({}))["error"]["code"], -32601);
    c.send(&json!(5));
    assert_eq!(c.recv()["error"]["code"], -32600);
    let r = c.call("anvil_test_panic", json!({}));
    assert_eq!(error_id(&r), ("internal_error", 3));
    let r = c.call("anvil_test_noisy", json!({}));
    assert_eq!(r["isError"], false);
    let (code, rest, err) = c.close();
    assert_eq!((code, rest.as_str()), (0, ""));
    assert!(
        err.contains("test.panic") && err.contains("diagnostic"),
        "{err}"
    );
}

#[test]
fn a_line_that_is_not_json_is_a_parse_error_with_a_null_id() {
    let store = tmp("mcp-parse").join("anvil.db");
    let mut c = start(&store, &vec![]);
    c.send_raw("not json");
    let r = c.recv();
    assert_eq!(
        (r["error"]["code"].clone(), r["id"].clone()),
        (json!(-32700), Json::Null)
    );
    assert_eq!(
        c.rpc("ping", json!({}))["result"],
        json!({}),
        "still served"
    );
    c.close();
}

#[test]
fn pipelined_requests_are_answered_in_order_and_see_earlier_writes() {
    // PROP-ST07-3: add then get, written without waiting.
    let store = enabled("mcp-order");
    let mut c = start(&store, &vec![]);
    let put = c.request(
        "tools/call",
        json!({"name": "fake-a_put", "arguments": {"key": "k", "value": "v"}}),
    );
    let get = c.request(
        "tools/call",
        json!({"name": "fake-a_get", "arguments": {"key": "k"}}),
    );
    let list = c.request(
        "tools/call",
        json!({"name": "fake-a_list", "arguments": {}}),
    );
    let (a, b, l) = (c.recv(), c.recv(), c.recv());
    assert_eq!(
        (a["id"].clone(), b["id"].clone(), l["id"].clone()),
        (json!(put), json!(get), json!(list))
    );
    assert_eq!(doc(&b["result"])["data"], json!({"key": "k", "value": "v"}));
    assert_eq!(
        doc(&l["result"])["data"]["entries"],
        json!([{"key": "k", "value": "v"}])
    );
    c.close();
}

#[test]
fn writes_carry_the_assistant_author_and_the_cli_keeps_its_own() {
    // US-3, INV-ST07-4, PROP-ST07-4: delete by MCP, then by the CLI.
    let store = enabled("mcp-author");
    let mut c = start(&store, &vec![]);
    for k in ["a", "b"] {
        c.call("fake-a_put", json!({"key": k, "value": "v"}));
    }
    let n = snapshot(&store).0.len();
    let r = c.call("fake-a_delete", json!({"key": "a"}));
    assert_eq!(r["isError"], false, "{r}");
    c.close();
    let by_mcp = authors(&store).split_off(n);
    assert!(
        !by_mcp.is_empty() && by_mcp.iter().all(|x| *x == Author::Assistant),
        "{by_mcp:?}"
    );
    let m = snapshot(&store).0.len();
    cli(&store, &["fake-a", "delete", "--key", "b"]);
    let by_cli = authors(&store).split_off(m);
    assert!(
        !by_cli.is_empty() && by_cli.iter().all(|x| *x == Author::CliUser),
        "{by_cli:?}"
    );
}

#[test]
fn caller_comes_from_the_environment_only() {
    // US-4, RG-ST07-4.1: set, empty, unset; an argument cannot spoof it.
    let store = enabled("mcp-caller");
    let session = |v: Option<&str>| -> Vars {
        v.map(|v| vec![("ANVIL_SESSION".into(), v.into())])
            .unwrap_or_default()
    };
    for (v, want) in [
        (Some("s-1"), json!({"caller": "s-1"})),
        (Some(""), json!({})),
        (None, json!({})),
    ] {
        let mut c = start(&store, &session(v));
        let r = c.call("anvil_test_caller", json!({}));
        assert_eq!(doc(&r)["data"], want);
        let r = c.call("anvil_test_caller", json!({"caller": "spoof"}));
        assert_eq!(error_id(&r), ("unknown_option", 2));
        c.close();
    }
    let (mut a, mut b) = (
        start(&store, &session(Some("one"))),
        start(&store, &session(Some("two"))),
    );
    assert_eq!(
        doc(&a.call("anvil_test_caller", json!({})))["data"]["caller"],
        "one"
    );
    assert_eq!(
        doc(&b.call("anvil_test_caller", json!({})))["data"]["caller"],
        "two"
    );
    a.close();
    b.close();
}

#[test]
fn signals_are_left_for_the_cli() {
    // INV-ST07-5: calls through MCP neither show nor mark a signal.
    let store = enabled("mcp-signal");
    cli(
        &store,
        &[
            "test",
            "signal",
            "--source",
            "sync",
            "--message",
            "sync failed",
        ],
    );
    let mut c = start(&store, &vec![]);
    c.call("fake-a_list", json!({}));
    c.close();
    let r = cli(&store, &["fake-a", "list"]);
    assert!(r.stderr.contains("sync failed"), "{}", r.stderr);
}

#[test]
fn store_flag_and_environment_locate_the_store() {
    // US-5: `--store`, then `ANVIL_STORE`.
    let store = enabled("mcp-loc");
    let mut c = start(&store, &vec![]);
    assert!(c.tools().iter().any(|t| t == "fake-a_put"));
    c.close();
    let home = store.parent().unwrap();
    let mut cmd = cmd(home, &["mcp"]);
    cmd.env("ANVIL_STORE", &store);
    let mut c = Client::spawn(&mut cmd);
    c.handshake();
    assert!(c.tools().iter().any(|t| t == "fake-a_put"));
    c.close();
}

#[cfg(debug_assertions)]
#[test]
fn a_development_server_refuses_the_default_store() {
    let home = tmp("mcp-dev");
    let mut cmd = cmd(&home, &["mcp"]);
    cmd.env_remove("ANVIL_STORE");
    let mut c = Client::spawn(&mut cmd);
    c.handshake();
    let r = c.call("anvil_test_read", json!({}));
    assert_eq!(doc(&r)["error"]["id"], "store_not_named", "{r}");
    let off = c.call("law_status", json!({}));
    assert_eq!(doc(&off)["error"]["id"], "store_not_named", "{off}");
    c.close();
    let created = std::fs::read_dir(&home).unwrap().count();
    assert_eq!(created, 0, "nothing under HOME");
}

#[test]
fn an_unreadable_store_is_an_error_with_the_cli_id() {
    // US-5, RG-ST07-1.1.
    let store = tmp("mcp-bad").join("anvil.db");
    std::fs::write(&store, "not a store").unwrap();
    let mut c = start(&store, &vec![]);
    let r = c.rpc("tools/list", json!({}));
    assert_eq!(r["error"]["data"]["id"], "storage_corrupted", "{r}");
    c.close();
}

#[test]
fn a_network_action_fails_as_on_the_cli_with_no_attempt_from_the_server() {
    // AC-5.4: under the cut observer, the call is refused as the CLI's and the server opens no socket.
    let store = enabled("mcp-net");
    let o = Observer::start(Mode::Cut);
    let vars = o.env();
    let mut c = start(&store, &vars);
    let r = c.call("fake-a_push", json!({}));
    let via_cli = run(&mut on(&store, &vars, &["fake-a", "push", "--json"]));
    let want = support::doc(&via_cli);
    assert_eq!(doc(&r)["ok"], want["ok"], "{r}");
    assert_eq!(doc(&r)["error"]["id"], want["error"]["id"]);
    c.close();
    let hosts: Vec<_> = o.take();
    assert!(hosts.len() <= 1, "only the action's own attempt: {hosts:?}");
}

#[test]
fn mcp_arguments() {
    // P-14.
    let home = tmp("mcp-argv");
    let help = anvil(&home, &["mcp", "--help"]);
    assert!(
        help.code == 0 && help.stdout.starts_with("Usage: anvil mcp"),
        "{}",
        help.stdout
    );
    for bad in [
        &["mcp", "extra"][..],
        &["mcp", "--json"],
        &["mcp", "--version"],
        &["mcp", "--store"],
    ] {
        let r = anvil(&home, bad);
        assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{bad:?}");
    }
}
#[test]
fn mcp_without_session_is_refused_pilot_only() {
    let store = enabled("mcp-pilot-nosession");
    let mut c = start(&store, &vec![]);
    let r = c.call("fake-a_approve", json!({"key": "k"}));
    assert_eq!(error_id(&r), ("pilot_only", 1));
    c.close();
}

#[test]
fn mcp_with_session_is_refused_pilot_only() {
    let store = enabled("mcp-pilot-session");
    let vars: Vars = vec![("ANVIL_SESSION".into(), "s1".into())];
    let mut c = start(&store, &vars);
    let r = c.call("fake-a_approve", json!({"key": "k"}));
    assert_eq!(error_id(&r), ("pilot_only", 1));
    c.close();
}

/// A tool may hand `SIGTERM` down ignored; the server takes the default back, for itself and
/// for the checks it runs at a hand-over.
#[test]
fn the_server_dies_on_a_term_its_parent_ignored() {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::process::ExitStatusExt;
    use std::process::{Command, Stdio};
    let store = tmp("mcp-term").join("anvil.db");
    let mut child = Command::new("sh")
        .args(["-c", "trap '' TERM; exec \"$0\" mcp --store \"$1\""])
        .arg(env!("CARGO_BIN_EXE_anvil"))
        .arg(&store)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("sh runs");
    let ask = json!({"jsonrpc": "2.0", "id": 1, "method": "ping"});
    writeln!(child.stdin.as_mut().unwrap(), "{ask}").unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.as_mut().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(line.contains("\"id\":1"), "{line}");
    let pid = child.id().to_string();
    assert!(
        Command::new("kill")
            .args(["-TERM", &pid])
            .status()
            .unwrap()
            .success()
    );
    let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut status = child.try_wait().unwrap();
    while status.is_none() && std::time::Instant::now() < end {
        std::thread::sleep(std::time::Duration::from_millis(50));
        status = child.try_wait().unwrap();
    }
    let _ = child.kill();
    let _ = child.wait();
    assert_eq!(status.and_then(|s| s.signal()), Some(15));
}
