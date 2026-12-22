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

pub fn descriptors() -> Vec<ActionDescriptor> {
    let submit = vec![
        word("kind", "sheet, da or review.", true),
        word("text", "The whole document, at most 256 KiB.", true),
    ];
    let show = vec![
        word("story", "Work item.", true),
        word(
            "kind",
            "sheet, da or review; absent: the latest of each.",
            false,
        ),
        prop("n", "Revision number.", false, int()),
        super::scope::project_input(),
    ];
    let row = vec![
        word("story", "Work item.", true),
        word("kind", "Document kind.", true),
        prop("n", "Revision number.", true, int()),
        word("author", "Session id.", true),
        word("role", "Role of the author.", true),
        word("at", "Time of the revision.", true),
        word("digest", "sha256 of the text, hex.", true),
        word("text", "The document.", true),
        word("ref", "`<story>.<kind>.<n>`.", true),
    ];
    vec![
        mutating(action(
            SUBMIT,
            "Writes a new revision of a document of your work item (role of its phase).",
            submit,
            vec![
                word("story", "Work item.", true),
                word("kind", "Document kind.", true),
                prop("n", "Revision number.", true, int()),
                word("digest", "sha256 of the stored text, hex.", true),
            ],
        )),
        action(
            SHOW,
            "Reads the revisions of the documents of a work item.",
            show,
            vec![prop("docs", "Revisions.", true, list(Schema::Object(row)))],
        ),
    ]
}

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

impl<R: anvil_core::Repo> Agents<R> {
    /// `doc.submit` (a proven session on its own work item) and `doc.show`.
    pub(super) async fn docs_action<S: Store>(
        &self,
        _action: &str,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("ST-197 T-9")
    }
}

#[cfg(test)]
#[path = "agents_docs_tests.rs"]
mod tests;
