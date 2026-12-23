//! Module `repo`: `repo.files`, `repo.file` (ST-206 PR 1, RG-ST206-8, 9, 12, 13, 43), and the
//! declared-repository checks of the reads, `law.verify` and `law.compile`.

use std::path::Path;

use anvil_agents::resource::scoped_chantier_of_path;
use anvil_core::{
    ActionDescriptor, ActionError, Author, Clock, Context, LocalBoxFuture, Module, ModuleStore,
    Output, Principal, Problem, Property, Schema, Store, StoreError, Value,
};
use anvil_diff::checkout;
use anvil_diff::reads::{self, Content, ReadError};
use anvil_memory::record::Project;
use anvil_sqlite::SqliteStore;

use super::foundation::{action, list, object, prop, string, text};
use crate::modules::agents::{data_dir, proven};

pub struct Repo;

/// An integer schema bounded below (and above when `maximum` is set).
pub(crate) fn int(minimum: i64, maximum: Option<i64>) -> Schema {
    Schema::Integer {
        minimum: Some(minimum),
        maximum,
    }
}

/// The reads that run on a repository the pilot declared, on every caller path (RG-12).
pub(crate) const READS: [&str; 4] = ["repo.files", "repo.file", "diff.excerpt", "law.check"];

/// The actions held to `verifiable`: they run or write in a repository.
pub(crate) const HELD: [&str; 2] = ["law.verify", "law.compile"];

/// RG-12: `input.repo` belongs to a declared project, else `repo_not_declared`; those of `HELD`
/// have their own rule (`verifiable`); any other action passes. Gives back the input to run: for
/// those two, `repo` is the directory that was checked.
/// Called once, by `call::execute`, the door every surface shares.
pub(crate) fn declared(
    name: &str,
    mut input: Value,
    store: &SqliteStore,
    principal: &Principal,
    clock: &dyn Clock,
) -> Result<Value, ActionError> {
    if HELD.contains(&name) {
        let cwd = std::env::current_dir().map_err(|_| not_allowed("no working directory"))?;
        let top = verifiable(&input, &cwd, principal, store, clock)?;
        // a `repo` that is not text stays, for the schema to refuse
        if let (Some(top), Value::Object(o)) = (top, &mut input)
            && matches!(o.get("repo"), None | Some(Value::Str(_)))
        {
            o.insert("repo".into(), Value::Str(top));
        }
        return Ok(input);
    }
    if !READS.contains(&name) {
        return Ok(input);
    }
    let repo = super::foundation::text(&input, "repo").unwrap_or_default();
    let top = Some(Path::new(repo))
        .filter(|p| p.is_absolute())
        .and_then(|p| p.canonicalize().ok());
    let projects = projects(store).unwrap_or_default();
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
    Ok(input)
}

fn not_allowed(why: impl Into<String>) -> ActionError {
    ActionError::refusal("repo_not_declared", why)
}

fn projects(store: &SqliteStore) -> Option<Vec<Project>> {
    crate::store::block_on(anvil_memory::ops::projects(store))
        .ok()
        .and_then(|r| r.ok())
}

/// `top` (canonical) is one of `repos`, or a worktree git lists for one of them (RG-209-36).
fn registered(top: &Path, repos: &[&String]) -> bool {
    let is = |dir: &Path, want: &Path| dir.canonicalize().is_ok_and(|d| d == want);
    let declared = |d: &Path| repos.iter().any(|r| is(Path::new(r), d));
    // asked to the declared main checkout: the `.git` of `top` alone proves nothing
    declared(top)
        || checkout::main_tree(top)
            .and_then(|m| m.canonicalize().map_err(|e| e.to_string()))
            .is_ok_and(|main| {
                declared(&main)
                    && checkout::worktrees(&main).is_ok_and(|l| l.iter().any(|w| is(w, top)))
            })
}

/// RG-209-36: where `law.verify` and `law.compile` may run, per caller (docs/contract/ST-209.md), else `repo_not_declared`.
/// Gives the canonical top level it checked; `None` when the caller has no limit.
pub(crate) fn verifiable(
    input: &Value,
    cwd: &Path,
    principal: &Principal,
    store: &SqliteStore,
    clock: &dyn Clock,
) -> Result<Option<String>, ActionError> {
    let session = match principal {
        // ponytail: no `ANVIL_SESSION` reads as the local command line; ceiling in the contract.
        Principal::LocalCli => return Ok(None),
        Principal::Pilot => None,
        Principal::Agent { session } => session.as_deref(),
        Principal::UntrustedClient => {
            return Err(not_allowed("an untrusted client may use no repository"));
        }
    };
    let view = ModuleStore::new(store, "agents", Author::Assistant, clock);
    let me = crate::store::block_on(proven(&view, session))
        .and_then(|r| r)
        .map_err(|e| not_allowed(format!("the session cannot be checked: {}", e.message())))?;
    let dir = cwd.join(text(input, "repo").unwrap_or_default());
    let top = anvil_diff::repo::root(&dir)?
        .canonicalize()
        .map_err(|_| not_allowed("the repository cannot be read"))?;
    let projects = projects(store).ok_or_else(|| not_allowed("the projects cannot be read"))?;
    let repos: Vec<&String> = match &me {
        Some(s) => {
            if !Path::new(&s.copy).canonicalize().is_ok_and(|c| c == top) {
                return Err(not_allowed("a session uses its own working copy only"));
            }
            let data = data_dir(store.path()).display().to_string();
            // ST-209 G3: the project the copy was cut for, else the repository's (#594)
            let cut = scoped_chantier_of_path(&data, &s.copy).and_then(|(p, _)| p);
            let mine = |r: &String| crate::modules::foundation::memory::same_dir(r, &s.repo);
            projects
                .iter()
                .filter(|p| match &cut {
                    Some(c) => *c == anvil_agents::key::id("p-", &p.name),
                    None => p.repos.iter().any(mine),
                })
                .flat_map(|p| &p.repos)
                .collect()
        }
        None => projects.iter().flat_map(|p| &p.repos).collect(),
    };
    if registered(&top, &repos) {
        let top = top.into_os_string().into_string();
        return top
            .map(Some)
            .map_err(|_| not_allowed("the repository's path is not text"));
    }
    Err(not_allowed(if me.is_some() {
        "the working copy belongs to no repository of the session's project"
    } else {
        "neither a repository of a declared project nor a worktree git lists for one"
    }))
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
    let mut input = at(prop(
        "under",
        "A directory path, or empty for the whole tree.",
        true,
        string(Some(4096)),
    ));
    input.push(prop(
        "since",
        "A commit, 40 lowercase hex: list what changed from it to rev, which must then be hex too.",
        false,
        string(Some(200)),
    ));
    let change = Schema::Object(vec![
        prop("path", "The changed path.", true, string(None)),
        prop(
            "kind",
            "added, modified, deleted or renamed.",
            true,
            Schema::Enum(
                ["added", "modified", "deleted", "renamed"]
                    .map(String::from)
                    .into(),
            ),
        ),
        prop("old_path", "The path before a rename.", false, string(None)),
        prop(
            "file",
            "Every side is a regular file.",
            true,
            Schema::Boolean,
        ),
        prop(
            "mode_changed",
            "True when the file became executable or stopped being so.",
            false,
            Schema::Boolean,
        ),
    ]);
    action(
        "repo.files",
        "Lists the regular files of a commit's tree under a directory, or with since every path changed between two commits, from git objects only; never fetches.",
        input,
        vec![
            prop("rev", "The commit read, 40 hex.", true, string(None)),
            prop("files", "Paths, byte-sorted.", true, list(string(None))),
            prop("since", "The commit compared with.", false, string(None)),
            prop(
                "changes",
                "With since: one row per changed path.",
                false,
                list(change),
            ),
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

/// One `changes` row; `old_path` and `mode_changed` only when they apply.
fn change_row(c: &reads::Change) -> Value {
    let s = |x: &str| Value::Str(x.into());
    let mut row = vec![
        ("path", s(&c.path)),
        ("kind", s(c.kind.as_str())),
        ("file", Value::Bool(c.file)),
    ];
    if let Some(old) = &c.old_path {
        row.push(("old_path", s(old)));
    }
    if c.mode_changed {
        row.push(("mode_changed", Value::Bool(true)));
    }
    object(row)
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
                let under = text(&input, "under").unwrap_or_default();
                if let Some(since) = text(&input, "since") {
                    let c = reads::changes(root, rev, since, under).map_err(refused)?;
                    let files = c.changes.iter().map(|r| s(&r.path)).collect();
                    let rows = c.changes.iter().map(change_row).collect();
                    return Ok(object([
                        ("rev", s(&c.rev)),
                        ("since", s(&c.since)),
                        ("files", Value::List(files)),
                        ("changes", Value::List(rows)),
                    ]));
                }
                let l = reads::list_under(root, rev, under).map_err(refused)?;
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
