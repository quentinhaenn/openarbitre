//! Project scope of the four categories `chantier`, `epic`, `milestone`, `phase_verdict`
//! (ST-134): the project of a repo, find by name, rows, legacy adoption.

use anvil_agents::key;
use anvil_agents::refusal::{LEGACY_UNSCOPED, NAME_AMBIGUOUS, PROJECT_REQUIRED};
use anvil_core::{
    ActionError, Change, Context, ModuleStore, ProjectRef, RecordState, Status, Store, StoreError,
};

/// The optional `project` input of an action that takes a name (RG-134-3).
pub(super) fn project_input() -> anvil_core::Property {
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

impl Registry<'_> {
    /// How many projects own `repo`.
    pub(super) fn owners(&self, repo: &str) -> usize {
        let same = crate::modules::foundation::memory::same_dir;
        self.0
            .iter()
            .filter(|p| p.repos.iter().any(|r| same(r, repo)))
            .count()
    }
}

impl ProjectOf for Registry<'_> {
    fn of_repo(&self, repo: &str) -> Option<String> {
        if repo.is_empty() {
            return None;
        }
        let same = crate::modules::foundation::memory::same_dir;
        let mut hits = self
            .0
            .iter()
            .filter(|p| p.repos.iter().any(|r| same(r, repo)));
        let first = hits.next()?.name.clone();
        hits.next().is_none().then_some(first)
    }
    fn count(&self) -> usize {
        self.names().len()
    }
    fn names(&self) -> Vec<String> {
        let mut n: Vec<String> = self.0.iter().map(|p| p.name.clone()).collect();
        n.sort();
        n.dedup();
        n
    }
}

/// Who reads: the pilot reads every project, a session its own (RG-134-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope<'a> {
    Pilot,
    Session(&'a str),
}

impl<'a> Scope<'a> {
    /// The scope of a caller whose session project is `who` (`None`: the pilot).
    pub(super) fn of(who: &'a Option<String>) -> Self {
        who.as_deref().map_or(Scope::Pilot, Scope::Session)
    }
}

/// A record found by name.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Found {
    One {
        key: String,
        state: Box<RecordState>,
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

/// The four categories keyed by project (RG-134-1).
pub(super) const CATEGORIES: [&str; 4] = ["chantier", "epic", "milestone", "phase_verdict"];

/// The project of `repo`, else `project_required` (none or two owners) (RG-134-2).
pub(super) fn project_of_repo(
    projects: &impl ProjectOf,
    repo: &str,
) -> Result<String, ActionError> {
    projects.of_repo(repo).ok_or_else(|| {
        let why = format!("{repo}: no project owns this repository, or two do");
        ActionError::refusal(PROJECT_REQUIRED, why)
    })
}

/// A session on `repo` belongs to the item `(project, its repo)`; a legacy item (no project)
/// has the scope of its repository.
pub(super) fn is_of(
    projects: &impl ProjectOf,
    repo: &str,
    (project, item_repo): (&str, &str),
) -> bool {
    match project {
        "" => same_scope(projects, repo, item_repo),
        p => projects.of_repo(repo).as_deref() == Some(p),
    }
}

/// The project prefix a session's copy was cut under (`<data>/worktrees/p-<hex>/…`).
fn copy_prefix(copy: &str) -> Option<&str> {
    let parts: Vec<&str> = copy.split('/').collect();
    let cut = |w: &&[&str]| w[0] == "worktrees" && key::is_prefix(w[1]);
    parts.windows(2).rfind(cut).map(|w| w[1])
}

/// The project session `rec` was started for: the one its copy was cut for, else the owner of its
/// repository (a repository may change project while its sessions live on, RG-134-3).
pub(super) fn session_project(
    projects: &impl ProjectOf,
    rec: &super::session::Rec,
) -> Option<String> {
    match copy_prefix(&rec.copy) {
        Some(p) => projects.names().into_iter().find(|n| key::id("p-", n) == p),
        None => projects.of_repo(&rec.repo),
    }
}

/// The key of the work item session `rec` works for, in the project of `session_project`.
pub(super) fn session_item_key(projects: &impl ProjectOf, rec: &super::session::Rec) -> String {
    match copy_prefix(&rec.copy) {
        Some(prefix) => format!("{prefix}/{}", rec.chantier),
        None => match projects.of_repo(&rec.repo) {
            Some(p) => key::scoped(&p, &rec.chantier),
            None => rec.chantier.clone(),
        },
    }
}

/// `rec` works for the item stored under `item` on `item_repo`; a legacy item (bare key) has the
/// scope of its repository.
pub(super) fn works_for(
    projects: &impl ProjectOf,
    rec: &super::session::Rec,
    item: &str,
    item_repo: &str,
) -> bool {
    match key::unscope(item) {
        (Some(_), _) => session_item_key(projects, rec) == item,
        (None, name) => rec.chantier == name && same_scope(projects, &rec.repo, item_repo),
    }
}

/// Two sessions work for the same work item.
pub(super) fn same_item(
    projects: &impl ProjectOf,
    a: &super::session::Rec,
    b: &super::session::Rec,
) -> bool {
    works_for(projects, a, &session_item_key(projects, b), &b.repo)
}

/// The work item `rec` works for: its own key's record, else the legacy one of its scope.
pub(super) async fn session_item<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl ProjectOf,
    rec: &super::session::Rec,
) -> Result<Option<super::chantier::Stored>, ActionError> {
    for k in [session_item_key(projects, rec), rec.chantier.clone()] {
        if let Some(st) = super::chantier::load(view, &k).await?
            && works_for(projects, rec, &st.key, &st.repo)
        {
            return Ok(Some(st));
        }
    }
    Ok(None)
}

/// The repository of a scoped `row` now belongs to another project.
pub(super) fn moved(projects: &impl ProjectOf, row: &Row) -> bool {
    let owner = projects.of_repo(&row.state.text("repo").unwrap_or_default());
    !row.project.is_empty() && owner.is_some_and(|p| p != row.project)
}

/// `project` holds `row`; a legacy record only while that project is the only one.
pub(super) fn held_by(projects: &impl ProjectOf, row: &Row, project: &str) -> bool {
    match key::unscope(&row.key).0 {
        Some(_) => row.project == project,
        None => projects.names() == [project],
    }
}

/// Two repositories belong to the same project, or are the same one when neither has a project.
pub(super) fn same_scope(projects: &impl ProjectOf, a: &str, b: &str) -> bool {
    match (projects.of_repo(a), projects.of_repo(b)) {
        (None, None) => crate::modules::foundation::memory::same_dir(a, b),
        (a, b) => a == b,
    }
}

/// Present records of `category` the `scope` may read, with their project (`""` when legacy).
async fn visible<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl ProjectOf,
    scope: Scope<'_>,
    category: &str,
) -> Result<Vec<Row>, ActionError> {
    let mine = match scope {
        Scope::Pilot => None,
        Scope::Session(p) => Some(key::id("p-", p)),
    };
    let one = projects.count() == 1;
    let mut out = Vec::new();
    for (k, st) in view.records(category).await.map_err(store_error)? {
        if st.status != Status::Present {
            continue;
        }
        let (prefix, name) = key::unscope(&k);
        let (project, ok) = match (prefix, &mine) {
            (Some(p), Some(m)) => (st.text("project").unwrap_or_default(), p == m),
            (Some(_), None) => (st.text("project").unwrap_or_default(), true),
            (None, Some(_)) => (String::new(), one),
            (None, None) => (String::new(), true),
        };
        if ok {
            let name = name.to_string();
            out.push(Row {
                project,
                name,
                key: k,
                state: st,
            });
        }
    }
    out.sort_by(|a, b| (&a.name, &a.project).cmp(&(&b.name, &b.project)));
    Ok(out)
}

fn store_error(e: StoreError) -> ActionError {
    ActionError::tool_error("store_error", format!("{e:?}"))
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
    let mut hits: Vec<Row> = visible(view, projects, scope, category)
        .await?
        .into_iter()
        .filter(|r| r.name == name)
        .collect();
    hits.retain(|r| project.is_none_or(|p| held_by(projects, r, p)));
    Ok(match hits.len() {
        0 => Found::None,
        1 => {
            let r = hits.remove(0);
            let legacy = key::unscope(&r.key).0.is_none();
            Found::One {
                key: r.key,
                state: Box::new(r.state),
                legacy,
            }
        }
        _ => {
            let mut who: Vec<String> = hits.into_iter().map(|r| r.project).collect();
            who.sort();
            Found::Ambiguous(who)
        }
    })
}

/// The records of `category` the `scope` may read, with their project (RG-134-3).
pub(super) async fn rows<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl ProjectOf,
    scope: Scope<'_>,
    category: &str,
) -> Result<Vec<Row>, ActionError> {
    visible(view, projects, scope, category).await
}

/// The writes that move every legacy record of the four categories under the one project,
/// old keys deleted; empty with two or more projects or when nothing is legacy (RG-134-4).
pub(super) async fn adopt<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl ProjectOf,
) -> Result<Vec<(String, String, Change)>, ActionError> {
    let names = projects.names();
    let [project] = names.as_slice() else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for cat in CATEGORIES {
        for (k, st) in view.records(cat).await.map_err(store_error)? {
            if st.status != Status::Present || key::unscope(&k).0.is_some() {
                continue;
            }
            let to = key::scoped(project, &k);
            for (field, w) in &st.fields {
                if let (Change::Field { value, .. }, true) = (&w.change, field.0 != "project") {
                    out.push((
                        cat.to_string(),
                        to.clone(),
                        Change::field(&field.0, &value.0),
                    ));
                }
            }
            out.push((
                cat.to_string(),
                to.clone(),
                Change::field("project", project.as_bytes()),
            ));
            out.push((cat.to_string(), k, Change::Delete));
        }
    }
    Ok(out)
}

/// The project of the calling session (`None`: the pilot or an unstarted identity); a session
/// with no single project gets `""` and reads nothing scoped.
pub(super) async fn caller_project<S: Store>(
    ctx: &Context<'_, S>,
) -> Result<Option<String>, ActionError> {
    let Some(rec) = super::session::caller(&ctx.store, ctx.principal.session()).await? else {
        return Ok(None);
    };
    Ok(Some(
        session_project(&Registry(ctx.projects), &rec).unwrap_or_default(),
    ))
}

/// `Found` of the caller's reach for `name`; `name_ambiguous` lists the holders.
pub(super) async fn resolve<S: Store>(
    ctx: &Context<'_, S>,
    category: &str,
    name: &str,
    project: &str,
) -> Result<Found, ActionError> {
    let who = caller_project(ctx).await?;
    let reg = Registry(ctx.projects);
    let project = (!project.is_empty()).then_some(project);
    match find(&ctx.store, &reg, Scope::of(&who), category, name, project).await? {
        Found::Ambiguous(who) => {
            let list: Vec<&str> = who
                .iter()
                .map(|p| if p.is_empty() { "(legacy)" } else { p })
                .collect();
            let why = format!(
                "{name} is held by several projects ({}): give `project`",
                list.join(", ")
            );
            Err(ActionError::refusal(NAME_AMBIGUOUS, why))
        }
        f => Ok(f),
    }
}

/// `resolve` for a read: the key and state, legacy included.
pub(super) async fn read<S: Store>(
    ctx: &Context<'_, S>,
    category: &str,
    name: &str,
    project: &str,
) -> Result<Option<(String, RecordState)>, ActionError> {
    Ok(match resolve(ctx, category, name, project).await? {
        Found::One { key, state, .. } => Some((key, *state)),
        _ => None,
    })
}

/// Legacy adoption (RG-134-4) then `resolve` for a write: a legacy record that stayed is refused.
pub(super) async fn write_target<S: Store>(
    ctx: &Context<'_, S>,
    category: &str,
    name: &str,
    project: &str,
) -> Result<Option<(String, RecordState)>, ActionError> {
    adopt_now(ctx).await?;
    match resolve(ctx, category, name, project).await? {
        Found::One { legacy: true, .. } => Err(legacy_refusal(name)),
        Found::One { key, state, .. } => Ok(Some((key, *state))),
        _ => Ok(None),
    }
}

pub(super) fn legacy_refusal(name: &str) -> ActionError {
    let why =
        format!("{name} is a legacy record and several projects exist: not adopted, read-only");
    ActionError::refusal(LEGACY_UNSCOPED, why)
}

/// Applies `adopt` (once: nothing is legacy afterwards).
pub(super) async fn adopt_now<S: Store>(ctx: &Context<'_, S>) -> Result<(), ActionError> {
    let w = adopt(&ctx.store, &Registry(ctx.projects)).await?;
    if w.is_empty() {
        return Ok(());
    }
    ctx.store.apply(&w).await.map_err(crate::store::map_apply)?;
    Ok(())
}

#[cfg(test)]
#[path = "agents_scope_tests.rs"]
mod tests;
