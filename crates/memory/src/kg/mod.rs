//! Knowledge graph v2 (`.ctdd/cadre/kg-model/kg-model.md`): TBox, facts, single-fact validation, reach.

pub mod automata;
pub mod context;
pub mod fact;
pub mod reach;
pub mod refs;
pub mod search;
pub mod tbox;
pub mod validate;

use alloc::string::String;

/// `(environment, project)`; no project = environment level (`kg-model.md` 2). Never changes (INV-KG-2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Scope {
    pub environment: String,
    pub project: Option<String>,
}

impl Scope {
    pub fn env(environment: &str) -> Self {
        Self {
            environment: environment.into(),
            project: None,
        }
    }

    pub fn project(environment: &str, project: &str) -> Self {
        Self {
            environment: environment.into(),
            project: Some(project.into()),
        }
    }
}

/// A refusal with its stable id (`kg_*`) and a human detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub id: &'static str,
    pub detail: String,
}

/// Scope of a question raised for a graph constraint violation (ST-249).
pub fn question_scope<'a>(ends: impl IntoIterator<Item = &'a Scope>) -> Option<Scope> {
    ends.into_iter()
        .max_by_key(|s| (s.project.is_some(), core::cmp::Reverse(*s)))
        .cloned()
}

pub fn question_can_raise(scope: &Scope, endpoint: &Scope) -> bool {
    scope.environment == endpoint.environment
        && (endpoint.project.is_none() || scope.project == endpoint.project)
}

#[cfg(test)]
mod boundary_tests {
    use super::*;

    #[test]
    fn project_question_can_raise_local_and_shared_nodes_only() {
        let shared = Scope::env("home");
        let project = Scope::project("home", "a");
        let other = Scope::project("home", "b");
        assert_eq!(
            question_scope([&shared, &other, &project]),
            Some(project.clone())
        );
        assert_eq!(
            question_scope([&project, &other, &shared]),
            Some(project.clone())
        );
        assert_eq!(question_scope([]), None);
        assert!(question_can_raise(&project, &project));
        assert!(question_can_raise(&project, &shared));
        assert!(!question_can_raise(&project, &other));
        assert!(!question_can_raise(&project, &Scope::env("work")));
        assert!(!question_can_raise(&shared, &project));
    }
}
