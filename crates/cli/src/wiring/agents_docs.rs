//! Documents of a work item in the store: `story_doc` records, one per revision (ST-197 RG-197-2, 3, 4, 19, 21).
//! Rules: `anvil_agents::work`. Specs: `.ctdd/stories/ST-197/01_story.md`.
#![allow(dead_code)] // ST-197 PR 2 skeleton: removed by its implementation

use anvil_agents::work::{DocKind, DocRef};

use super::*;

pub const SUBMIT: &str = "agents.story.doc.submit";
pub const SHOW: &str = "agents.story.doc.show";
pub const NAMES: [&str; 2] = [SUBMIT, SHOW];

/// Record `<story>.<kind>.<n>`, scoped by project; fields `story`, `kind`, `n`, `author`, `role`, `at` (ms), `digest`, `text`, `project`.
pub(super) const DOC_CAT: &str = "story_doc";

/// One stored revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Revision {
    pub doc: DocRef,
    /// Session id.
    pub author: String,
    pub role: String,
    pub at: u64,
    pub text: String,
}

/// Every revision of `story` in `project`, in kind order, latest first; a record that does not decode is an error.
pub(super) async fn revisions<S: Store>(
    _view: &ModuleStore<'_, S>,
    _project: &str,
    _story: &str,
) -> Result<Vec<Revision>, ActionError> {
    todo!("ST-197 T-9")
}

/// The latest revision of each kind, from the result of `revisions`.
pub(super) fn latest(_all: &[Revision]) -> Vec<Revision> {
    todo!("ST-197 T-9")
}

/// sha256 of `work::docs_preimage` of `latest`; empty when there is none (RG-197-9, RG-197-20).
pub(super) fn docs_digest(_latest: &[Revision]) -> String {
    todo!("ST-197 T-9")
}

/// The latest revision of `kind`, for the freshness of a `cycle_doc_revision` (RG-197-21).
pub(crate) async fn latest_doc_ref<S: Store>(
    _view: &ModuleStore<'_, S>,
    _project: &str,
    _story: &str,
    _kind: DocKind,
) -> Result<Option<DocRef>, String> {
    todo!("ST-197 T-21")
}

/// Whether this revision, with this digest, is stored in `project`; `Err` only when the store cannot be read (RG-197-21).
pub(crate) async fn doc_ref_exists<S: Store>(
    _view: &ModuleStore<'_, S>,
    _project: &str,
    _doc: &DocRef,
) -> Result<bool, String> {
    todo!("ST-197 T-21")
}
