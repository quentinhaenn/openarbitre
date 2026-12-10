//! ST-94 RG-94-7: a proven session of role `inbox-triager` reaches `inbox.list` and `inbox.propose`
//! through `arbitre mcp`, and only those; no other session proposes. The launch is in the unit
//! tests of `agents_triage_tests.rs`.
mod support;

use arbitre_core::{Author, Change, LocalChange, RecordId, Store, ready};
use serde_json::{Value as Json, json};
use support::memory::*;
use support::surfaces::mcp::Client;
use support::*;

fn set_role(f: &Fx, session: &str, role: &str) {
    let lc = LocalChange {
        record: RecordId {
            module: "agents".into(),
            category: "session".into(),
            id: session.into(),
        },
        change: Change::field("role", role.as_bytes()),
        author: Author::System,
    };
    ready(f.store().apply_local(1, &[lc])).expect("role");
}

fn client(f: &Fx, vars: &[(&str, &str)]) -> Client {
    let vars: Vec<_> = vars
        .iter()
        .map(|(k, v)| ((*k).into(), (*v).into()))
        .collect();
    let mut c = Client::spawn(&mut on(&f.c.store, &vars, &["mcp"]));
    c.handshake();
    c
}

fn id(r: &Json) -> Option<&str> {
    r["structuredContent"]["error"]["id"].as_str()
}

#[test]
fn a_triager_reaches_four_actions_and_no_other_session_proposes() {
    let f = fx("triage-gate");
    let (session, token) = f.launch("c0");
    let added = f.c.ok(&["inbox", "add", "--text", "slow search"]);
    let note = added["id"].as_str().expect("id").to_string();
    let propose = json!({"id": note, "to": "backlog", "text": "Search is slow"});
    let who = [
        ("ARBITRE_SESSION", session.as_str()),
        ("ARBITRE_SESSION_TOKEN", token.as_str()),
    ];

    // a plain session: it keeps inbox.list and is refused inbox.propose
    let mut c = client(&f, &who);
    assert_eq!(id(&c.call("inbox_list", json!({}))), None);
    assert_eq!(
        id(&c.call("inbox_propose", propose.clone())),
        Some("triage_forbidden")
    );
    drop(c);

    // a setup session keeps its own refusal
    set_role(&f, &session, "setup");
    let mut c = client(&f, &who);
    assert_eq!(
        id(&c.call("inbox_propose", propose.clone())),
        Some("setup_forbidden")
    );
    drop(c);

    // the triager: four actions, nothing else
    set_role(&f, &session, "inbox-triager");
    let mut c = client(&f, &who);
    assert_eq!(id(&c.call("inbox_list", json!({}))), None);
    for tool in ["agents_epic_list", "agents_progress_list"] {
        let r = c.call(tool, json!({}));
        assert_ne!(id(&r), Some("triage_forbidden"), "{tool}: {r}");
    }
    for (tool, args) in [
        ("inbox_add", json!({"text": "x"})),
        ("agents_setup_show", json!({"project": "p"})),
    ] {
        let r = c.call(tool, args);
        assert_eq!(id(&r), Some("triage_forbidden"), "{tool}: {r}");
    }
    // the pilot gestures are refused before the gate
    for (tool, args) in [
        ("inbox_edit", json!({"id": note, "text": "x"})),
        ("inbox_triage", json!({"id": note, "to": "drop"})),
        ("inbox_accept", json!({"ids": [note], "stamps": [1]})),
        ("inbox_dismiss", json!({"ids": [note]})),
        ("inbox_delete", json!({"ids": [note]})),
    ] {
        let r = c.call(tool, args);
        assert_eq!(id(&r), Some("pilot_only"), "{tool}: {r}");
    }
    let r = c.call("inbox_propose", propose.clone());
    assert_eq!(id(&r), None, "{r}");
    assert_eq!(r["structuredContent"]["data"]["proposal_to"], "backlog");
    assert_eq!(
        r["structuredContent"]["data"]["proposal_by"],
        session.as_str()
    );
    drop(c);

    // the pilot (no session) proposes too; the note itself never changed
    let mut c = client(&f, &[]);
    assert_eq!(id(&c.call("inbox_propose", propose)), None);
    let listed = f.c.ok(&["inbox", "list"]);
    let row = &listed["frictions"][0];
    assert_eq!(
        (&row["status"], &row["text"]),
        (&json!("new"), &json!("slow search"))
    );
}

#[test]
fn the_cli_confines_a_session_like_mcp() {
    let f = fx("triage-cli");
    let (session, token) = f.launch("c0");
    let vars: Vec<(std::ffi::OsString, std::ffi::OsString)> = vec![
        ("ARBITRE_SESSION".into(), session.as_str().into()),
        ("ARBITRE_SESSION_TOKEN".into(), token.as_str().into()),
    ];
    let add = ["inbox", "add", "--text", "x", "--json"];
    for (role, want) in [
        ("inbox-triager", "triage_forbidden"),
        ("setup", "setup_forbidden"),
    ] {
        set_role(&f, &session, role);
        let r = run(&mut on(&f.c.store, &vars, &add));
        assert_eq!(r.code, 1, "{role}: {}", r.stdout);
        assert_eq!(failure(&doc(&r)).2, want, "{role}");
    }
    let r = run(&mut on(&f.c.store, &[], &add));
    assert_eq!(r.code, 0, "{}", r.stdout);
}
