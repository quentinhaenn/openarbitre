//! The current report of each pull request (ST-207 `02c_wave2b.md`, S1 to S8). The rules on a stored
//! report live in `anvil_diff::stored`; this file owns the records, the lock and the facts of the forge.

use std::path::Path;

use anvil_core::{ActionError, ModuleStore, Store, Value};
use anvil_diff::stored::Stored;
use anvil_sqlite::SqliteStore;

/// id `<owner/repo#n>/<stored id>`, field `body`; written once.
pub(super) const REPORT: &str = "report";
/// id `<owner/repo#n>` in lower case, fields `report` and `decided`.
pub(super) const CURRENT: &str = "current";

/// The actions that get `data_dir` and `forge`.
const WITH_FORGE: [&str; 3] = ["diff.report", "diff.interpret", "diff.interpretation.purge"];

/// Adds the directory of the store and what the last `prs.refresh` said of the pull request `pr`
/// (`forge`: `head`, `base_ref`, `base_oid`; absent when unknown), replacing what the caller sent.
pub(crate) fn with_forge(name: &str, input: Value, _store: &SqliteStore) -> Value {
    if !WITH_FORGE.contains(&name) {
        return input;
    }
    todo!("S1")
}

/// `<owner/repo#n>` in lower case.
pub(super) fn pr_key(_pr: &str) -> Option<String> {
    todo!("S1")
}

/// Both fields of `current/<pr>`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Current {
    pub report: String,
    pub decided: Option<String>,
}

pub(super) async fn current<S: Store>(
    _view: &ModuleStore<'_, S>,
    _pr: &str,
) -> Result<Option<Current>, ActionError> {
    todo!("S4")
}

/// The stored report `id` of `pr`; `report_unreadable` names it when it does not decode.
pub(super) async fn read<S: Store>(
    _view: &ModuleStore<'_, S>,
    _pr: &str,
    _id: &str,
) -> Result<Stored, ActionError> {
    todo!("S8")
}

/// `true` when the record `id` with `body` is not a stored report of that id.
pub(super) fn unreadable(_id: &str, _body: Option<&str>) -> bool {
    todo!("S8")
}

/// An exclusive lock on `<data>/<name>`, held until the file is dropped.
pub(super) fn lock(_data: &Path, _name: &str) -> Result<std::fs::File, ActionError> {
    todo!("S6")
}
