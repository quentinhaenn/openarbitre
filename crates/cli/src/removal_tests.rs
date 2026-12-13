//! ST-123: the v1 memory actions are gone from the catalogue; the agents speak `anvil.kg.*`.

use anvil_agents::{orchestrator, session, setup};

use crate::modules;

const KG: [&str; 13] = [
    "anvil.kg.node.add",
    "anvil.kg.link",
    "anvil.kg.unlink",
    "anvil.kg.supersede",
    "anvil.kg.withdraw",
    "anvil.kg.restore",
    "anvil.kg.read",
    "anvil.kg.search",
    "anvil.kg.context-for",
    "anvil.kg.lineage",
    "anvil.kg.question.list",
    "anvil.kg.question.show",
    "anvil.kg.question.answer",
];

fn names() -> Vec<String> {
    let c = modules::catalog(&modules::all(), |_| true).unwrap();
    c.actions().iter().map(|a| a.name.clone()).collect()
}

#[test]
fn the_catalogue_keeps_only_the_project_registry_of_the_memory() {
    let left: Vec<String> = names()
        .into_iter()
        .filter(|n| n.starts_with("anvil.memory.") && !n.starts_with("anvil.memory.project."))
        .collect();
    assert_eq!(left, Vec::<String>::new());
    let projects: Vec<String> = names()
        .into_iter()
        .filter(|n| n.starts_with("anvil.memory.project."))
        .collect();
    assert_eq!(
        projects,
        [
            "anvil.memory.project.list",
            "anvil.memory.project.remove",
            "anvil.memory.project.set"
        ]
    );
}

#[test]
fn every_kg_action_is_in_the_catalogue() {
    let all = names();
    for n in KG {
        assert!(all.iter().any(|a| a == n), "{n}");
    }
}

#[test]
fn the_agents_are_allowed_and_told_the_kg_actions_only() {
    let setup_card = anvil_agents::card::card_of("setup", "").unwrap();
    assert_eq!(
        setup_card.actions,
        [
            "anvil.kg.search",
            "anvil.kg.read",
            "anvil.project.list",
            "agents.setup.submit",
            "agents.setup.show",
        ]
    );
    let all = names();
    for a in setup_card.actions {
        assert!(all.iter().any(|n| n == a), "{a} is not an action");
    }
    assert!(setup::prompt("acme", "/r").contains("anvil.kg.search"));
    assert!(!setup::prompt("acme", "/r").contains("anvil.memory"));
    let mine = orchestrator::prompt(orchestrator::MY_AGENT);
    assert!(mine.contains("anvil.kg.search or anvil.kg.read"));
    assert!(session::MEMORY_LINE.contains("`anvil kg`"));
    assert!(!session::MEMORY_LINE.contains("anvil memory"));
}
