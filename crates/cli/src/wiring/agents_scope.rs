//! Project scope of the four categories `chantier`, `epic`, `milestone`, `phase_verdict`
//! (ST-134): the project of a repo, find by name, rows, legacy adoption. Skeleton.
#![allow(dead_code)] // ST-134 skeleton: wired by the coder

use arbitre_core::{ActionError, Change, ModuleStore, ProjectRef, RecordState, Store};

/// The optional `project` input of an action that takes a name (RG-134-3).
pub(super) fn project_input() -> arbitre_core::Property {
    super::word(
        "project",
        "Project that holds the name; needed when two projects hold it.",
        false,
    )
}

/// The project registry as the module reads it (`Context.projects`).
pub(super) trait ProjectOf {
    /// The one project that owns `repo`; `None` for none or for two.
    fn of_repo(&self, repo: &str) -> Option<String>;
    /// How many projects exist.
    fn count(&self) -> usize;
    /// Their names, sorted.
    fn names(&self) -> Vec<String>;
}

/// `ProjectOf` over `Context.projects`, repos compared by canonical path.
pub(super) struct Registry<'a>(pub &'a [ProjectRef]);

impl ProjectOf for Registry<'_> {
    fn of_repo(&self, _repo: &str) -> Option<String> {
        None // skeleton
    }
    fn count(&self) -> usize {
        0 // skeleton
    }
    fn names(&self) -> Vec<String> {
        Vec::new() // skeleton
    }
}

/// Who reads: the pilot reads every project, a session its own (RG-134-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope<'a> {
    Pilot,
    Session(&'a str),
}

/// A record found by name.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Found {
    One {
        key: String,
        state: RecordState,
        legacy: bool,
    },
    /// The projects that hold the name (`""` for a legacy record).
    Ambiguous(Vec<String>),
    None,
}

/// One record of a category, for a list.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Row {
    /// The record's `project` field, empty for a legacy record.
    pub project: String,
    pub name: String,
    pub key: String,
    pub state: RecordState,
}

/// The project of `repo`, else `project_required` (none or two owners) (RG-134-2).
pub(super) fn project_of_repo(
    projects: &impl ProjectOf,
    repo: &str,
) -> Result<String, ActionError> {
    let _ = (projects, repo);
    Err(ActionError::refusal("skeleton", "todo")) // skeleton
}

/// The record `name` of `category` (RG-134-3): `project` given picks that project's, else the
/// one holder, `Ambiguous` when two projects hold it.
pub(super) async fn find<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl ProjectOf,
    scope: Scope<'_>,
    category: &str,
    name: &str,
    project: Option<&str>,
) -> Result<Found, ActionError> {
    let _ = (view, projects, scope, category, name, project);
    Ok(Found::None) // skeleton
}

/// The records of `category` the `scope` may read, with their project (RG-134-3).
pub(super) async fn rows<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl ProjectOf,
    scope: Scope<'_>,
    category: &str,
) -> Result<Vec<Row>, ActionError> {
    let _ = (view, projects, scope, category);
    Ok(Vec::new()) // skeleton
}

/// The writes that move every legacy record of the four categories under the one project,
/// old keys deleted; empty with two or more projects or when nothing is legacy (RG-134-4).
pub(super) async fn adopt<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl ProjectOf,
) -> Result<Vec<(String, String, Change)>, ActionError> {
    let _ = (view, projects);
    Ok(Vec::new()) // skeleton
}

#[cfg(test)]
#[path = "agents_scope_tests.rs"]
mod tests;
