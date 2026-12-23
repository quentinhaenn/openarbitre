//! ST-192 T-2: the role cards as data (RG-192-1, 3, 7, 8, 10, 12, 13; law INV-01..03, REF-01..03).
//! Literal expectations come from the sheet's card table, not from the code under test.

use anvil_agents::card::*;
use anvil_agents::key;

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

const Q: [&str; 2] = ["agents.gesture.decide", "agents.reply"];
const G: [&str; 2] = ["agents.gesture.authorize", "agents.gesture.by-hand"];
const K: [&str; 3] = ["anvil.kg.search", "anvil.kg.read", "anvil.kg.context-for"];
const W: [&str; 2] = ["anvil.kg.node.add", "anvil.kg.link"];
const C: [&str; 4] = ["code.map", "code.slice", "code.symbol", "code.impact"];

fn card(role: &str) -> &'static RoleCard {
    CARDS.iter().find(|c| c.role == role).expect(role)
}

/// The sheet's visible actions of `role`, in order (table, then the pilot's amendments).
fn want_actions(role: &str) -> Vec<&'static str> {
    let mut v = want_base(role);
    // D-12: every auto card reads its pushes
    if !matches!(role, "setup" | "inbox-triager") {
        v.push("agents.push.list");
    }
    // ST-197 RG-197-16: the plan and task writes, last (shared arrays grant both roles)
    match role {
        "planner" | "specificateur" => v.push("agents.story.plan.set"),
        "skeleton" | "codeur" => v.push("agents.story.task.set"),
        _ => {}
    }
    // ST-197 RG-197-16 (PR 2): every cycle role reads documents, the writers submit them, last
    if matches!(
        role,
        "planner"
            | "specificateur"
            | "architecte"
            | "story-writer"
            | "devil-advocate"
            | "skeleton"
            | "codeur"
            | "reviewer"
    ) {
        v.push("agents.story.doc.show");
        if !matches!(role, "skeleton" | "codeur") {
            v.push("agents.story.doc.submit");
        }
        // ST-244: a cycle role answers the questions of its own change, last
        v.push("agents.request.answer");
    }
    // D-13 (F-3): the seven cycle cards read their chantier and report, right after submit
    if matches!(
        role,
        "planner"
            | "specificateur"
            | "architecte"
            | "devil-advocate"
            | "skeleton"
            | "codeur"
            | "reviewer"
    ) {
        v.splice(1..1, ["agents.report", "agents.chantier.show"]);
    }
    v
}

fn want_base(role: &str) -> Vec<&'static str> {
    let submit: &[&str] = &["agents.chantier.submit"];
    let cycle = |more: &[&[&'static str]]| -> Vec<&'static str> {
        let mut v = [submit, &Q, &G, &K].concat();
        for m in more {
            v.extend_from_slice(m);
        }
        v
    };
    let with_w = |tail: &[&'static str]| cycle(&[&W, &C, tail]);
    match role {
        "planner" | "specificateur" => with_w(&["law.status", "law.compile"]),
        "architecte" => with_w(&["law.status"]),
        "story-writer" => [
            &["agents.chantier.submit", "agents.report"][..],
            &Q,
            &G,
            &K,
            &W,
            &C,
            &["law.status"],
        ]
        .concat(),
        "devil-advocate" => cycle(&[&C, &["law.status"]]),
        "skeleton" | "codeur" => with_w(&["law.status", "law.verify", "diff.summarize"]),
        "reviewer" => with_w(&[
            "law.status",
            "law.verify",
            "prs.list",
            "agents.chantier.review",
        ]),
        "orchestrator" => [
            &["agents.orchestrator.say"][..],
            &Q,
            &K,
            &[
                "agents.progress.list",
                "agents.roadmap.left",
                "agents.chantier.list",
                "agents.chantier.show",
                "agents.session.launch",
                "agents.session.list",
                "agents.epic.list",
                "prs.list",
                "agents.session.stop",
                "agents.session.resume",
                "agents.gesture.authorize",
                "agents.gesture.by-hand",
            ],
        ]
        .concat(),
        "my-agent" => [
            &["agents.orchestrator.say"][..],
            &Q,
            &K,
            &["anvil.memory.project.list", "prs.list"],
        ]
        .concat(),
        "setup" => vec![
            "anvil.kg.search",
            "anvil.kg.read",
            "anvil.project.list",
            "agents.setup.submit",
            "agents.setup.show",
        ],
        "inbox-triager" => vec![
            "agents.epic.list",
            "agents.progress.list",
            "inbox.list",
            "inbox.propose",
        ],
        _ => panic!("{role}"),
    }
}

// CTDD: RG-192-1
#[test]
fn there_is_one_card_per_role_of_the_table_in_table_order() {
    let names: Vec<&str> = CARDS.iter().map(|c| c.role).collect();
    assert_eq!(names, ROLES);
}

// CTDD: RG-192-1, RG-192-4, RG-192-7
#[test]
fn every_card_has_the_values_of_the_sheet_table() {
    for role in ROLES {
        let c = card(role);
        assert_eq!(c.actions, want_actions(role).as_slice(), "{role} actions");
    }
    for role in &ROLES[..10] {
        let c = card(role);
        assert_eq!(
            (c.mode, c.tools, c.refusal),
            (Mode::Auto, None, "role_forbidden")
        );
        assert_eq!(c.question, "agents.gesture.decide", "{role}");
    }
    for (role, out) in [
        ("planner", "agents.chantier.submit"),
        ("story-writer", "agents.report"),
        ("reviewer", "agents.chantier.submit"),
        ("orchestrator", "agents.orchestrator.say"),
        ("my-agent", "agents.orchestrator.say"),
    ] {
        assert_eq!(card(role).output, out, "{role}");
    }
    let s = card("setup");
    assert_eq!(
        (s.mode, s.tools, s.output, s.question, s.refusal),
        (
            Mode::DontAsk,
            Some("Read,Grep,Glob"),
            "agents.setup.submit",
            "agents.setup.submit",
            "setup_forbidden"
        )
    );
    let t = card("inbox-triager");
    assert_eq!(
        (t.mode, t.tools, t.output, t.question, t.refusal),
        (
            Mode::DontAsk,
            Some(""),
            "inbox.propose",
            "inbox.propose",
            "triage_forbidden"
        )
    );
}

// CTDD: RG-192-1
#[test]
fn card_of_finds_the_card_of_a_role_word_and_splits_the_orchestrator_from_my_agent() {
    for role in ROLES {
        if role == "my-agent" {
            continue;
        }
        assert_eq!(card_of(role, "").map(|c| c.role), Some(role), "{role}");
        assert!(has_card(role), "{role}");
    }
    assert_eq!(
        card_of("orchestrator", "acme").map(|c| c.role),
        Some("orchestrator")
    );
    assert_eq!(
        card_of("orchestrator", "my:agent").map(|c| c.role),
        Some("my-agent")
    );
    // invalid and boundary: not a role word of the table
    for no in [
        "developer",
        "coder",
        "",
        "my-agent",
        "Planner",
        "planner ",
        "x",
    ] {
        assert_eq!(card_of(no, ""), None, "{no:?}");
        assert!(!has_card(no), "{no:?}");
    }
    // `my:agent` is only a card for the orchestrator word
    assert_eq!(
        card_of("planner", "my:agent").map(|c| c.role),
        Some("planner")
    );
}

// CTDD: RG-192-3, RG-192-13
#[test]
fn allow_rules_are_one_per_action_in_card_order_and_setup_and_triage_keep_today_s() {
    assert_eq!(
        allow_rules(card("setup")),
        [
            "mcp__anvil__anvil_kg_search",
            "mcp__anvil__anvil_kg_read",
            "mcp__anvil__anvil_project_list",
            "mcp__anvil__agents_setup_submit",
            "mcp__anvil__agents_setup_show",
        ]
    );
    assert_eq!(
        allow_rules(card("inbox-triager")),
        [
            "mcp__anvil__agents_epic_list",
            "mcp__anvil__agents_progress_list",
            "mcp__anvil__inbox_list",
            "mcp__anvil__inbox_propose",
        ]
    );
    let p = allow_rules(card("planner"));
    assert_eq!(p.len(), 23);
    assert_eq!(p[0], "mcp__anvil__agents_chantier_submit");
    assert_eq!(p[1], "mcp__anvil__agents_report");
    assert_eq!(p[6], "mcp__anvil__agents_gesture_by-hand");
    assert_eq!(p[9], "mcp__anvil__anvil_kg_context-for");
    for c in &CARDS {
        assert!(!allow_rules(c).is_empty(), "{}", c.role);
        assert_eq!(allow_rules(c).len(), c.actions.len(), "{}", c.role);
    }
}

// CTDD: RG-192-3
#[test]
fn an_auto_card_denies_gh_then_anvil_and_a_dont_ask_card_denies_nothing() {
    for c in &CARDS {
        let want: &[&str] = match c.mode {
            Mode::Auto => &["Bash(gh:*)", "Bash(anvil:*)"],
            Mode::DontAsk => &[],
        };
        assert_eq!(deny_rules(c), want, "{}", c.role);
    }
}

// CTDD: INV-01, RG-192-2
#[test]
fn the_mode_has_two_variants_and_defaults_to_the_strict_one() {
    assert_eq!(Mode::default(), Mode::DontAsk);
    for c in &CARDS {
        assert!(matches!(c.mode, Mode::Auto | Mode::DontAsk), "{}", c.role);
    }
    let auto: Vec<&str> = CARDS
        .iter()
        .filter(|c| c.mode == Mode::Auto)
        .map(|c| c.role)
        .collect();
    assert_eq!(auto, &ROLES[..10]);
}

// CTDD: INV-03, RG-192-13
#[test]
fn a_card_names_its_output_and_question_among_its_actions() {
    for c in &CARDS {
        assert!(c.actions.contains(&c.output), "{} output", c.role);
        assert!(c.actions.contains(&c.question), "{} question", c.role);
        let mut seen = c.actions.to_vec();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), c.actions.len(), "{} repeats an action", c.role);
        assert!(c.actions.iter().all(|a| !a.is_empty()), "{}", c.role);
    }
}

const SETUP_CANONICAL: &str = "setup\ndontAsk\nRead,Grep,Glob\nagents.setup.submit\nagents.setup.submit\n\
mcp__anvil__anvil_kg_search\nmcp__anvil__anvil_kg_read\nmcp__anvil__anvil_project_list\n\
mcp__anvil__agents_setup_submit\nmcp__anvil__agents_setup_show\n\
anvil.kg.search\nanvil.kg.read\nanvil.project.list\nagents.setup.submit\nagents.setup.show";

// CTDD: RG-192-8
#[test]
fn the_digest_is_the_fnv_of_a_canonical_text_with_a_known_value() {
    assert_eq!(canonical(card("setup")), SETUP_CANONICAL);
    assert_eq!(digest(card("setup")), "8b79b3eefec865e2");
    // `Some("")` is an empty line, not `-`
    let t = canonical(card("inbox-triager"));
    assert!(
        t.starts_with("inbox-triager\ndontAsk\n\ninbox.propose\ninbox.propose\n"),
        "{t}"
    );
    assert_eq!(digest(card("inbox-triager")), "2028251df02963b6");
    // `None` is `-`; an auto card carries its deny lines before its actions
    let m = canonical(card("my-agent"));
    assert!(
        m.starts_with("my-agent\nauto\n-\nagents.orchestrator.say\nagents.gesture.decide\n"),
        "{m}"
    );
    assert!(
        m.contains(
            "mcp__anvil__agents_push_list\ndeny Bash(gh:*)\ndeny Bash(anvil:*)\nagents.orchestrator.say\n"
        ),
        "{m}"
    );
}

// CTDD: RG-192-8
#[test]
fn every_digest_is_sixteen_lowercase_hex_and_no_two_cards_share_one() {
    let mut all: Vec<String> = CARDS.iter().map(digest).collect();
    for d in &all {
        assert_eq!(d.len(), 16, "{d}");
        assert!(d.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')), "{d}");
    }
    for c in &CARDS {
        assert_eq!(digest(c), key::id("", &canonical(c)), "{}", c.role);
    }
    all.sort();
    all.dedup();
    assert_eq!(all.len(), CARDS.len());
}

// CTDD: RG-192-8
#[test]
fn a_changed_mode_action_tools_output_or_question_changes_the_digest() {
    let base = *card("reviewer");
    let d = digest(&base);
    let flipped = RoleCard {
        mode: Mode::DontAsk,
        ..base
    };
    let dropped = RoleCard {
        actions: &base.actions[1..],
        ..base
    };
    let reordered = RoleCard {
        actions: &base.actions[..base.actions.len() - 1],
        ..base
    };
    let tools_some = RoleCard {
        tools: Some(""),
        ..base
    };
    let output = RoleCard {
        output: "agents.reply",
        ..base
    };
    let question = RoleCard {
        question: "agents.reply",
        ..base
    };
    for (what, c) in [
        ("mode", flipped),
        ("action dropped", dropped),
        ("last action dropped", reordered),
        ("tools None vs Some(\"\")", tools_some),
        ("output", output),
        ("question", question),
    ] {
        assert_ne!(digest(&c), d, "{what}");
    }
    // `None` and `Some("")` differ from each other, in the digest too
    let none = RoleCard {
        tools: None,
        ..*card("inbox-triager")
    };
    assert_ne!(digest(&none), digest(card("inbox-triager")));
}

// CTDD: REF-03, RG-192-7
#[test]
fn an_action_outside_the_card_is_refused_with_the_cards_id_and_message() {
    let p = card("planner");
    for a in [
        "inbox.propose",
        "agents.chantier.submitx",
        "",
        "agents.session.launch",
    ] {
        let e = check_action(p, a).expect_err(a);
        assert_eq!(e.id, "role_forbidden", "{a}");
        assert_eq!(
            e.message,
            format!("a session of role planner may not call {a}")
        );
    }
    let e = check_action(card("my-agent"), "agents.session.launch").unwrap_err();
    assert_eq!(
        e.message,
        "a session of role my-agent may not call agents.session.launch"
    );
    let e = check_action(card("setup"), "agents.epic.open").unwrap_err();
    assert_eq!(
        (e.id, e.message.as_str()),
        (
            "setup_forbidden",
            "a setup session may not call agents.epic.open"
        )
    );
    let e = check_action(card("inbox-triager"), "inbox.edit").unwrap_err();
    assert_eq!(
        (e.id, e.message.as_str()),
        ("triage_forbidden", "a triager may not call inbox.edit")
    );
    // a story-writer no longer lists inbox.list; the orchestrator keeps session.launch (D-9)
    assert_eq!(
        check_action(card("story-writer"), "inbox.list")
            .unwrap_err()
            .id,
        "role_forbidden"
    );
    assert!(check_action(card("orchestrator"), "agents.session.launch").is_ok());
}

// CTDD: REF-03, INV-02, RG-192-7
#[test]
fn only_the_actions_of_the_card_pass_and_are_listed() {
    let every: Vec<&str> = CARDS
        .iter()
        .flat_map(|c| c.actions.iter().copied())
        .collect();
    for c in &CARDS {
        for a in &every {
            let inside = want_actions(c.role).contains(a);
            assert_eq!(check_action(c, a).is_ok(), inside, "{} {a}", c.role);
            assert_eq!(card_allows(c, a), inside, "{} {a}", c.role);
            assert_eq!(listed_for(c, a), inside, "{} {a}", c.role);
        }
        assert!(!card_allows(c, ""), "{}", c.role);
        assert!(!listed_for(c, "agents.chantier.submit "), "{}", c.role);
    }
}

// CTDD: RG-192-12
#[test]
fn the_lead_names_the_output_and_the_question_action_or_the_one_that_is_both() {
    assert_eq!(
        lead(card("planner")),
        "Your output action is mcp__anvil__agents_chantier_submit. Your question action is mcp__anvil__agents_gesture_decide."
    );
    assert_eq!(
        lead(card("story-writer")),
        "Your output action is mcp__anvil__agents_report. Your question action is mcp__anvil__agents_gesture_decide."
    );
    assert_eq!(
        lead(card("setup")),
        "Your output and question action is mcp__anvil__agents_setup_submit."
    );
    assert_eq!(
        lead(card("inbox-triager")),
        "Your output and question action is mcp__anvil__inbox_propose."
    );
}

// CTDD: RG-192-12
#[test]
fn the_launch_prompt_is_the_lead_a_blank_line_and_the_prompt_or_the_lead_alone() {
    let c = card("codeur");
    let l = lead(c);
    assert_eq!(
        launch_prompt(c, "do the task"),
        format!("{l}\n\ndo the task")
    );
    assert_eq!(launch_prompt(c, ""), l);
    assert!(!l.is_empty());
}

// CTDD: REF-01, RG-192-5
#[test]
fn a_launch_for_a_role_without_a_card_is_refused_no_role_card() {
    for role in ["developer", "", "coder", "my-agent"] {
        let gate = CardGate { role, project: "p" };
        let e = gate.check("", None).expect_err(role);
        assert_eq!(e.id, "role_has_no_card", "{role:?}");
        assert_eq!(e.message, format!("no role card for {role}"));
        // an accepted digest of another card does not make a card
        assert_eq!(
            gate.check("", Some(&digest(card("planner"))))
                .unwrap_err()
                .id,
            "role_has_no_card"
        );
    }
    let e = role_has_no_card("x");
    assert_eq!(
        (e.id, e.message.as_str()),
        ("role_has_no_card", "no role card for x")
    );
}

// CTDD: REF-02, RG-192-10
#[test]
fn a_launch_needs_the_current_digest_accepted_for_its_project() {
    let gate = CardGate {
        role: "planner",
        project: "acme",
    };
    let msg = "the planner permissions are not accepted for project acme: accept them in Settings > Agents";
    let e = gate.check("", None).unwrap_err();
    assert_eq!(
        (e.id, e.message.as_str()),
        ("permissions_not_accepted", msg)
    );
    // a stale digest, an empty one and another card's digest are not the current one
    for stale in ["0000000000000000", "", digest(card("reviewer")).as_str()] {
        assert_eq!(
            gate.check("", Some(stale)).unwrap_err().id,
            "permissions_not_accepted",
            "{stale:?}"
        );
    }
    let ok = gate.check("", Some(&digest(card("planner")))).unwrap();
    assert_eq!(ok.role, "planner");
    assert!(card_accepted(
        card("planner"),
        Some(&digest(card("planner")))
    ));
    assert!(!card_accepted(card("planner"), None));
    assert!(!card_accepted(
        card("planner"),
        Some(&digest(card("codeur")))
    ));
    let e = permissions_not_accepted("codeur", "p");
    assert_eq!(e.id, "permissions_not_accepted");
}

// CTDD: REF-02, RG-192-10
#[test]
fn the_orchestrator_of_my_agent_is_gated_on_the_my_agent_card_by_name() {
    let gate = CardGate {
        role: "orchestrator",
        project: "unassigned",
    };
    let mine = digest(card("my-agent"));
    let theirs = digest(card("orchestrator"));
    assert_eq!(
        gate.check("my:agent", Some(&mine)).unwrap().role,
        "my-agent"
    );
    let e = gate.check("my:agent", Some(&theirs)).unwrap_err();
    assert_eq!(
        e.message,
        "the my-agent permissions are not accepted for project unassigned: accept them in Settings > Agents"
    );
    assert_eq!(
        gate.check("acme", Some(&theirs)).unwrap().role,
        "orchestrator"
    );
    assert_eq!(
        gate.check("acme", Some(&mine)).unwrap_err().id,
        "permissions_not_accepted"
    );
}
