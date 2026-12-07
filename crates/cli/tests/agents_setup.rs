//! ST-78 RG-78-3: a proven session of role `setup` reaches six actions through `arbitre mcp`, and
//! only those (deny by default). The launch, trust and confinement are in the unit tests of
//! `agents_setup.rs` and in `agents_setup_live.rs`.
mod support;

use arbitre_core::{Author, Change, LocalChange, RecordId, Store, ready};
use serde_json::{Value as Json, json};
use support::memory::*;
use support::surfaces::mcp::Client;
use support::*;

/// What the pilot's setup start stores on the session record, here by hand: the role.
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

fn client(f: &Fx, id: &str, token: &str) -> Client {
    let vars = [("ARBITRE_SESSION", id), ("ARBITRE_SESSION_TOKEN", token)];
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
fn a_setup_session_reaches_the_allowed_actions_and_nothing_else() {
    let f = fx("setup-gate");
    let (session, token) = f.launch("c0");
    let epic = json!({"name": "e", "title": "t", "milestone": "m", "repo": f.c.copy(), "story": ["A-1=a"]});
    let assert = json!({"kinds": ["finding"], "statement": "x"});
    let launch = json!({"chantier": "c1", "repo": f.c.copy(), "role": "story-writer"});

    // any other role: the same calls pass the gate (and meet their own rules)
    let mut c = client(&f, &session, &token);
    assert_eq!(id(&c.call("agents_epic_list", json!({}))), None);
    drop(c);

    set_role(&f, &session, "setup");
    let mut c = client(&f, &session, &token);
    for (tool, args) in [
        ("agents_epic_open", &epic),
        ("agents_epic_list", &json!({})),
        ("arbitre_memory_assert", &assert),
        ("agents_session_launch", &launch),
        ("agents_session_list", &json!({})),
    ] {
        let r = c.call(tool, args.clone());
        assert_eq!(id(&r), Some("setup_forbidden"), "{tool}: {r}");
    }
    for (tool, args) in [
        ("arbitre_memory_search", json!({"words": "x"})),
        ("arbitre_project_list", json!({})),
        ("arbitre_memory_vocabulary", json!({})),
    ] {
        let r = c.call(tool, args);
        assert_eq!(id(&r), None, "{tool}: {r}");
    }
    // the epic was not declared
    let (_, listed) = f.c.go(&["agents", "epic", "list"]);
    assert_eq!(listed["epics"], json!([]), "{listed}");
}
