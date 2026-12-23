//! Taking a store over: it acts from this place again (`.ctdd/stories/ST-243/step-0.md` R-4).

use std::path::PathBuf;

use anvil_agents::resource::chantier_of_path;
use anvil_core::{ActionError, Change, LocalChange, RecordId, Status, Value};
use anvil_sqlite::SqliteStore;

use super::{Env, object};
use crate::store::{self, STORE_IS_COPY, block_on, map_apply, map_store, wait};

/// What a take-over would do to the open store.
struct Plan {
    /// The store file, links resolved.
    path: PathBuf,
    /// Sessions whose working copy is not under this folder's `worktrees`.
    sessions: Vec<RecordId>,
    /// Approvals not used, listed only when a session is released.
    approvals: Vec<RecordId>,
}

/// The present records of `agents/<category>` that `keep` accepts, given a field reader.
fn agents(
    store: &SqliteStore,
    category: &str,
    keep: impl Fn(&dyn Fn(&str) -> String) -> bool,
) -> Result<Vec<RecordId>, ActionError> {
    Ok(wait(anvil_core::Store::records(store, "agents", category))?
        .into_iter()
        .filter(|(_, st)| st.status == Status::Present)
        .filter(|(_, st)| keep(&|k| st.text(k).unwrap_or_default()))
        .map(|(r, _)| r)
        .collect())
}

fn plan(store: &SqliteStore) -> Result<Plan, ActionError> {
    let path = store.path().canonicalize().map_err(|e| {
        ActionError::tool_error("storage_unavailable", format!("the store's path: {e}"))
    })?;
    let folder = path
        .parent()
        .unwrap_or(&path)
        .to_string_lossy()
        .into_owned();
    let sessions = agents(store, "session", |t| {
        t("released") != "1" && chantier_of_path(&folder, &t("copy")).is_none()
    })?;
    let approvals = if sessions.is_empty() {
        Vec::new()
    } else {
        agents(store, "gesture", |t| !t("authorized").is_empty())?
    };
    Ok(Plan {
        path,
        sessions,
        approvals,
    })
}

fn counted(v: &[RecordId]) -> Value {
    Value::Int(i64::try_from(v.len()).unwrap_or(i64::MAX))
}

/// `{path, sessions, approvals}`, shown before the touch (`GET /api/presence`).
pub fn preview(store: &SqliteStore) -> Result<Value, ActionError> {
    let p = plan(store)?;
    Ok(object([
        ("path", Value::Str(p.path.display().to_string())),
        ("sessions", counted(&p.sessions)),
        ("approvals", counted(&p.approvals)),
    ]))
}

/// Refused on a dated backup, and beside another store at its place: both would share
/// `worktrees`, `sessions` and `exec`.
fn allowed(path: &std::path::Path) -> Result<(), ActionError> {
    let refused = |why: String| Err(ActionError::refusal(STORE_IS_COPY, why));
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if crate::backup::is_backup_name(&name) {
        return refused(format!(
            "{} is a dated backup and is not taken over: put it back over the store, or copy it under another name in an empty folder",
            path.display()
        ));
    }
    let failed = |e: std::io::Error| ActionError::tool_error("storage_unavailable", e.to_string());
    let folder = path.parent().unwrap_or(path);
    for entry in std::fs::read_dir(folder).map_err(failed)? {
        let home = entry.map_err(failed)?.file_name();
        let Some(other) = home.to_str().and_then(|n| n.strip_suffix(".home")) else {
            continue;
        };
        let other = folder.join(other);
        if other == path {
            continue;
        }
        // a store that cannot be read may be at its place
        if store::open_existing(&other)?.is_some_and(|s| s.at_place()) {
            return refused(format!(
                "{} is at its place in this folder: move this copy to a folder of its own, then take it over",
                other.display()
            ));
        }
    }
    Ok(())
}

/// Releases and cancels, then records the place last: cut short, the store stays a copy.
pub fn execute(env: &Env<'_>) -> Result<Value, ActionError> {
    let store = env.store;
    let answer = |path: &std::path::Path, released: &[RecordId], cancelled: &[RecordId]| {
        object([
            ("path", Value::Str(path.display().to_string())),
            ("released", counted(released)),
            ("cancelled", counted(cancelled)),
        ])
    };
    // nothing to take over: a session started elsewhere on purpose is left alone
    if store.at_place() {
        return Ok(answer(store.path(), &[], &[]));
    }
    let p = plan(store)?;
    allowed(&p.path)?;
    let set = |record: &RecordId, field: &str, value: &str| LocalChange {
        record: record.clone(),
        change: Change::field(field, value.as_bytes()),
        author: env.author,
    };
    let changes: Vec<_> = p
        .sessions
        .iter()
        .map(|r| set(r, "released", "1"))
        .chain(p.approvals.iter().map(|r| set(r, "authorized", "")))
        .collect();
    // the one write a copy accepts
    store.set_query_only(false).map_err(map_store)?;
    block_on(anvil_core::Store::apply_local(
        store,
        env.clock.now(),
        &changes,
    ))?
    .map_err(map_apply)?;
    store.take_place().map_err(map_store)?;
    Ok(answer(&p.path, &p.sessions, &p.approvals))
}
