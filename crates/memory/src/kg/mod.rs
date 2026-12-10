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
