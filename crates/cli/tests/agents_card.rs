//! ST-192 T-2 (PR 1): role cards through the real binary: `tools/list` of a proven session, the
//! card gate on calls, the launch stamp, `agents.card.list`. Acceptance (`pilot_only`) is in
//! `src/wiring/agents_card_tests.rs`; the launch gate in `agents_session.rs` and `project.rs`.
mod support;

use anvil_agents::card::{CARDS, RoleCard, card_of, digest};
use serde_json::{Value as Json, json};
use support::agents::{field_of, plant_card};
use support::memory::*;
use support::surfaces::gui::{Server, send};
use support::surfaces::{Env, mcp::Client};
use support::*;

fn client(f: &Fx, id: &str, token: &str, extra: &[(&str, &str)]) -> Client {
    let mut vars: Vec<(std::ffi::OsString, std::ffi::OsString)> = vec![
        ("ANVIL_SESSION".into(), id.into()),
        ("ANVIL_SESSION_TOKEN".into(), token.into()),
    ];
    vars.extend(extra.iter().map(|(k, v)| ((*k).into(), (*v).into())));
    let mut c = Client::spawn(&mut on(&f.c.store, &vars, &["mcp"]));
    c.handshake();
    c
}

fn anonymous(f: &Fx) -> Client {
    let mut c = Client::spawn(&mut on(&f.c.store, &[], &["mcp"]));
    c.handshake();
    c
}

fn id(r: &Json) -> Option<&str> {
    r["structuredContent"]["error"]["id"].as_str()
}

fn message(r: &Json) -> &str {
    r["structuredContent"]["error"]["message"]
        .as_str()
        .unwrap_or("")
}

/// `tools/list` names, in the order the server gives them.
fn listed(c: &mut Client) -> Vec<String> {
    let r = c.rpc("tools/list", json!({}));
    r["result"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("{r}"))
        .iter()
        .map(|t| t["name"].as_str().expect("name").to_string())
        .collect()
}

fn tool(action: &str) -> String {
    action.replace('.', "_")
}

/// The card's actions as tool names, those of the modules in `off` left out.
fn visible(card: &RoleCard, off: &[&str]) -> Vec<String> {
    card.actions
        .iter()
        .filter(|a| !off.contains(&a.split('.').next().unwrap()))
        .map(|a| tool(a))
        .collect()
}

const OFF: [&str; 4] = ["code", "law", "diff", "prs"];

/// A launched session with the record of `role` (and `orchestrates` when given).
fn session_as(f: &Fx, chantier: &str, role: &str, orchestrates: &str) -> (String, String) {
    let (s, t) = f.launch(chantier);
    f.set_role(&s, role);
    if !orchestrates.is_empty() {
        f.set_field(&s, "orchestrates", orchestrates);
    }
    let stamp = card_of(role, orchestrates).map(digest).unwrap_or_default();
    f.set_field(&s, "card", &stamp);
    (s, t)
}

// CTDD: INV-02, RG-192-6
#[test]
fn a_proven_session_lists_exactly_its_cards_actions_in_card_order() {
    let f = fx("card-list");
    for (n, role) in ["story-writer", "setup", "inbox-triager", "reviewer"]
        .iter()
        .enumerate()
    {
        let (s, t) = session_as(&f, &format!("c{n}"), role, "");
        let want = visible(card_of(role, "").unwrap(), &OFF);
        let got = listed(&mut client(&f, &s, &t, &[]));
        assert_eq!(got, want, "{role}");
        assert!(!got.contains(&"agents_card_accept".to_string()));
    }
    // an enabled module's actions appear, at their place in the card
    for m in ["code", "law"] {
        f.c.ok(&["module", "enable", "--module", m]);
    }
    let (s, t) = session_as(&f, "c9", "story-writer", "");
    let got = listed(&mut client(&f, &s, &t, &[]));
    assert_eq!(
        got,
        visible(card_of("story-writer", "").unwrap(), &["diff", "prs"])
    );
    assert!(got.contains(&"law_status".to_string()));
    assert!(got.contains(&"code_symbol".to_string()));
}

// CTDD: RG-192-6
#[test]
fn the_orchestrator_and_my_agent_list_their_own_cards() {
    let f = fx("card-list-orch");
    let (o, to) = session_as(&f, "c0", "orchestrator", "acme");
    let (m, tm) = session_as(&f, "c1", "orchestrator", "my:agent");
    let orch = listed(&mut client(&f, &o, &to, &[]));
    let mine = listed(&mut client(&f, &m, &tm, &[]));
    assert_eq!(
        orch,
        visible(card_of("orchestrator", "acme").unwrap(), &OFF)
    );
    assert_eq!(
        mine,
        visible(card_of("orchestrator", "my:agent").unwrap(), &OFF)
    );
    assert!(
        orch.contains(&"agents_session_launch".to_string()),
        "D-9: the orchestrator launches"
    );
    assert!(!mine.contains(&"agents_session_launch".to_string()));
}

// CTDD: RG-192-6
#[test]
fn the_pilot_and_an_unproven_caller_see_what_they_saw_and_a_session_without_a_card_sees_nothing() {
    let f = fx("card-list-open");
    let every = listed(&mut anonymous(&f));
    assert!(every.len() > 80, "{}", every.len());
    for kept in ["inbox_list", "agents_epic_open", "agents_card_list"] {
        assert!(every.contains(&kept.to_string()), "{kept}");
    }
    assert!(
        !every.contains(&"agents_card_accept".to_string()),
        "pilot-only stays hidden"
    );
    // an identity no session started is as unproven as none
    let nobody = listed(&mut client(&f, "nobody", "x", &[]));
    assert_eq!(nobody, every);
    // a proven session whose role has no card sees nothing and may call nothing
    let (s, t) = session_as(&f, "c0", "developer", "");
    let mut c = client(&f, &s, &t, &[]);
    assert_eq!(listed(&mut c), Vec::<String>::new());
    let r = c.call("inbox_list", json!({}));
    assert_eq!(id(&r), Some("role_has_no_card"), "{r}");
    assert_eq!(message(&r), "no role card for developer");
}

// CTDD: REF-03, RG-192-7
#[test]
fn a_call_outside_the_card_is_refused_before_the_handler_with_the_cards_id() {
    let f = fx("card-call");
    let (s, t) = session_as(&f, "c0", "story-writer", "");
    let mut c = client(&f, &s, &t, &[]);
    let r = c.call("inbox_list", json!({}));
    assert_eq!(id(&r), Some("role_forbidden"), "{r}");
    assert_eq!(
        message(&r),
        "a session of role story-writer may not call inbox.list"
    );
    let launch = json!({"chantier": "c1", "repo": f.c.copy(), "role": "story-writer"});
    let r = c.call("agents_session_launch", launch.clone());
    assert_eq!(id(&r), Some("role_forbidden"), "{r}");
    // an action of the card reaches its handler
    let r = c.call("anvil_kg_search", json!({"words": "x"}));
    assert_eq!(id(&r), None, "{r}");
    drop(c);
    // setup and the triager keep their own ids and wording
    f.set_role(&s, "setup");
    let r = client(&f, &s, &t, &[]).call("inbox_list", json!({}));
    assert_eq!(
        (id(&r), message(&r)),
        (
            Some("setup_forbidden"),
            "a setup session may not call inbox.list"
        )
    );
    f.set_role(&s, "inbox-triager");
    let r = client(&f, &s, &t, &[]).call("agents_epic_open", json!({"name": "e", "title": "t", "milestone": "m", "repo": f.c.copy(), "story": ["A-1=a"]}));
    assert_eq!(
        (id(&r), message(&r)),
        (
            Some("triage_forbidden"),
            "a triager may not call agents.epic.open"
        )
    );
}

// CTDD: REF-03, RG-192-7
#[test]
fn the_orchestrator_launches_and_my_agent_may_not() {
    let f = fx("card-orch-launch");
    let fake = [
        ("ANVIL_CLAUDE", f.bin.as_str()),
        ("FAKE_CLAUDE_DIR", f.dir.to_str().unwrap()),
    ];
    let launch = json!({"chantier": "c9", "repo": f.c.copy(), "role": "story-writer"});
    let (o, to) = session_as(&f, "c0", "orchestrator", "acme");
    let r = client(&f, &o, &to, &fake).call("agents_session_launch", launch.clone());
    assert_eq!(
        id(&r),
        None,
        "D-9: the orchestrator card keeps agents.session.launch: {r}"
    );
    let (m, tm) = session_as(&f, "c1", "orchestrator", "my:agent");
    let r = client(&f, &m, &tm, &fake).call("agents_session_launch", launch);
    assert_eq!(id(&r), Some("role_forbidden"), "{r}");
    assert_eq!(
        message(&r),
        "a session of role my-agent may not call agents.session.launch"
    );
}

// CTDD: RG-192-7
#[test]
fn a_wrong_token_is_an_identity_mismatch_for_any_action_outside_the_claimed_card() {
    let f = fx("card-mismatch");
    let (s, _) = session_as(&f, "c0", "story-writer", "");
    let mut c = client(&f, &s, "not-the-token", &[]);
    // `agents.*` and other actions alike (an `agents.*` action used to reach its handler)
    for (tool, args) in [("agents_epic_list", json!({})), ("inbox_list", json!({}))] {
        let r = c.call(tool, args);
        assert_eq!(id(&r), Some("identity_mismatch"), "{tool}: {r}");
    }
}

// CTDD: RG-224-3
#[test]
fn no_entrance_lets_an_unproven_caller_write_a_result() {
    let f = fx("result-unproven");
    let (s, t) = f.launch("c0");
    let ask = json!({"key": "bench", "what": "the bench", "project": "p"});
    let give = json!({"key": "bench", "result": "12 s", "where": "file:/tmp/a", "project": "p"});
    let calls = [("await", &ask), ("deliver", &give)];
    let (name, token) = ("ANVIL_SESSION", "ANVIL_SESSION_TOKEN");
    let claims: [&[(&str, &str)]; 5] = [
        &[],
        &[(token, &t)],
        &[(name, &s)],
        &[(name, "ghost")],
        &[(name, "ghost"), (token, &t)],
    ];
    for vars in claims {
        for (verb, input) in calls {
            let flags = input.as_object().unwrap().iter();
            let flags = flags.flat_map(|(k, v)| [format!("--{k}"), v.as_str().unwrap().into()]);
            let flags: Vec<String> = flags.collect();
            let mut args = vec!["agents", "result", verb];
            args.extend(flags.iter().map(String::as_str));
            let (code, d) = f.c.with(&args, vars);
            let got = (code, failure(&d).2);
            assert_eq!(got, (1, "identity_mismatch".into()), "{verb} {vars:?}");
        }
    }
    for mut c in [anonymous(&f), client(&f, "ghost", "x", &[])] {
        for (verb, input) in calls {
            let r = c.call(&format!("agents_result_{verb}"), input.clone());
            assert_eq!(id(&r), Some("identity_mismatch"), "mcp {verb}: {r}");
        }
    }
    let env = Env {
        store: f.c.store.clone(),
        vars: vec![],
    };
    let server = Server::start(&env, &[]);
    // no presence window is open: every header below is one any program can send
    let origin = format!("http://localhost:{}", server.port);
    let host = format!("localhost:{}", server.port);
    let bare = vec![("Host", host.as_str())];
    let own = [bare.clone(), vec![("Origin", &origin)]].concat();
    let page = [own.clone(), vec![("Sec-Fetch-Site", "same-origin")]].concat();
    let secret = [page.clone(), vec![("X-Anvil-Presence", "made-up")]].concat();
    let ways = [
        ("/api/", &bare, 403, ""),
        ("/api/", &own, 200, "principal_forbidden"),
        ("/api/", &page, 200, "identity_mismatch"),
        ("/api/", &secret, 200, "identity_mismatch"),
        ("/api/pilot/", &page, 200, "not_pilot_action"),
        ("/api/pilot/", &secret, 200, "not_pilot_action"),
    ];
    for (route, headers, status, want) in ways {
        for (verb, input) in calls {
            let path = format!("{route}agents.result.{verb}");
            let body = match route {
                "/api/" => input.to_string(),
                _ => json!({ "input": input }).to_string(),
            };
            let r = send(server.port, "POST", &path, headers, &body);
            assert_eq!(r.status, status, "{path} {headers:?}");
            if status == 200 {
                assert_eq!(failure(&r.json()).2, want, "{path} {headers:?}");
            }
        }
    }
    let left = f.c.ok(&["agents", "result", "list"]);
    assert_eq!(left["results"], json!([]));
}

// CTDD: RG-224-3
#[test]
fn with_a_window_open_only_its_secret_writes_a_result() {
    let f = fx("result-window");
    // simulated presence: a sandbox's window opens without Touch ID
    std::fs::write(f.c.store.with_file_name("sandbox"), "anvil-sandbox v1\n").unwrap();
    let env = Env {
        store: f.c.store.clone(),
        vars: vec![],
    };
    let server = Server::start(&env, &[]);
    let origin = format!("http://localhost:{}", server.port);
    let host = format!("localhost:{}", server.port);
    let post = |path: &str, secret: Option<&str>, body: &str| {
        let mut headers = vec![
            ("Host", host.as_str()),
            ("Origin", origin.as_str()),
            ("Sec-Fetch-Site", "same-origin"),
        ];
        headers.extend(secret.map(|s| ("X-Anvil-Presence", s)));
        send(server.port, "POST", path, &headers, body).json()
    };
    let opened = post("/api/presence/open-simulated", None, "{}");
    let real = opened["data"]["secret"].as_str().expect("secret");
    // same length, last character changed
    let (head, last) = real.split_at(real.len() - 1);
    let near = format!("{head}{}", if last == "A" { "B" } else { "A" });
    let wrong = [None, Some(""), Some("made-up"), Some(near.as_str())];
    let rows = || f.c.ok(&["agents", "result", "list"])["results"].clone();
    let steps = [
        (
            "await",
            json!({"key": "bench", "what": "the bench", "project": "p"}),
            "awaited",
            "",
        ),
        (
            "deliver",
            json!({"key": "bench", "result": "12 s", "where": "file:/tmp/a", "project": "p"}),
            "ready",
            "pilot",
        ),
    ];
    for (verb, input, state, ready_by) in steps {
        let (path, body) = (format!("/api/agents.result.{verb}"), input.to_string());
        let before = rows();
        for secret in wrong {
            let r = post(&path, secret, &body);
            assert_eq!(failure(&r).2, "identity_mismatch", "{verb} {secret:?}");
        }
        assert_eq!(rows(), before, "{verb}: a refused call wrote");
        let r = post(&path, Some(real), &body);
        assert_eq!(r["ok"], true, "{verb}: {r}");
        let all = rows();
        assert_eq!(all.as_array().unwrap().len(), 1);
        let got = ["state", "asked_by", "ready_by"].map(|k| all[0][k].as_str().unwrap());
        assert_eq!(got, [state, "pilot", ready_by]);
    }
}

// CTDD: RG-192-17
#[test]
fn a_launch_stamps_the_card_digest_and_a_session_with_another_digest_is_refused() {
    let f = fx("card-stamp");
    let (s, t) = f.launch("c0");
    let want = digest(card_of("story-writer", "").unwrap());
    assert_eq!(
        field_of(&f.c.store, "session", &s, "card").as_deref(),
        Some(want.as_str())
    );
    let mut c = client(&f, &s, &t, &[]);
    assert_eq!(id(&c.call("anvil_kg_search", json!({"words": "x"}))), None);
    drop(c);
    // the binary now ships another card: the record says A, the card says B
    f.set_field(&s, "card", "0000000000000000");
    let mut c = client(&f, &s, &t, &[]);
    assert_eq!(listed(&mut c), Vec::<String>::new());
    let r = c.call("anvil_kg_search", json!({"words": "x"}));
    assert_eq!(id(&r), Some("permissions_not_accepted"), "{r}");
    assert!(message(&r).contains("relaunch"), "{}", message(&r));
    drop(c);
    f.set_field(&s, "card", &want);
    assert_eq!(
        id(&client(&f, &s, &t, &[]).call("anvil_kg_search", json!({"words": "x"}))),
        None
    );
}

fn cards_of(d: &Json) -> Vec<Json> {
    d["cards"]
        .as_array()
        .unwrap_or_else(|| panic!("{d}"))
        .clone()
}

// CTDD: RG-192-11
#[test]
fn card_list_gives_every_card_in_table_order_with_its_digest_and_acceptance() {
    let f = fx("card-list-action");
    let d = f.c.ok(&["agents", "card", "list", "--project", "p"]);
    let cards = cards_of(&d);
    let roles: Vec<&str> = cards.iter().map(|c| c["role"].as_str().unwrap()).collect();
    let want: Vec<&str> = CARDS.iter().map(|c| c.role).collect();
    assert_eq!(roles, want);
    assert_eq!(d["project"], "p");
    for (row, card) in cards.iter().zip(CARDS.iter()) {
        assert_eq!(row["digest"], digest(card), "{}", card.role);
        assert_eq!(row["accepted"], true, "{}", card.role);
        assert_eq!(row["output"], card.output);
        assert_eq!(row["question"], card.question);
        assert_eq!(row["actions"], json!(card.actions), "{}", card.role);
    }
    let by = |role: &str| cards.iter().find(|c| c["role"] == role).unwrap().clone();
    assert_eq!(
        (
            by("planner")["mode"].as_str(),
            by("planner")["tools"].as_str()
        ),
        (Some("auto"), Some("all"))
    );
    assert_eq!(
        (by("setup")["mode"].as_str(), by("setup")["tools"].as_str()),
        (Some("dontAsk"), Some("Read,Grep,Glob"))
    );
    assert_eq!(by("inbox-triager")["tools"], "", "no built-in tool at all");
}

// CTDD: RG-192-11, REF-02
#[test]
fn card_list_marks_a_card_accepted_only_for_its_current_digest_in_that_project() {
    let f = fx("card-list-stale");
    // `p` and `unassigned` are accepted by the fixture; `other` never was
    let none = cards_of(&f.c.ok(&["agents", "card", "list", "--project", "other"]));
    assert_eq!(none.len(), CARDS.len());
    assert!(none.iter().all(|c| c["accepted"] == false), "{none:?}");
    assert!(
        cards_of(&f.c.ok(&["agents", "card", "list", "--project", "unassigned"]))
            .iter()
            .all(|c| c["accepted"] == true)
    );
    // a card edited since its acceptance, and one never accepted for this project
    plant_card(&f.c.store, "p", "planner", "0000000000000000");
    let rows = cards_of(&f.c.ok(&["agents", "card", "list", "--project", "p"]));
    let accepted: Vec<(&str, bool)> = rows
        .iter()
        .map(|c| {
            (
                c["role"].as_str().unwrap(),
                c["accepted"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(accepted[0], ("planner", false));
    assert!(accepted[1..].iter().all(|(_, a)| *a), "{accepted:?}");
}

// CTDD: RG-192-9
#[test]
fn accepting_is_the_pilots_alone_refused_to_the_command_line_and_to_a_session() {
    let f = fx("card-accept-pilot");
    let (code, d) = f.c.go(&["agents", "card", "accept", "--project", "p"]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "pilot_only"));
    let (s, t) = session_as(&f, "c0", "story-writer", "");
    let r = client(&f, &s, &t, &[]).call("agents_card_accept", json!({"project": "p"}));
    assert_eq!(id(&r), Some("pilot_only"), "{r}");
    let help = support::run(&mut f.c.cmd(&["agents", "card", "--help"], &[]));
    assert!(!help.stdout.contains("\n  accept"), "{}", help.stdout);
}

// CTDD: RG-192-7, D-13 (F-3)
#[test]
fn a_cycle_role_may_report_and_show_a_chantier_but_not_list_them() {
    let f = fx("card-report-show");
    for (n, role) in ["planner", "reviewer"].into_iter().enumerate() {
        let chantier = format!("c{n}");
        let (s, t) = session_as(&f, &chantier, role, "");
        let mut c = client(&f, &s, &t, &[]);
        for (tool, input) in [
            ("agents_report", json!({})),
            ("agents_chantier_show", json!({"chantier": chantier})),
        ] {
            let r = c.call(tool, input);
            assert_ne!(id(&r), Some("role_forbidden"), "{role} {tool}: {r}");
        }
        let r = c.call("agents_chantier_list", json!({}));
        assert_eq!(id(&r), Some("role_forbidden"), "{role}: {r}");
        assert_eq!(
            message(&r),
            format!("a session of role {role} may not call agents.chantier.list")
        );
    }
}

// ST-244 RA-Q4: the card lets a cycle role answer; the chain of its own session still decides.
#[test]
fn a_cycle_role_may_answer_a_question_and_the_orchestrator_may_not() {
    let f = fx("card-answer");
    let input = json!({"request": "q-1", "event": "e-1", "text": "Because."});
    let (s, t) = session_as(&f, "c0", "codeur", "");
    let r = client(&f, &s, &t, &[]).call("agents_request_answer", input.clone());
    assert_eq!(id(&r), Some("review_unmapped"), "past the card: {r}");
    let (s, t) = session_as(&f, "c1", "orchestrator", "acme");
    let r = client(&f, &s, &t, &[]).call("agents_request_answer", input);
    assert_eq!(id(&r), Some("role_forbidden"), "{r}");
}
