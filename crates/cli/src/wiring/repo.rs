//! Module `repo`: `repo.files`, `repo.file` (ST-206 PR 1, RG-ST206-8, 9, 12, 13, 43), and the
//! declared-repository check the three reads share. Skeleton: bodies refuse with `not_implemented`.

use anvil_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, Module, ModuleStore, Output, Problem,
    Property, Schema, Store, StoreError, Value,
};
use anvil_sqlite::SqliteStore;

use super::foundation::{action, list, prop, string};

pub struct Repo;

/// The reads that run on a repository the pilot declared, on every caller path (RG-12).
pub(crate) const READS: [&str; 3] = ["repo.files", "repo.file", "diff.excerpt"];

/// RG-12: `input.repo` belongs to a declared project, else `repo_not_declared`; `Ok` for any other action.
/// Called once, by `call::execute`, the door every surface shares.
pub(crate) fn declared(
    name: &str,
    _input: &Value,
    _store: &SqliteStore,
) -> Result<(), ActionError> {
    if !READS.contains(&name) {
        return Ok(());
    }
    Err(skeleton("T-4"))
}

/// Skeleton refusal: keeps the conformance suite green while the bodies are red (never shipped).
pub(crate) fn skeleton(task: &str) -> ActionError {
    ActionError::refusal("not_implemented", format!("ST-206 {task}: skeleton"))
}

/// The `repo` and `rev` inputs of the two `repo.*` reads.
fn at(extra: Property) -> Vec<Property> {
    vec![
        prop(
            "repo",
            "Absolute path of a repository of a declared project (its top level).",
            true,
            string(None),
        ),
        prop(
            "rev",
            "A commit: 40 lowercase hex or a full refs/heads|remotes|tags name.",
            true,
            string(Some(200)),
        ),
        extra,
    ]
}

fn files_descriptor() -> ActionDescriptor {
    action(
        "repo.files",
        "Lists the regular files of a commit's tree under a directory, from git objects only; never fetches.",
        at(prop(
            "under",
            "A directory path, or empty for the whole tree.",
            true,
            string(Some(4096)),
        )),
        vec![
            prop("rev", "The commit read, 40 hex.", true, string(None)),
            prop("files", "Paths, byte-sorted.", true, list(string(None))),
        ],
    )
}

fn file_descriptor() -> ActionDescriptor {
    action(
        "repo.file",
        "Reads one file of a commit from git objects only: text, or an image as base64; never fetches.",
        at(prop(
            "path",
            "A file path of the tree.",
            true,
            string(Some(4096)),
        )),
        vec![
            prop("rev", "The commit read, 40 hex.", true, string(None)),
            prop("path", "The path read.", true, string(None)),
            prop(
                "size",
                "Size in bytes.",
                true,
                Schema::Integer {
                    minimum: Some(0),
                    maximum: None,
                },
            ),
            prop(
                "kind",
                "text or image.",
                true,
                Schema::Enum(vec!["text".into(), "image".into()]),
            ),
            prop("text", "The text, when kind is text.", false, string(None)),
            prop(
                "mime",
                "image/png, image/jpeg or image/svg+xml, when kind is image.",
                false,
                string(None),
            ),
            prop(
                "bytes",
                "Standard base64 of the file, when kind is image.",
                false,
                string(None),
            ),
        ],
    )
}

impl<S: Store> Module<S> for Repo {
    fn id(&self) -> &'static str {
        "repo"
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        vec![files_descriptor(), file_descriptor()]
    }

    fn execute<'a>(
        &'a self,
        _action: &'a str,
        _input: Value,
        _ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async { Err(skeleton("T-4")) })
    }

    /// No records: nothing to revalidate.
    fn revalidate<'a>(
        &'a self,
        _records: &'a [(String, String)],
        _view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        Box::pin(async { Ok(vec![]) })
    }
}
