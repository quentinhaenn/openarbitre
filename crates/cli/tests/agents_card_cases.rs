//! E-1 T-5: the six `agents.law` rules on generated cases. Each case carries a label from its
//! generator (never from the function under test); production is asserted equal to it on every
//! case, then `rt::when(id, key, production_guard)` records the activation. Story:
//! `.ctdd/stories/E-1/01_story.md` RG-E1-5. All six are green against production today (the
//! red of the story is in the verifier tests); their power to fail is shown by the mutation demo.
mod support;

use anvil_agents::adapters::claude_code::launch_args;
use anvil_agents::card::{
    CARDS, CardGate, RoleCard, card_accepted, card_allows, card_of, check_action, digest, has_card,
    launch_prompt,
};
use anvil_agents::key::scoped;
use anvil_agents::launcher::LaunchSpec;
use anvil_ctdd::rt::when;
use serde_json::{Value as Json, json};
use std::collections::HashMap;
use support::memory::*;
use support::surfaces::mcp::Client;
use support::*;

const ROLES: [&str; 12] = [
    "planner",
    "specificateur",
    "architecte",
    "story-writer",
    "devil-advocate",
    "skeleton",
    "codeur",
    "reviewer",
    "orchestrator",
    "my-agent",
    "setup",
    "inbox-triager",
];

/// (session role, `orchestrates`) that reaches the card named `role`.
fn session_of(role: &str) -> (&str, &str) {
    match role {
        "my-agent" => ("orchestrator", "my:agent"),
        "orchestrator" => ("orchestrator", "acme"),
        r => (r, ""),
    }
}

/// Every card action plus names no card has: a pilot-only one, a catalogue one, an unknown one.
fn universe() -> Vec<&'static str> {
    let mut u: Vec<&str> = CARDS
        .iter()
        .flat_map(|c| c.actions.iter().copied())
        .collect();
    u.extend(["agents.card.accept", "agents.card.list", "no.such.action"]);
    u.sort_unstable();
    u.dedup();
    u
}

fn tool(action: &str) -> String {
    action.replace('.', "_")
}

// CTDD: INV-01, RG-E1-5
#[test]
fn inv_01_every_card_launches_in_its_own_mode_word_whatever_the_other_inputs() {
    let want = |role: &str| {
        if matches!(role, "setup" | "inbox-triager") {
            "dontAsk"
        } else {
            "auto"
        }
    };
    for card in &CARDS {
        for budget in [None, Some("5")] {
            for prompt in [None, Some("go")] {
                for model in [None, Some("opus")] {
                    let spec = LaunchSpec {
                        name: "an-s".into(),
                        mode: card.mode,
                        tools: card.tools.map(String::from),
                        prompt: prompt.map(|p| launch_prompt(card, p)),
                        model: model.map(String::from),
                        max_budget_usd: budget.map(String::from),
                        ..LaunchSpec::default()
                    };
                    let args = launch_args(&spec);
                    let at: Vec<usize> = (0..args.len())
                        .filter(|i| args[*i] == "--permission-mode")
                        .collect();
                    assert_eq!(at.len(), 1, "{}: {args:?}", card.role);
                    let word = args[at[0] + 1].as_str();
                    assert_eq!(word, want(card.role), "{}: {args:?}", card.role);
                    assert!(!args.iter().any(|a| a == "default"), "{args:?}");
                    let key = format!("{}|{budget:?}|{prompt:?}|{model:?}", card.role);
                    when("INV-01", &key, word == want(card.role));
                }
            }
        }
    }
}

fn client(f: &Fx, id: &str, token: &str) -> Client {
    let vars: Vec<(std::ffi::OsString, std::ffi::OsString)> = vec![
        ("ANVIL_SESSION".into(), id.into()),
        ("ANVIL_SESSION_TOKEN".into(), token.into()),
    ];
    let mut c = Client::spawn(&mut on(&f.c.store, &vars, &["mcp"]));
    c.handshake();
    c
}

fn listed(c: &mut Client) -> Vec<String> {
    let r: Json = c.rpc("tools/list", json!({}));
    r["result"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("{r}"))
        .iter()
        .map(|t| t["name"].as_str().expect("name").to_string())
        .collect()
}

// CTDD: INV-02, RG-E1-5
// Green today; the `listed_for` mutation only fails it once T-4b routes `tools/list` through it.
#[test]
fn inv_02_the_real_tools_list_shows_exactly_the_actions_the_card_declares() {
    let f = fx("e1-inv-02");
    for m in ["code", "law", "diff", "prs"] {
        f.c.ok(&["module", "enable", "--module", m]);
    }
    for (n, role) in ROLES.iter().enumerate() {
        let card = card_of(session_of(role).0, session_of(role).1).expect("card");
        assert_eq!(card.role, *role);
        let (role_word, orchestrates) = session_of(role);
        let (s, t) = f.launch(&format!("c{n}"));
        f.set_role(&s, role_word);
        if !orchestrates.is_empty() {
            f.set_field(&s, "orchestrates", orchestrates);
        }
        f.set_field(&s, "card", &digest(card));
        let got = listed(&mut client(&f, &s, &t));
        let declared: Vec<String> = card.actions.iter().map(|a| tool(a)).collect();
        assert_eq!(
            got, declared,
            "{role}: the listing is the card, in card order"
        );
        for a in universe() {
            let label = card.actions.contains(&a);
            let shown = got.contains(&tool(a));
            assert_eq!(shown, label, "{role} {a}");
            assert_eq!(card_allows(card, a), label, "{role} {a}");
            when("INV-02", &format!("{role}|{}", tool(a)), shown);
        }
    }
}

// CTDD: INV-03, RG-E1-5
#[test]
fn inv_03_every_card_names_its_output_and_question_among_its_actions() {
    let submit = "agents.chantier.submit";
    let say = "agents.orchestrator.say";
    let table: [(&str, &str, &str); 12] = [
        ("planner", submit, "agents.gesture.decide"),
        ("specificateur", submit, "agents.gesture.decide"),
        ("architecte", submit, "agents.gesture.decide"),
        ("story-writer", "agents.report", "agents.gesture.decide"),
        ("devil-advocate", submit, "agents.gesture.decide"),
        ("skeleton", submit, "agents.gesture.decide"),
        ("codeur", submit, "agents.gesture.decide"),
        ("reviewer", submit, "agents.gesture.decide"),
        ("orchestrator", say, "agents.gesture.decide"),
        ("my-agent", say, "agents.gesture.decide"),
        ("setup", "agents.setup.submit", "agents.setup.submit"),
        ("inbox-triager", "inbox.propose", "inbox.propose"),
    ];
    for (role, output, question) in table {
        let card = CARDS.iter().find(|c| c.role == role).expect("card");
        assert_eq!((card.output, card.question), (output, question), "{role}");
        let named = card.actions.contains(&output) && card.actions.contains(&question);
        assert!(named, "{role}");
        when(
            "INV-03",
            role,
            card.actions.contains(&card.output) && card.actions.contains(&card.question),
        );
    }
}

// CTDD: REF-01, RG-E1-5
#[test]
fn ref_01_a_role_word_without_a_card_is_refused_and_a_card_word_is_not() {
    let mut words: Vec<String> = ["coder", "developer", "x", "my-agent", ""]
        .map(String::from)
        .into();
    for r in ROLES {
        words.extend([r.to_uppercase(), format!("{r}-x"), format!(" {r}")]);
    }
    words.sort();
    words.dedup();
    for w in &words {
        let gate = CardGate {
            role: w,
            project: "bulq",
        };
        let err = gate
            .check("", Some("0000000000000000"))
            .expect_err(&format!("{w:?} has no card"));
        assert_eq!(err.id, "role_has_no_card", "{w:?}");
        assert_eq!(err.message, format!("no role card for {w}"), "{w:?}");
        let key = if w.is_empty() { "<empty>" } else { w.as_str() };
        when("REF-01", key, !has_card(w));
    }
    for r in ROLES.iter().filter(|r| **r != "my-agent") {
        let card = card_of(r, "").expect("card");
        let gate = CardGate {
            role: r,
            project: "bulq",
        };
        assert_eq!(gate.check("", Some(&digest(card))).map(|c| c.role), Ok(*r));
        assert!(has_card(r));
    }
}

// CTDD: REF-02, RG-E1-5
#[test]
fn ref_02_a_launch_needs_the_current_digest_accepted_for_its_own_project() {
    for card in &CARDS {
        let (gate_role, orchestrates) = session_of(card.role);
        let other = &CARDS[(CARDS.iter().position(|c| c.role == card.role).unwrap() + 1) % 12];
        let d = digest(card);
        let last = d.chars().last().unwrap();
        let stale = format!(
            "{}{}",
            &d[..d.len() - 1],
            if last == 'a' { 'b' } else { 'a' }
        );
        let upper = d.to_uppercase();
        assert_ne!(upper, d, "{}: upper-case digest must differ", card.role);
        for project in ["unassigned", "bulq"] {
            let elsewhere = if project == "bulq" {
                "unassigned"
            } else {
                "bulq"
            };
            // (kind, accepted-digest records of the project map, label: accepted?)
            let kinds = [
                ("none", vec![], false),
                ("empty", vec![(project, String::new())], false),
                ("other", vec![(project, digest(other))], false),
                ("stale", vec![(project, stale.clone())], false),
                ("upper", vec![(project, upper.clone())], false),
                ("current-elsewhere", vec![(elsewhere, d.clone())], false),
                ("current", vec![(project, d.clone())], true),
            ];
            for (kind, records, accepted) in kinds {
                let map: HashMap<String, String> = records
                    .into_iter()
                    .map(|(p, v)| (scoped(p, card.role), v))
                    .collect();
                let stored = map.get(&scoped(project, card.role)).map(String::as_str);
                let gate = CardGate {
                    role: gate_role,
                    project,
                };
                let got = gate.check(orchestrates, stored);
                if accepted {
                    assert_eq!(
                        got.map(|c| c.role),
                        Ok(card.role),
                        "{} {kind} {project}",
                        card.role
                    );
                } else {
                    let e = got.expect_err(&format!("{} {kind} {project}", card.role));
                    assert_eq!(e.id, "permissions_not_accepted");
                    assert!(
                        e.message.contains(card.role) && e.message.contains(project),
                        "{}",
                        e.message
                    );
                }
                when(
                    "REF-02",
                    &format!("{}|{kind}|{project}", card.role),
                    !card_accepted(card, stored),
                );
            }
        }
    }
}

// CTDD: REF-03, RG-E1-5
#[test]
fn ref_03_an_action_outside_the_card_is_refused_with_the_cards_own_id_and_message() {
    for card in &CARDS {
        let (id, msg): (&str, fn(&RoleCard, &str) -> String) = match card.role {
            "setup" => ("setup_forbidden", |_, a| {
                format!("a setup session may not call {a}")
            }),
            "inbox-triager" => ("triage_forbidden", |_, a| {
                format!("a triager may not call {a}")
            }),
            _ => ("role_forbidden", |c, a| {
                format!("a session of role {} may not call {a}", c.role)
            }),
        };
        for a in universe() {
            let refused = !card.actions.contains(&a);
            let got = check_action(card, a);
            if refused {
                let e = got.expect_err(&format!("{} {a}", card.role));
                assert_eq!((e.id, e.message), (id, msg(card, a)), "{} {a}", card.role);
            } else {
                assert!(got.is_ok(), "{} {a}", card.role);
            }
            when(
                "REF-03",
                &format!("{}|{a}", card.role),
                !card_allows(card, a),
            );
        }
    }
}
