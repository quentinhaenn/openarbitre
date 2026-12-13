//! Store operations of the project registry.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use anvil_core::{ActionError, Author, Clock, ItemApplyError, Store, StoreError};

use crate::record::{ENVIRONMENTS, Out, PROJECT, Project, decode_project, folder_name, record};

pub type Failure = ItemApplyError;

fn refuse(id: &str, message: impl Into<String>) -> Failure {
    ActionError::refusal(id, message).into()
}

/// What every write needs: time, author of the write, and a seed unique to the call.
pub struct Ctx<'a> {
    pub clock: &'a dyn Clock,
    pub author: Author,
    pub seed: &'a str,
}

impl<'a> Ctx<'a> {
    pub fn new(clock: &'a dyn Clock, author: Author, seed: &'a str) -> Self {
        Self {
            clock,
            author,
            seed,
        }
    }
}

async fn state_of<S: Store>(
    store: &S,
    category: &str,
    id: &str,
) -> Result<Option<anvil_core::RecordState>, StoreError> {
    store.state(&record(category, id)).await
}

pub async fn project<S: Store>(store: &S, name: &str) -> Result<Option<Project>, StoreError> {
    let st = state_of(store, PROJECT, name).await?;
    Ok(st.and_then(|s| decode_project(name, &s).ok()))
}

/// Declared projects, by name.
pub async fn projects<S: Store>(store: &S) -> Result<Vec<Project>, StoreError> {
    let all = store.records(crate::record::MODULE, PROJECT).await?;
    Ok(all
        .iter()
        .filter_map(|(r, s)| decode_project(&r.id, s).ok())
        .collect())
}

/// Declares or replaces a project; a repository belongs to one project (RG-ST41-4.1).
pub async fn set_project<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    name: &str,
    environment: &str,
    repos: &[String],
) -> Result<(), Failure> {
    set_project_named(store, ctx, name, environment, repos, &[]).await
}

/// As `set_project`, with the stable name of each repository: `names[i]` names `repos[i]`, empty
/// for the folder name of the path. Two repositories of a project may not share a name
/// (`memory_repo_name_taken`); `names` is as long as `repos` (`memory_invalid`).
pub async fn set_project_named<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    name: &str,
    environment: &str,
    repos: &[String],
    names: &[String],
) -> Result<(), Failure> {
    let bad = |why: &str| refuse("memory_invalid", why);
    if name.trim().is_empty()
        || name.contains(':')
        || name == crate::record::GLOBAL
        || name == "unassigned"
    {
        return Err(bad(
            "the project name is empty, has a `:` or is `global` or `unassigned`",
        ));
    }
    if !ENVIRONMENTS.contains(&environment) {
        return Err(bad("the environment is `employer` or `personal`"));
    }
    if repos.is_empty() || repos.iter().any(|r| r.is_empty() || r.contains(':')) {
        return Err(bad("repositories are non-empty names without `:`"));
    }
    if !names.is_empty() && names.len() != repos.len() {
        return Err(bad("names and repositories are as long as each other"));
    }
    let finals: Vec<String> = repos
        .iter()
        .enumerate()
        .map(|(i, r)| match names.get(i) {
            Some(n) if !n.is_empty() => n.clone(),
            _ => folder_name(r),
        })
        .collect();
    if finals.iter().any(|n| n.is_empty() || n.contains(':')) {
        return Err(bad("repository names are non-empty without `:`"));
    }
    if let Some(n) = finals
        .iter()
        .enumerate()
        .find_map(|(i, n)| finals[..i].contains(n).then_some(n))
    {
        return Err(refuse(
            "memory_repo_name_taken",
            format!("two repositories of the project are named {n:?}"),
        ));
    }
    for other in projects(store).await?.iter().filter(|p| p.name != name) {
        if let Some(r) = repos.iter().find(|r| other.repos.contains(r)) {
            return Err(refuse(
                "memory_repo_taken",
                format!("{r:?} already belongs to the project {:?}", other.name),
            ));
        }
    }
    let mut out = Out::new(ctx.author);
    out.project(name, environment, repos, &finals);
    store.apply_local(ctx.clock.now(), &out.changes).await?;
    Ok(())
}

/// Removes the project record only: notes, epics and setup state stay and come back if the name is declared again.
pub async fn remove_project<S: Store>(store: &S, ctx: &Ctx<'_>, name: &str) -> Result<(), Failure> {
    if project(store, name).await?.is_none() {
        return Err(refuse(
            "memory_project_unknown",
            format!("no project named {name:?}"),
        ));
    }
    let change = anvil_core::LocalChange {
        record: record(PROJECT, name),
        change: anvil_core::Change::Delete,
        author: ctx.author,
    };
    store.apply_local(ctx.clock.now(), &[change]).await?;
    Ok(())
}
