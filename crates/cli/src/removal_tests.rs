//! ST-123: the v1 memory actions are gone from the catalogue; the agents speak `arbitre.kg.*`.

use arbitre_agents::{orchestrator, session, setup};

use crate::modules;

const KG: [&str; 13] = [
    "arbitre.kg.node.add",
    "arbitre.kg.link",
    "arbitre.kg.unlink",
    "arbitre.kg.supersede",
    "arbitre.kg.withdraw",
    "arbitre.kg.restore",
    "arbitre.kg.read",
    "arbitre.kg.search",
    "arbitre.kg.context-for",
    "arbitre.kg.lineage",
    "arbitre.kg.question.list",
    "arbitre.kg.question.show",
    "arbitre.kg.question.answer",
];

fn names() -> Vec<String> {
    let c = modules::catalog(&modules::all(), |_| true).unwrap();
    c.actions().iter().map(|a| a.name.clone()).collect()
}

#[test]
fn the_catalogue_keeps_only_the_project_registry_of_the_memory() {
    let left: Vec<String> = names()
        .into_iter()
        .filter(|n| n.starts_with("arbitre.memory.") && !n.starts_with("arbitre.memory.project."))
        .collect();
    assert_eq!(left, Vec::<String>::new());
    let projects: Vec<String> = names()
        .into_iter()
        .filter(|n| n.starts_with("arbitre.memory.project."))
        .collect();
    assert_eq!(
        projects,
        [
            "arbitre.memory.project.list",
            "arbitre.memory.project.set",
            "arbitre.memory.project.remove"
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
    assert_eq!(
        &setup::ALLOWED[..],
        [
            "arbitre.kg.search",
            "arbitre.kg.read",
            "arbitre.project.list",
            "agents.setup.submit",
            "agents.setup.show",
        ]
    );
    let all = names();
    for a in setup::ALLOWED {
        assert!(all.iter().any(|n| n == a), "{a} is not an action");
    }
    assert!(setup::prompt("acme", "/r").contains("arbitre.kg.search"));
    assert!(!setup::prompt("acme", "/r").contains("arbitre.memory"));
    let mine = orchestrator::prompt(orchestrator::MY_AGENT);
    assert!(mine.contains("arbitre.kg.search or arbitre.kg.read"));
    assert!(session::MEMORY_LINE.contains("`arbitre kg`"));
    assert!(!session::MEMORY_LINE.contains("arbitre memory"));
}
