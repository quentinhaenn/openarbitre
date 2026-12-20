//! Module `repo`: `repo.files`, `repo.file` (ST-206 PR 1, RG-ST206-8, 9, 12, 13, 43), and the
//! declared-repository check the three reads share.

use std::path::Path;

use anvil_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, Module, ModuleStore, Output, Problem,
    Property, Schema, Store, StoreError, Value,
};
use anvil_diff::reads::{self, Content, ReadError};
use anvil_sqlite::SqliteStore;

use super::foundation::{action, list, object, prop, string, text};

pub struct Repo;

/// An integer schema bounded below (and above when `maximum` is set).
pub(crate) fn int(minimum: i64, maximum: Option<i64>) -> Schema {
    Schema::Integer {
        minimum: Some(minimum),
        maximum,
    }
}

/// The reads that run on a repository the pilot declared, on every caller path (RG-12).
pub(crate) const READS: [&str; 3] = ["repo.files", "repo.file", "diff.excerpt"];

/// RG-12: `input.repo` belongs to a declared project, else `repo_not_declared`; `Ok` for any other action.
/// Called once, by `call::execute`, the door every surface shares.
pub(crate) fn declared(name: &str, input: &Value, store: &SqliteStore) -> Result<(), ActionError> {
    if !READS.contains(&name) {
        return Ok(());
    }
    let repo = super::foundation::text(input, "repo").unwrap_or_default();
    let top = Some(Path::new(repo))
        .filter(|p| p.is_absolute())
        .and_then(|p| p.canonicalize().ok());
    let projects = crate::store::block_on(anvil_memory::ops::projects(store))
        .ok()
        .and_then(|r| r.ok())
        .unwrap_or_default();
    let known = top.is_some()
        && projects
            .iter()
            .flat_map(|p| &p.repos)
            .any(|r| crate::modules::foundation::memory::same_dir(r, repo));
    if !known {
        return Err(ActionError::refusal(
            "repo_not_declared",
            "the repository belongs to no declared project",
        ));
    }
    let root = anvil_diff::repo::root(Path::new(repo))?;
    if root.canonicalize().ok() != top {
        return Err(anvil_diff::report::not_a_repository(repo));
    }
    Ok(())
}

/// A read refusal as the surfaces show it; a git failure is `repository_unreadable`.
pub(crate) fn refused(e: ReadError) -> ActionError {
    match e {
        ReadError::Git(d) => anvil_diff::report::repository_unreadable(&d),
        e => ActionError::refusal(e.id(), e.to_string()),
    }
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
            prop("size", "Size in bytes.", true, int(0, None)),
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
        action: &'a str,
        input: Value,
        _ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            let root = Path::new(text(&input, "repo").unwrap_or_default());
            let rev = text(&input, "rev").unwrap_or_default();
            let s = |x: &str| Value::Str(x.into());
            if action == "repo.files" {
                let l = reads::list_under(root, rev, text(&input, "under").unwrap_or_default())
                    .map_err(refused)?;
                let files = l.files.iter().map(|f| s(f)).collect();
                return Ok(object([("rev", s(&l.rev)), ("files", Value::List(files))]));
            }
            let f = reads::read_file(root, rev, text(&input, "path").unwrap_or_default())
                .map_err(refused)?;
            let mut out = vec![
                ("rev", s(&f.rev)),
                ("path", s(&f.path)),
                (
                    "size",
                    Value::Int(i64::try_from(f.size).unwrap_or(i64::MAX)),
                ),
            ];
            match &f.content {
                Content::Text(t) => out.extend([("kind", s("text")), ("text", s(t))]),
                Content::Image { mime, bytes } => out.extend([
                    ("kind", s("image")),
                    ("mime", s(mime)),
                    ("bytes", s(&reads::base64(bytes))),
                ]),
            }
            Ok(object(out))
        })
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
