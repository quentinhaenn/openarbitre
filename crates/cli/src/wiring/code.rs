//! Module `code`: `code.map`, `code.slice`, `code.impact`, `code.symbol` over `arbitre_codegraph`
//! (ST-114; `.ctdd/stories/ST-114/`). Read-only, run in the repository of the working directory.

use std::path::{Component, Path, PathBuf};

use arbitre_codegraph::{EXTRACTOR_VERSION, Kind, Project, QueryError, Stats, index_tree};
use arbitre_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, Module, ModuleStore, Output, Problem,
    Property, Schema, Store, StoreError, Value,
};
use arbitre_diff::repo;

use super::foundation::{action, list, object, prop, string, text};

pub struct Code;

const CACHE: &str = "code-index.sqlite";
const SLICE_CAP: i64 = 20_000;

/// Runs `action` on a filled input from `cwd`, indexing through the cache at `db`.
/// Input is checked before the repository is read (`code_path_invalid`, `code_input_invalid`).
pub(super) fn run(
    action: &str,
    input: &Value,
    cwd: &Path,
    db: &Path,
) -> Result<Value, ActionError> {
    let (symbols, files) = (strings(input, "symbols"), strings(input, "files"));
    if action == "code.slice" && symbols.is_empty() == files.is_empty() {
        return Err(refusal(
            "code_input_invalid",
            "give exactly one of symbols and files",
        ));
    }
    let prefix = text(input, "path_prefix").unwrap_or("");
    if !rel_ok(prefix) || !files.iter().all(|f| rel_ok(f)) {
        return Err(refusal(
            "code_path_invalid",
            "paths are relative to the repository, without `..`",
        ));
    }
    let root = repo::root(cwd).map_err(unreadable)?;
    let names = repo::list(&root).map_err(unreadable)?;
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (indexed, stats) = index_tree(&root, &refs, db, EXTRACTOR_VERSION);
    let crates = crates(&root, &names);
    let crate_refs: Vec<(&str, &str)> = crates
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_str()))
        .collect();
    let project = Project::build(indexed, &crate_refs);
    let read = |p: &str| repo::read_file(&root, p).ok();
    match action {
        "code.map" => Ok(map(&project, prefix, stats)),
        "code.symbol" => Ok(symbol(&project, text(input, "query").unwrap_or(""), stats)),
        "code.slice" => slice(&project, input, &symbols, &files, &read, stats),
        _ => {
            let changed = strings(input, "changed_symbols");
            let refs: Vec<&str> = changed.iter().map(String::as_str).collect();
            let i = project.impact(&refs);
            Ok(object([
                ("symbols", strs(i.symbols)),
                ("files", strs(i.files)),
                ("tests", strs(i.tests)),
                ("unknown", strs(i.unknown)),
                ("stats", stats_value(stats)),
            ]))
        }
    }
}

fn refusal(id: &str, message: &str) -> ActionError {
    ActionError::refusal(id, message)
}

fn unreadable(_: ActionError) -> ActionError {
    refusal(
        "code_repo_unreadable",
        "the working directory is not a readable git repository",
    )
}

/// Relative, no `..`, no root or prefix component.
fn rel_ok(p: &str) -> bool {
    Path::new(p)
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn strings(input: &Value, key: &str) -> Vec<String> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    match o.get(key) {
        Some(Value::List(l)) => l
            .iter()
            .filter_map(|v| match v {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

fn int(input: &Value, key: &str) -> Option<i64> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    match o.get(key) {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    }
}

fn strs(v: Vec<String>) -> Value {
    Value::List(v.into_iter().map(Value::Str).collect())
}

fn stats_value(s: Stats) -> Value {
    object([
        ("parsed", Value::Int(s.parsed as i64)),
        ("hits", Value::Int(s.hits as i64)),
    ])
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Module => "mod",
        Kind::Struct => "struct",
        Kind::Enum => "enum",
        Kind::Trait => "trait",
        Kind::Impl => "impl",
        Kind::Fn => "fn",
        Kind::Const => "const",
        Kind::Type => "type",
        Kind::Macro => "macro",
        Kind::Interface => "interface",
        Kind::Component => "component",
    }
}

/// `(crate name, directory prefix)` of each `Cargo.toml` of the repository.
pub(super) fn crates(root: &Path, names: &[String]) -> Vec<(String, String)> {
    names
        .iter()
        .filter(|n| Path::new(n).file_name().is_some_and(|f| f == "Cargo.toml"))
        .filter_map(|n| {
            let name = package_name(&repo::read_file(root, n).ok()?)?;
            let dir = n.strip_suffix("Cargo.toml")?;
            Some((name, dir.to_string()))
        })
        .collect()
}

/// `name` of the `[package]` table.
// ponytail: line scan, not a TOML parser; a name split over lines is missed.
pub(super) fn package_name(toml: &str) -> Option<String> {
    let mut in_package = false;
    for line in toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t == "[package]";
            continue;
        }
        let value = t
            .strip_prefix("name")
            .and_then(|r| r.trim_start().strip_prefix('='));
        if let (true, Some(v)) = (in_package, value) {
            return v
                .trim()
                .strip_prefix('"')?
                .split('"')
                .next()
                .map(str::to_string);
        }
    }
    None
}

fn map(project: &Project, prefix: &str, stats: Stats) -> Value {
    let map_text = project.map(prefix);
    let files = map_text.lines().filter(|l| !l.starts_with(' ')).count();
    // ponytail: no cap on the map (the spec has none); the key stays so the shape matches slice.
    object([
        ("text", Value::Str(map_text)),
        ("files", Value::Int(files as i64)),
        ("truncated", Value::Bool(false)),
        ("stats", stats_value(stats)),
    ])
}

fn symbol(project: &Project, query: &str, stats: Stats) -> Value {
    let matches = project
        .symbol(query)
        .iter()
        .filter_map(|id| project.locate(id))
        .map(|l| {
            object([
                ("id", Value::Str(l.id)),
                ("kind", Value::Str(kind_name(l.kind).into())),
                ("file", Value::Str(l.file)),
                ("line", Value::Int(l.line as i64)),
            ])
        })
        .collect();
    object([
        ("matches", Value::List(matches)),
        ("stats", stats_value(stats)),
    ])
}

fn slice(
    project: &Project,
    input: &Value,
    symbols: &[String],
    files: &[String],
    read: &dyn Fn(&str) -> Option<String>,
    stats: Stats,
) -> Result<Value, ActionError> {
    let depth = int(input, "depth").unwrap_or(1) as usize;
    let max_bytes = int(input, "max_bytes").unwrap_or(SLICE_CAP) as usize;
    let targets: Vec<String> = if symbols.is_empty() {
        files.iter().flat_map(|f| project.ids_in_file(f)).collect()
    } else {
        symbols.to_vec()
    };
    let refs: Vec<&str> = targets.iter().map(String::as_str).collect();
    let s = project
        .slice(&refs, depth, max_bytes, read)
        .map_err(|e| match e {
            QueryError::Unknown(id) => {
                refusal("code_symbol_unknown", &format!("unknown symbol {id}"))
            }
        })?;
    Ok(object([
        ("bodies", Value::Str(s.body)),
        ("skeletons", strs(s.skeletons)),
        ("callers", strs(s.callers)),
        ("tests", strs(s.tests)),
        ("notes", strs(s.notes)),
        ("rules", strs(s.rules)),
        ("truncated", Value::Bool(s.truncated)),
        ("stats", stats_value(stats)),
    ]))
}

/// The store's directory, same default as the executor; no location means a private cache (`""`).
// ponytail: default store location only, `--store` is not seen here; the cache is keyed by blob sha, so a wrong dir only costs parses.
pub(super) fn cache_db() -> PathBuf {
    crate::store::location(None, |k| std::env::var_os(k), std::env::consts::OS)
        .ok()
        .and_then(|store| store.parent().map(|d| d.join(CACHE)))
        .unwrap_or_default()
}

fn stats_schema() -> Property {
    prop(
        "stats",
        "Files parsed and files read from the index cache.",
        true,
        Schema::Object(vec![
            prop("parsed", "Files parsed now.", true, int_schema()),
            prop("hits", "Files read from the cache.", true, int_schema()),
        ]),
    )
}

fn int_schema() -> Schema {
    Schema::Integer {
        minimum: None,
        maximum: None,
    }
}

fn names_schema() -> Schema {
    list(string(None))
}

fn output_of(props: Vec<Property>) -> Vec<Property> {
    let mut props = props;
    props.push(stats_schema());
    props
}

fn descriptors() -> Vec<ActionDescriptor> {
    let path_prefix = prop(
        "path_prefix",
        "Repository-relative path prefix; default the whole repository.",
        false,
        string(None),
    );
    vec![
        action(
            "code.impact",
            "Symbols, files and tests that depend on the changed symbols (reverse closure).",
            vec![prop(
                "changed_symbols",
                "Symbol ids that changed.",
                true,
                names_schema(),
            )],
            output_of(vec![
                prop("symbols", "Dependent symbol ids.", true, names_schema()),
                prop("files", "Their files.", true, names_schema()),
                prop("tests", "Test symbols among them.", true, names_schema()),
                prop(
                    "unknown",
                    "Requested ids the project does not know.",
                    true,
                    names_schema(),
                ),
            ]),
        ),
        action(
            "code.map",
            "Public signatures of the repository, one line per item, by file.",
            vec![path_prefix],
            output_of(vec![
                prop(
                    "text",
                    "The map: a file path, then its items indented.",
                    true,
                    string(None),
                ),
                prop("files", "Files in the map.", true, int_schema()),
                prop(
                    "truncated",
                    "Whether the map was cut.",
                    true,
                    Schema::Boolean,
                ),
            ]),
        ),
        action(
            "code.slice",
            "Source and neighbourhood of symbols or of the symbols of files, for an agent's context.",
            vec![
                prop(
                    "symbols",
                    "Symbol ids; exclusive with files.",
                    true,
                    names_schema(),
                ),
                prop(
                    "files",
                    "Repository-relative files; exclusive with symbols.",
                    true,
                    names_schema(),
                ),
                prop(
                    "depth",
                    "0: targets only; 1: their types and callees (default); 2: one more step.",
                    false,
                    Schema::Integer {
                        minimum: Some(0),
                        maximum: Some(2),
                    },
                ),
                prop(
                    "max_bytes",
                    "Cap on the bodies, in bytes (default 20000).",
                    false,
                    Schema::Integer {
                        minimum: Some(1),
                        maximum: None,
                    },
                ),
            ],
            output_of(vec![
                prop("bodies", "Source of the targets.", true, string(None)),
                prop(
                    "skeletons",
                    "Signatures of their neighbours.",
                    true,
                    names_schema(),
                ),
                prop("callers", "Direct callers.", true, names_schema()),
                prop(
                    "tests",
                    "Tests that reach the targets.",
                    true,
                    names_schema(),
                ),
                prop(
                    "notes",
                    "Empty until memory notes exist.",
                    true,
                    names_schema(),
                ),
                prop("rules", "Empty until rules exist.", true, names_schema()),
                prop(
                    "truncated",
                    "Whether the bodies were cut.",
                    true,
                    Schema::Boolean,
                ),
            ]),
        ),
        action(
            "code.symbol",
            "Symbols whose name matches the query: id, kind, file and line.",
            vec![prop("query", "Name or part of a name.", true, string(None))],
            output_of(vec![prop(
                "matches",
                "Matching symbols, best match first.",
                true,
                list(Schema::Object(vec![
                    prop("id", "Symbol id.", true, string(None)),
                    prop("kind", "Item kind.", true, string(None)),
                    prop("file", "File.", true, string(None)),
                    prop("line", "Line, 1-based.", true, int_schema()),
                ])),
            )]),
        ),
    ]
}

impl<S: Store> Module<S> for Code {
    fn id(&self) -> &'static str {
        "code"
    }

    /// The four read-only descriptors, ids sorted: impact, map, slice, symbol.
    fn actions(&self) -> Vec<ActionDescriptor> {
        descriptors()
    }

    /// `run` in the working directory, cache `code-index.sqlite` in the store's data directory.
    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        _ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            let cwd = std::env::current_dir().map_err(|_| {
                refusal("code_repo_unreadable", "cannot read the working directory")
            })?;
            run(action, &input, &cwd, &cache_db())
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

#[cfg(test)]
#[path = "code_tests.rs"]
mod tests;
