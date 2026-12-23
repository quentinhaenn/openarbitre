//! Module `law`: `law.compile` (ST-132) and `law.verify` (ST-133) over `anvil_ctdd`.
//! Reads every `laws/*.law` of the repository, writes `laws/<domain>.spec`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anvil_agents::precheck::Finding;
use anvil_agents::sheet::Sheet;
use anvil_codegraph::{EXTRACTOR_VERSION, Kind, Project, index_tree, lang_of};
use anvil_core::{
    ActionDescriptor, ActionError, Change, Context, LocalBoxFuture, Module, ModuleStore, Output,
    Problem, Property, Schema, Status, Store, StoreError, Value,
};
use anvil_ctdd::check::{Exploration, Severity, explore};
use anvil_ctdd::diag::{Pos, Range, Source};
use anvil_ctdd::examples::Mark;
use anvil_ctdd::facts::{Explored, RuleFacts, draft, explored, mismatch, rule_facts};
use anvil_ctdd::revision::{Revision, Row, VerdictRecord, sha256_hex, stale};
use anvil_ctdd::sort::Sorts;
use anvil_ctdd::spec::{Spec, build, outdated, parse as parse_spec, print};
use anvil_ctdd::symbols::{Report, Sym, SymKind, Symbols, TaggedTest};
use anvil_ctdd::trace::{self, LawFile};
use anvil_ctdd::verdict::{Kind as VKind, Outcome, Verdict, Words, guarantee, records, verdicts};
use anvil_ctdd::{Diagnostic, parse::parse, sort::infer};
use anvil_diff::repo;

use super::code::crates;
use super::foundation::{action, list, mutating, object, prop, string, text};
use super::law_build::Build;
use crate::modules::agents::store_path;
use crate::modules::foundation::memory::same_dir;
use crate::store::{block_on, map_store, open_existing};

pub struct Law;

/// The `Symbols` port over the codegraph index.
struct Index {
    syms: Vec<Sym>,
    by_name: BTreeMap<String, Vec<usize>>,
    by_id: BTreeMap<String, usize>,
    tests: Vec<TaggedTest>,
    /// Ids of every function by last name, tests included.
    fns: BTreeMap<String, Vec<String>>,
    /// File of each function id.
    files: BTreeMap<String, String>,
}

fn last(id: &str) -> &str {
    id.rsplit("::").next().unwrap_or(id)
}

impl Index {
    fn build(p: &Project) -> Index {
        let ids = p.ids();
        let nodes: Vec<_> = ids
            .iter()
            .filter_map(|id| p.node_of(id).map(|(_, n)| (id, n)))
            .collect();
        // Type ids by their last name, to turn a field's type text into an id.
        let mut types: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (id, n) in &nodes {
            if !n.is_test && matches!(n.kind, Kind::Struct | Kind::Enum) {
                types.entry(last(id)).or_default().push(id);
            }
        }
        let mut ix = Index {
            syms: Vec::new(),
            by_name: BTreeMap::new(),
            by_id: BTreeMap::new(),
            tests: Vec::new(),
            fns: BTreeMap::new(),
            files: BTreeMap::new(),
        };
        for (id, n) in nodes {
            if n.kind == Kind::Fn {
                let same = ix.fns.entry(last(id).to_string()).or_default();
                same.push(id.clone());
                if let Some((file, _)) = p.node_of(id) {
                    ix.files.insert(id.clone(), file.to_string());
                }
            }
            if n.is_test {
                if !n.tags.is_empty() {
                    ix.tests.push(TaggedTest {
                        id: id.clone(),
                        tags: n.tags.clone(),
                    });
                }
                continue;
            }
            let names: Vec<String> = n.members.iter().map(|m| m.name.clone()).collect();
            let kind = match n.kind {
                Kind::Struct | Kind::Type | Kind::Interface => SymKind::Type,
                Kind::Enum => SymKind::Enum,
                Kind::Fn | Kind::Component => SymKind::Fn,
                Kind::Const => SymKind::Const,
                _ => continue,
            };
            ix.add(sym(id, kind, "", names));
            let parent = id.rsplit_once("::").map_or("", |x| x.0);
            for m in &n.members {
                let (mid, k, ty) = match n.kind {
                    Kind::Enum => (format!("{id}::{}", m.name), SymKind::Variant, String::new()),
                    _ => (
                        format!("{id}::{}", m.name),
                        SymKind::Field,
                        ty_id(&types, parent, &m.ty),
                    ),
                };
                ix.add(sym(&mid, k, &ty, Vec::new()));
            }
        }
        ix
    }

    fn functions(&self, name: &str) -> Vec<String> {
        self.fns.get(name).cloned().unwrap_or_default()
    }

    fn add(&mut self, s: Sym) {
        let i = self.syms.len();
        self.by_name
            .entry(last(&s.id).to_string())
            .or_default()
            .push(i);
        self.by_id.insert(s.id.clone(), i);
        self.syms.push(s);
    }
}

fn sym(id: &str, kind: SymKind, ty: &str, members: Vec<String>) -> Sym {
    Sym {
        id: id.to_string(),
        kind,
        ty: ty.to_string(),
        members,
    }
}

/// The id of the type named `ty` (same module first); the text when it names no single type.
fn ty_id(types: &BTreeMap<&str, Vec<&str>>, parent: &str, ty: &str) -> String {
    match types.get(ty).map(Vec::as_slice) {
        Some([one]) => one.to_string(),
        Some(many) => many
            .iter()
            .find(|id| id.rsplit_once("::").is_some_and(|x| x.0 == parent))
            .map_or_else(|| ty.to_string(), |id| id.to_string()),
        None => ty.to_string(),
    }
}

impl Symbols for Index {
    fn lookup(&self, name: &str) -> Vec<Sym> {
        self.by_name
            .get(name)
            .map(|v| v.iter().map(|&i| self.syms[i].clone()).collect())
            .unwrap_or_default()
    }
    fn member(&self, owner: &str, name: &str) -> Vec<Sym> {
        self.by_id
            .get(&format!("{owner}::{name}"))
            .map(|&i| vec![self.syms[i].clone()])
            .unwrap_or_default()
    }
    fn tagged_tests(&self) -> Vec<TaggedTest> {
        self.tests.clone()
    }
}

/// No code: the planning check of a story sheet reads laws only.
struct NoCode;

impl Symbols for NoCode {
    fn lookup(&self, _name: &str) -> Vec<Sym> {
        Vec::new()
    }
    fn member(&self, _owner: &str, _name: &str) -> Vec<Sym> {
        Vec::new()
    }
    fn tagged_tests(&self) -> Vec<TaggedTest> {
        Vec::new()
    }
}

fn line_of(file: &str, d: &Diagnostic) -> String {
    let at = if file.is_empty() {
        String::new()
    } else {
        format!("{file}:{}:{} ", d.line(), d.col())
    };
    format!("{at}{} {}", d.code, d.message)
}

fn refusal(id: &str, message: impl Into<String>) -> ActionError {
    ActionError::refusal(id, message.into())
}

fn is_law_path(p: &str) -> bool {
    p.strip_prefix("laws/")
        .is_some_and(|r| r.ends_with(".law") && !r.contains('/'))
}

/// Repository of the call: the input `repo` when given, else `cwd`.
fn repo_dir(input: &Value, cwd: &Path) -> std::path::PathBuf {
    text(input, "repo").map_or_else(|| cwd.to_path_buf(), std::path::PathBuf::from)
}

/// A diagnostic with its file and the pass that raised it (`syntax`, `sort`, `model_check`, `resolve`).
type Typed = (String, &'static str, Diagnostic);

/// Passes 1 to 3 (parse, sorts, explore) of every law: they need no code.
struct Front {
    typed: Vec<Typed>,
    blocked: bool,
    laws: Vec<LawFile>,
    explored: Vec<(Sorts, Exploration)>,
}

fn front(root: &Path, names: &[String]) -> Result<Front, ActionError> {
    let mut f = Front {
        typed: Vec::new(),
        blocked: false,
        laws: Vec::new(),
        explored: Vec::new(),
    };
    for p in names.iter().filter(|p| is_law_path(p)) {
        let text = repo::read_file(root, p)
            .map_err(|_| refusal("law_unreadable", format!("cannot read {p}")))?;
        let (law, diags) = parse(&text);
        f.blocked |= !diags.is_empty();
        f.typed.extend(
            diags
                .iter()
                .map(|d| (p.clone(), "syntax", d.clone().in_file(p))),
        );
        if !diags.is_empty() {
            continue;
        }
        // The file's stem names the domain (RG-209-26).
        let stem = stem_of(p);
        if law.domain != stem {
            f.blocked = true;
            let d = mismatch(stem, &text, &law.domain);
            f.typed
                .extend(d.map(|d| (p.clone(), "syntax", d.in_file(p))));
            continue;
        }
        let (sorts, sd) = infer(&law);
        f.blocked |= !sd.is_empty();
        f.typed
            .extend(sd.iter().map(|d| (p.clone(), "sort", d.clone().in_file(p))));
        let exp = explore(&law, &sorts);
        for x in exp.findings.iter().filter(|x| x.severity != Severity::Note) {
            f.blocked |= x.severity == Severity::Error;
            let d = x.to_diagnostic(&law).in_file(p);
            f.typed.push((p.clone(), "model_check", d));
        }
        f.explored.push((sorts, exp));
        f.laws.push(LawFile {
            path: p.clone(),
            law,
        });
    }
    Ok(f)
}

/// The code index of the files `names` of `root`, through the cache at `db`.
fn index(root: &Path, names: &[String], db: &Path) -> Index {
    // Fixture trees carry sample tags and are not this repository's code.
    let refs: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| !n.split('/').any(|d| d == "fixtures"))
        .collect();
    let (indexed, _) = index_tree(root, &refs, db, EXTRACTOR_VERSION);
    let crate_list = crates(root, names);
    let crate_refs: Vec<(&str, &str)> = crate_list
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_str()))
        .collect();
    Index::build(&Project::build(indexed, &crate_refs))
}

/// `a` for `laws/a.law`.
fn stem_of(path: &str) -> &str {
    path.strip_prefix("laws/")
        .and_then(|r| r.strip_suffix(".law"))
        .unwrap_or(path)
}

/// The committed spec at `path`, or why it cannot be used (RG-209-15).
fn read_spec(root: &Path, path: &str) -> Result<Spec, Diagnostic> {
    let whole = |code, message: String| Diagnostic {
        file: path.to_string(),
        range: None,
        code,
        severity: Severity::Error,
        source: Source::Verdict,
        message,
    };
    let text = repo::read_file(root, path)
        .map_err(|_| whole("spec_unreadable", "cannot read the .spec".into()))?;
    let spec = parse_spec(&text).map_err(|d| d.in_file(path))?;
    if spec_path(&spec.domain) != path {
        let said = format!("the .spec is of domain `{}`; compile again", spec.domain);
        return Err(whole("domain_mismatch", said));
    }
    Ok(spec)
}

/// Passes 4 and 5 (resolve against the code, trace against the committed specs) of the laws of `f`; the code index with the reports.
fn back(root: &Path, names: &[String], db: &Path, f: &Front) -> (Index, Vec<Report>) {
    let index = index(root, names, db);
    let mut reports: Vec<Report> = Vec::new();
    let mut committed: Vec<Spec> = Vec::new();
    for l in &f.laws {
        let path = spec_path(&l.law.domain);
        if root.join(&path).symlink_metadata().is_err() {
            continue;
        }
        match read_spec(root, &path) {
            Ok(s) => committed.push(s),
            Err(diag) => reports.push(Report {
                severity: Severity::Error,
                file: path,
                diag,
            }),
        }
    }
    for (l, (sorts, _)) in f.laws.iter().zip(&f.explored) {
        let r = anvil_ctdd::resolve::resolve(&l.law, sorts, &index, true);
        reports.extend(r.reports.into_iter().map(|mut x| {
            x.file = l.path.clone();
            x.diag.file = l.path.clone();
            x
        }));
    }
    reports.extend(trace::check(&trace::Input {
        laws: &f.laws,
        syms: &index,
        committed: &committed,
        base: &[],
        tasks: None,
        phase_skeleton_done: false,
    }));
    // What the trace hashes do not cover: one `spec_drift` per rule (RG-209-6).
    for (l, (sorts, exp)) in f.laws.iter().zip(&f.explored) {
        let Some(old) = committed.iter().find(|s| s.domain == l.law.domain) else {
            continue;
        };
        for id in outdated(old, &build(&l.law, sorts, &index, exp)) {
            let said = format!("rule {id} ");
            let known = reports.iter().any(|r| {
                r.file == l.path && r.diag.code == "spec_drift" && r.diag.message.starts_with(&said)
            });
            let Some(rule) = l.law.rules.iter().find(|r| r.id == id && !known) else {
                continue;
            };
            let message = format!("{said}differs from the committed .spec; compile again");
            let diag = Diagnostic::at(Source::Trace, "spec_drift", rule.line, 1, message);
            reports.push(Report {
                severity: Severity::Error,
                file: l.path.clone(),
                diag: diag.in_file(&l.path),
            });
        }
    }
    (index, reports)
}

/// A law, or what `law.compile` made of one.
fn law_or_spec(p: &str) -> bool {
    is_law_path(p) || (p.starts_with("laws/") && p.ends_with(".spec"))
}

/// The files of `root`; refused when a sparse checkout hides one that the law compiler reads.
fn listed(root: &Path) -> Result<Vec<String>, ActionError> {
    repo::refuse_left_out(root, |p| {
        law_or_spec(p) || lang_of(p).is_some() || anvil_diff::extract::paths::is_manifest(p)
    })?;
    repo::list(root)
}

/// Compiles the laws of the repository `cwd`; with `check`, writes nothing and refuses on any error or drift.
fn compile(input: &Value, cwd: &Path, db: &Path) -> Result<Value, ActionError> {
    let check =
        matches!(input, Value::Object(o) if matches!(o.get("check"), Some(Value::Bool(true))));
    let root = repo::root(cwd)?;
    let names = listed(&root)?;
    let f = front(&root, &names)?;
    let mut lines: Vec<String> = f.typed.iter().map(|(p, _, d)| line_of(p, d)).collect();
    if f.blocked {
        return Err(refusal("law_invalid", lines.join("\n")));
    }
    let (index, mut reports) = back(&root, &names, db, &f);
    let drift = reports.iter().any(|r| r.diag.code == "spec_drift");
    let unspecced = f
        .laws
        .iter()
        .any(|l| !root.join(spec_path(&l.law.domain)).is_file());
    if !check {
        // This compile writes the specs again.
        reports.retain(|r| r.diag.code != "spec_drift" && !r.file.ends_with(".spec"));
    }
    lines.extend(reports.iter().map(|r| line_of(&r.file, &r.diag)));
    let errors = reports.iter().any(|r| r.severity == Severity::Error);
    if check && (errors || drift || unspecced) {
        if unspecced {
            lines.push("spec_drift: a law has no compiled .spec".to_string());
        }
        return Err(refusal("law_check_failed", lines.join("\n")));
    }
    let mut written = Vec::new();
    if !check {
        // no write through a link: it could leave the repository that was checked
        let link = |p: &str| {
            std::fs::symlink_metadata(root.join(p)).is_ok_and(|m| m.file_type().is_symlink())
        };
        let specs = f.laws.iter().map(|l| spec_path(&l.law.domain));
        if let Some(p) = std::iter::once("laws".to_string())
            .chain(specs)
            .find(|p| link(p))
        {
            return Err(refusal("law_unwritable", format!("{p} is a symbolic link")));
        }
        for (l, (sorts, exp)) in f.laws.iter().zip(&f.explored) {
            let path = spec_path(&l.law.domain);
            let text = print(&build(&l.law, sorts, &index, exp));
            if std::fs::read_to_string(root.join(&path)).ok().as_deref() != Some(text.as_str()) {
                std::fs::write(root.join(&path), text)
                    .map_err(|_| refusal("law_unwritable", format!("cannot write {path}")))?;
            }
            written.push(Value::Str(path));
        }
    }
    Ok(object([
        ("written", Value::List(written)),
        (
            "diagnostics",
            Value::List(lines.into_iter().map(Value::Str).collect()),
        ),
    ]))
}

/// `(story, locked files)` of the `story_lock` records of the project owning `root` (ST-197 RG-197-11).
/// No store or no project: none, and nothing is created. An ended work item locks nothing.
fn story_locks(root: &Path) -> Result<Vec<(String, Vec<String>)>, ActionError> {
    let Some(db) = open_existing(&store_path()?)? else {
        return Ok(Vec::new());
    };
    // A linked worktree is not registered, its repository is.
    let main = anvil_diff::checkout::main_tree(root)
        .map_err(|e| anvil_diff::report::repository_unreadable(&e))?;
    let root = main.display().to_string();
    let projects = block_on(anvil_memory::ops::projects(&db))?.map_err(map_store)?;
    let Some(project) = projects
        .into_iter()
        .find(|p| p.repos.iter().any(|r| same_dir(r, &root)))
    else {
        return Ok(Vec::new());
    };
    // Same key as the lock: `<project>` and work item.
    let ended: Vec<String> = block_on(db.records("agents", "chantier"))?
        .map_err(map_store)?
        .into_iter()
        .filter(|(_, st)| st.text("end").is_some_and(|e| !e.is_empty()))
        .map(|(id, _)| id.id)
        .collect();
    let records = block_on(db.records("agents", "story_lock"))?.map_err(map_store)?;
    let mut out = Vec::new();
    for (id, st) in records {
        let ours =
            st.status == Status::Present && st.text("project").is_some_and(|p| p == project.name);
        if !ours || ended.contains(&id.id) {
            continue;
        }
        let story = st.text("story").map(|s| s.to_string());
        let files = st.text("lock").and_then(|l| {
            let v: serde_json::Value = serde_json::from_str(&l).ok()?;
            let files = v["files"].as_array()?.iter();
            files.map(|f| f[0].as_str().map(str::to_string)).collect()
        });
        let (Some(story), Some(files)) = (story, files) else {
            let why = format!("story_lock {}: unreadable", id.id);
            return Err(ActionError::tool_error("storage_corrupted", why));
        };
        out.push((story, files));
    }
    out.sort();
    Ok(out)
}

/// Stories of `locks` holding a file of `domain`.
fn locked_by(locks: &[(String, Vec<String>)], domain: &str) -> Vec<String> {
    let held = [format!("laws/{domain}.law"), spec_path(domain)];
    locks
        .iter()
        .filter(|(_, files)| files.iter().any(|f| held.contains(f)))
        .map(|(story, _)| story.clone())
        .collect()
}

fn pos_value(p: Pos) -> Value {
    object([
        ("line", Value::Int(i64::from(p.line))),
        ("col", Value::Int(i64::from(p.col))),
    ])
}

fn range_value(r: Range) -> Value {
    object([("start", pos_value(r.start)), ("end", pos_value(r.end))])
}

/// A diagnostic as served: the legacy fields (`kind` kept) and `file`, `severity`, `source`, `range` (absent for a whole-file finding).
fn typed_value(kind: &str, d: &Diagnostic) -> Value {
    let severity = match d.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Note => "note",
    };
    let mut kv = vec![
        ("line", Value::Int(i64::from(d.line()))),
        ("col", Value::Int(i64::from(d.col()))),
        ("code", Value::Str(d.code.to_string())),
        ("kind", Value::Str(kind.to_string())),
        ("message", Value::Str(d.message.clone())),
        ("file", Value::Str(d.file.clone())),
        ("severity", Value::Str(severity.into())),
        ("source", Value::Str(d.source.as_str().into())),
    ];
    if let Some(r) = d.range {
        kv.push(("range", range_value(r)));
    }
    object(kv)
}

/// Names of the crates the `\checks` of `specs` run in.
fn check_crates<'a>(specs: impl Iterator<Item = &'a Spec>) -> BTreeSet<String> {
    specs
        .flat_map(|s| s.rules.iter().flat_map(|r| r.checks.iter()))
        .filter_map(|c| {
            c.strip_prefix("rust:")?
                .split("::")
                .next()
                .map(str::to_string)
        })
        .collect()
}

/// Revision of `domain` read from the working tree now (RG-209-9); `clean` is the targeted `dirty` (D-1): tracked changes, and untracked files under `laws/` or in a verified package.
fn revision(root: &Path, names: &[String], domain: &str, spec: Option<&Spec>) -> Revision {
    let wanted = check_crates(spec.into_iter());
    let mut untracked: Vec<String> = vec!["laws".into()];
    untracked.extend(
        crates(root, names)
            .into_iter()
            .filter(|(n, _)| wanted.contains(n))
            .map(|(_, d)| {
                if d.is_empty() {
                    ".".into()
                } else {
                    d.trim_end_matches('/').to_string()
                }
            }),
    );
    let untracked: Vec<&str> = untracked.iter().map(String::as_str).collect();
    let hash =
        |p: String| std::fs::read(root.join(p)).map_or_else(|_| String::new(), |b| sha256_hex(&b));
    Revision {
        head: repo::head(root).unwrap_or_default(),
        clean: repo::clean(root, &untracked),
        law_hash: hash(format!("laws/{domain}.law")),
        spec_hash: hash(spec_path(domain)),
    }
}

/// The stored JSON text of `rec` (RG-209-8); an absent `cases`, `minimum` or `tests` is left out.
fn record_text(rec: &VerdictRecord) -> String {
    let rows: Vec<serde_json::Value> = rec
        .rows
        .iter()
        .map(|r| {
            let mut row = serde_json::json!({"id": r.id, "verdict": r.verdict, "detail": r.detail, "blocking": r.blocking});
            for (k, v) in [("cases", r.cases), ("minimum", r.minimum), ("tests", r.tests)] {
                if let Some(n) = v {
                    row[k] = n.into();
                }
            }
            if !r.examples_unread.is_empty() {
                row["examples_unread"] = r.examples_unread.clone().into();
            }
            row
        })
        .collect();
    serde_json::json!({
        "repo": rec.repo, "domain": rec.domain, "head": rec.rev.head, "clean": rec.rev.clean,
        "law_hash": rec.rev.law_hash, "spec_hash": rec.rev.spec_hash, "at": rec.at,
        "action": rec.action, "commands": rec.commands, "rows": rows,
    })
    .to_string()
}

/// A stored record; `None` when any field, revision included, is missing (RG-209-11).
fn parse_record(text: &str) -> Option<VerdictRecord> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let s = |k: &str| v[k].as_str().map(String::from);
    let rows = v["rows"]
        .as_array()?
        .iter()
        .map(|r| {
            let n = |k: &str| r[k].as_u64().and_then(|n| usize::try_from(n).ok());
            Some(Row {
                id: r["id"].as_str()?.into(),
                verdict: r["verdict"].as_str()?.into(),
                detail: r["detail"].as_str()?.into(),
                blocking: r["blocking"].as_bool()?,
                cases: n("cases"),
                minimum: n("minimum"),
                tests: n("tests"),
                examples_unread: r["examples_unread"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|i| i.as_u64().and_then(|i| usize::try_from(i).ok()))
                            .collect()
                    })
                    .unwrap_or_default(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(VerdictRecord {
        repo: s("repo")?,
        domain: s("domain")?,
        rev: Revision {
            head: s("head")?,
            clean: v["clean"].as_bool()?,
            law_hash: s("law_hash")?,
            spec_hash: s("spec_hash")?,
        },
        at: v["at"].as_u64()?,
        action: s("action")?,
        commands: v["commands"]
            .as_array()?
            .iter()
            .filter_map(|c| c.as_str().map(String::from))
            .collect(),
        rows,
    })
}

fn kind_of(word: &str) -> VKind {
    match word {
        "PASS" => VKind::Pass,
        "FAIL" => VKind::Fail,
        "VACUOUS" => VKind::Vacuous,
        "DRIFT" => VKind::Drift,
        _ => VKind::Missing,
    }
}

/// `explored` or `not_explored` of the law at `path`, as compiled by `f` (RG-209-20).
fn explored_of(f: &Front, path: &str) -> Explored {
    f.laws
        .iter()
        .zip(&f.explored)
        .find(|(l, _)| l.path == path)
        .map_or_else(
            || explored(None, None),
            |(l, (_, exp))| explored(Some(&l.law), Some(exp)),
        )
}

/// The one key of an `Explored`: `explored` or `not_explored`.
fn explored_entry(e: &Explored) -> (&'static str, Value) {
    match e {
        Explored::Explored { states, bound } => (
            "explored",
            object([
                (
                    "states",
                    Value::Int(i64::try_from(*states).unwrap_or(i64::MAX)),
                ),
                ("bound", Value::Int(i64::from(*bound))),
            ]),
        ),
        Explored::Not(r) => ("not_explored", Value::Str((*r).into())),
    }
}

/// Rule facts as served by `law.status` and `law.check` (RG-209-22).
fn rules_value(rules: &[RuleFacts]) -> Value {
    let strs = |v: &[String]| Value::List(v.iter().cloned().map(Value::Str).collect());
    Value::List(
        rules
            .iter()
            .map(|r| {
                let resolves = r
                    .resolves
                    .iter()
                    .map(|x| {
                        object([
                            ("term", Value::Str(x.term.clone())),
                            ("ids", strs(&x.ids)),
                            ("status", Value::Str(x.status.into())),
                        ])
                    })
                    .collect();
                let examples = r
                    .examples
                    .iter()
                    .map(|x| {
                        let mark = match x.mark {
                            Mark::In => "in",
                            Mark::Out => "out",
                            Mark::Probe => "probe",
                        };
                        object([
                            ("mark", Value::Str(mark.into())),
                            ("subject", Value::Str(x.subject.clone())),
                            ("value", Value::Str(x.value.clone())),
                        ])
                    })
                    .collect();
                let mut kv = vec![
                    ("id", Value::Str(r.id.clone())),
                    ("hash", Value::Str(r.hash.clone())),
                    ("resolves", Value::List(resolves)),
                    ("checks", strs(&r.checks)),
                    ("examples", Value::List(examples)),
                ];
                if let Some(range) = r.range {
                    kv.push(("range", range_value(range)));
                }
                object(kv)
            })
            .collect(),
    )
}

fn int_of(n: usize) -> Value {
    Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
}

/// The four words of a row as a value (RG-209-7).
fn words_value(w: &Words) -> Value {
    let x = &w.rule_exercised;
    let mut ex = vec![
        ("state", Value::Str(x.state.into())),
        (
            "examples_unread",
            Value::List(x.examples_unread.iter().map(|i| int_of(*i)).collect()),
        ),
        ("text", Value::Str(x.text.clone())),
    ];
    ex.extend(x.cases.map(|n| ("cases", int_of(n))));
    ex.extend(x.minimum.map(|n| ("minimum", int_of(n))));
    let model = match &w.model_checked {
        Explored::Explored { states, bound } => object([
            ("state", Value::Str("explored".into())),
            (
                "states",
                Value::Int(i64::try_from(*states).unwrap_or(i64::MAX)),
            ),
            ("bound", Value::Int(i64::from(*bound))),
        ]),
        Explored::Not(r) => object([
            ("state", Value::Str("not_explored".into())),
            ("reason", Value::Str((*r).into())),
        ]),
    };
    object([
        ("test_passed", Value::Str(w.test_passed.into())),
        ("rule_exercised", object(ex)),
        ("model_checked", model),
        ("proof", Value::Str(w.proof.into())),
    ])
}

/// A verdict row as a value; `extra` are the fields that differ between `law.verify` and `law.status`.
fn row_value(r: &Row, model: &Explored, extra: Vec<(&str, Value)>) -> Value {
    let v = Verdict {
        rule: r.id.clone(),
        kind: kind_of(&r.verdict),
        blocking: r.blocking,
        detail: r.detail.clone(),
        cases: r.cases,
        minimum: r.minimum,
        tests: r.tests.unwrap_or(0),
        examples_unread: r.examples_unread.clone(),
    };
    let mut kv = vec![
        ("id", Value::Str(r.id.clone())),
        ("verdict", Value::Str(r.verdict.clone())),
        ("detail", Value::Str(r.detail.clone())),
        ("blocking", Value::Bool(r.blocking)),
        ("words", words_value(&guarantee(&v, model))),
    ];
    kv.extend(r.cases.map(|n| ("cases", int_of(n))));
    kv.extend(r.minimum.map(|n| ("minimum", int_of(n))));
    kv.extend(r.tests.map(|n| ("tests", int_of(n))));
    kv.extend(extra);
    object(kv)
}

fn strings(v: &[&'static str]) -> Value {
    Value::List(v.iter().map(|s| Value::Str((*s).into())).collect())
}

fn revision_value(rev: &Revision) -> Vec<(&'static str, Value)> {
    vec![
        ("head", Value::Str(rev.head.clone())),
        ("clean", Value::Bool(rev.clean)),
        ("law_hash", Value::Str(rev.law_hash.clone())),
        ("spec_hash", Value::Str(rev.spec_hash.clone())),
    ]
}

/// The stored record of `domain`, when there is one with every field.
async fn stored<S: Store>(
    ctx: &Context<'_, S>,
    root: &Path,
    domain: &str,
) -> Result<Option<VerdictRecord>, ActionError> {
    let st = ctx
        .store
        .state(VERDICT_CATEGORY, &verdict_id(root, domain))
        .await
        .map_err(map_store)?;
    Ok(st
        .filter(|s| s.status == Status::Present)
        .and_then(|s| s.text(VERDICT_FIELD))
        .and_then(|t| parse_record(&t)))
}

/// Per domain: source, spec, typed diagnostics, skeleton lock, current revision and last verdicts with their staleness; a check-mode compile in memory, nothing written.
async fn status<S: Store>(
    cwd: &Path,
    db: &Path,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let root = repo::root(cwd)?;
    // without a law, no code is read: hidden code changes nothing
    repo::refuse_left_out(&root, law_or_spec)?;
    let mut names = repo::list(&root)?;
    if names.iter().any(|p| is_law_path(p)) {
        names = listed(&root)?;
    }
    let f = front(&root, &names)?;
    let (index, reports) = if f.laws.is_empty() {
        (None, Vec::new())
    } else {
        let (index, reports) = back(&root, &names, db, &f);
        (Some(index), reports)
    };
    let locks = story_locks(&root)?;
    let mut domains = Vec::new();
    for p in names.iter().filter(|p| is_law_path(p)) {
        let domain = stem_of(p);
        let read = |path: &str| repo::read_file(&root, path).unwrap_or_default();
        let spec = read(&spec_path(domain));
        let mut diags: Vec<Value> = f
            .typed
            .iter()
            .filter(|(file, _, _)| file == p)
            .map(|(_, k, d)| typed_value(k, d))
            .collect();
        diags.extend(
            reports
                .iter()
                .filter(|r| r.file == *p || r.file == spec_path(domain))
                .map(|r| typed_value("resolve", &r.diag)),
        );
        let now = revision(&root, &names, domain, parse_spec(&spec).ok().as_ref());
        let model = explored_of(&f, p);
        // From the law compiled now, never the committed `.spec` (RG-209-22).
        let rules = f
            .laws
            .iter()
            .zip(&f.explored)
            .find(|(l, _)| &l.path == p)
            .zip(index.as_ref())
            .map(|((l, (sorts, exp)), ix)| rule_facts(&l.law, sorts, ix, exp))
            .unwrap_or_default();
        let verdicts: Vec<Value> = stored(ctx, &root, domain)
            .await?
            .map(|rec| {
                let st = stale(&rec, &now);
                rec.rows
                    .iter()
                    .map(|r| {
                        let mut extra = revision_value(&rec.rev);
                        extra.extend([
                            ("at", Value::Int(i64::try_from(rec.at).unwrap_or(i64::MAX))),
                            ("stale", Value::Bool(st.stale)),
                            ("stale_reasons", strings(&st.reasons)),
                        ]);
                        row_value(r, &model, extra)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let by = locked_by(&locks, domain);
        let mut entry = vec![
            ("domain", Value::Str(domain.to_string())),
            ("file", Value::Str(p.clone())),
            ("law", Value::Str(read(p))),
            ("spec", Value::Str(spec)),
            ("diagnostics", Value::List(diags)),
            (
                "skeleton_lock",
                Value::Str(if by.is_empty() { "free" } else { "locked" }.into()),
            ),
            (
                "locked_by",
                Value::List(by.into_iter().map(Value::Str).collect()),
            ),
            (
                "revision",
                object([
                    ("head", Value::Str(now.head.clone())),
                    ("clean", Value::Bool(now.clean)),
                ]),
            ),
            ("verdicts", Value::List(verdicts)),
            ("law_hash", Value::Str(now.law_hash.clone())),
            ("spec_hash", Value::Str(now.spec_hash.clone())),
            ("rules", rules_value(&rules)),
        ];
        entry.push(explored_entry(&model));
        domains.push(object(entry));
    }
    Ok(object([("domains", Value::List(domains))]))
}

/// `features` of the `[package.metadata.law]` table: enabled for the package by `law.verify`.
// ponytail: one-line string array; a multi-line array is not read.
fn law_features(toml: &str) -> Vec<String> {
    let mut in_law = false;
    for line in toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_law = t == "[package.metadata.law]";
        } else if let (true, Some(v)) = (
            in_law,
            t.strip_prefix("features")
                .and_then(|r| r.trim_start().strip_prefix('=')),
        ) {
            return v
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(|f| f.trim().trim_matches('"').to_string())
                .filter(|f| !f.is_empty())
                .collect();
        }
    }
    Vec::new()
}

fn spec_path(domain: &str) -> String {
    format!("laws/{domain}.spec")
}

/// Findings of the story sheet against the laws of its copy: a rule new or changed since `base_spec(domain)` that no task cites, a cited id that is no rule.
pub(super) fn plan_findings(
    laws: &[(String, String)],
    base_spec: &dyn Fn(&str) -> Option<String>,
    sheet: &Sheet,
) -> Vec<Finding> {
    let mut files = Vec::new();
    for (path, text) in laws {
        let (law, diags) = parse(text);
        if diags.is_empty() {
            files.push(LawFile {
                path: path.clone(),
                law,
            });
        }
    }
    let base: Vec<Spec> = files
        .iter()
        .filter_map(|f| base_spec(&f.law.domain))
        .filter_map(|t| parse_spec(&t).ok())
        .collect();
    let tasks: Vec<trace::Task> = sheet
        .tasks
        .iter()
        .map(|t| trace::Task {
            line: u32::try_from(t.line).unwrap_or(u32::MAX),
            rules: t.rules.clone().unwrap_or_default(),
        })
        .collect();
    trace::check(&trace::Input {
        laws: &files,
        syms: &NoCode,
        committed: &[],
        base: &base,
        tasks: Some(&tasks),
        phase_skeleton_done: false,
    })
    .into_iter()
    .filter_map(|r| {
        let rule = match r.diag.code {
            "rule_not_planned" => "rule_not_planned",
            "unknown_rule" => "unknown_rule",
            _ => return None,
        };
        let id = r.diag.message.split_whitespace().nth(1).unwrap_or("");
        let file = if r.file.is_empty() {
            "sheet".to_string()
        } else {
            format!("{}#{id}", r.file)
        };
        Some(Finding {
            rule,
            file,
            line: r.diag.line() as usize,
        })
    })
    .collect()
}

/// Each line of a `cargo test` output under a test program, after the id prefix of that program.
fn program_lines(output: &str) -> Vec<(String, &str)> {
    let mut prefix: Option<String> = None;
    let mut out = Vec::new();
    for line in output.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("Running ") {
            let path = rest.split(' ').next().unwrap_or("");
            prefix = if rest.starts_with("unittests") {
                Some(String::new())
            } else {
                path.strip_prefix("tests/").map(|p| {
                    let stem = p.strip_suffix(".rs").unwrap_or(p);
                    let stem = stem.strip_suffix("/main").unwrap_or(stem);
                    format!("tests::{}::", stem.replace('/', "::"))
                })
            };
        } else if t.starts_with("Doc-tests") {
            prefix = None;
        } else if let Some(p) = &prefix {
            out.push((p.clone(), t));
        }
    }
    out
}

/// `(check id, status)` of each test line of a plain `cargo test` output of crate `krate` (`rust:x::tests::a`; an integration test of `tests/b.rs`: `rust:x::tests::b::a`).
fn test_lines<'a>(krate: &str, output: &'a str) -> Vec<(String, &'a str)> {
    program_lines(output)
        .into_iter()
        .filter_map(|(p, t)| {
            let (name, status) = t.strip_prefix("test ")?.rsplit_once(" ... ")?;
            let name = name.strip_suffix(" - should panic").unwrap_or(name);
            Some((format!("rust:{krate}::{p}{name}"), status))
        })
        .collect()
}

/// The names to give `--exact` among the tests a `--list` output of `krate` names: the `checks`, and every test whose last segment is in `namesakes`.
fn selected<'a>(
    krate: &str,
    list: &'a str,
    checks: &[String],
    namesakes: &BTreeSet<&str>,
) -> BTreeSet<&'a str> {
    program_lines(list)
        .into_iter()
        .filter_map(|(p, t)| Some((p, t.strip_suffix(": test")?)))
        // a name must not be read as a harness option
        .filter(|(_, name)| !name.starts_with('-'))
        .filter(|(p, name)| {
            let id = format!("rust:{krate}::{p}{name}");
            namesakes.contains(last(&id)) || checks.contains(&id)
        })
        .map(|(_, name)| name)
        .collect()
}

/// The tests that ran.
pub(super) fn outcomes(krate: &str, output: &str) -> Vec<Outcome> {
    test_lines(krate, output)
        .into_iter()
        .filter_map(|(test, status)| {
            let passed = match status {
                "ok" => true,
                "FAILED" => false,
                _ => return None,
            };
            Some(Outcome { test, passed })
        })
        .collect()
}

/// The tests cargo named and did not run (`ignored`, `ignored, <reason>`).
fn ignored(krate: &str, output: &str) -> Vec<String> {
    test_lines(krate, output)
        .into_iter()
        .filter(|(_, status)| status.starts_with("ignored"))
        .map(|(test, _)| test)
        .collect()
}

fn verdict_word(k: &VKind) -> &'static str {
    match k {
        VKind::Pass => "PASS",
        VKind::Fail => "FAIL",
        VKind::Vacuous => "VACUOUS",
        VKind::Missing => "MISSING",
        VKind::Drift => "DRIFT",
    }
}

fn verdict_line(v: &Verdict) -> String {
    format!("{} {} {}", v.rule, verdict_word(&v.kind), v.detail)
        .trim_end()
        .to_string()
}

/// Runs `cargo test` of `krate`, `harness` after `--`, the hits going to `hits`: the command, its success, the merged output of both streams.
fn cargo_test(
    root: &Path,
    krate: &str,
    features: &[String],
    harness: &[&str],
    build: &Build,
    hits: &Path,
) -> Result<(String, bool, String), ActionError> {
    let fail = |m: String| refusal("law_test_run_failed", m);
    let (mut reader, writer) = std::io::pipe().map_err(|e| fail(e.to_string()))?;
    let joined = features.join(",");
    let mut args = vec!["test", "-p", krate, "--no-fail-fast", "--color", "never"];
    if !features.is_empty() {
        args.extend(["--features", &joined]);
    }
    let mut cmd = std::process::Command::new("cargo");
    cmd.args(&args)
        .current_dir(root)
        .env("LAW_HITS_DIR", hits)
        .stdout(writer.try_clone().map_err(|e| fail(e.to_string()))?)
        .stderr(writer);
    build.aim(&mut cmd).map_err(|e| fail(e.to_string()))?;
    // ponytail: one argv; past ARG_MAX (1 MiB) the spawn fails, the list is never cut.
    cmd.arg("--").args(harness);
    let mut child = cmd.spawn().map_err(|e| fail(format!("cargo: {e}")))?;
    drop(cmd);
    let mut text = String::new();
    let _ = std::io::Read::read_to_string(&mut reader, &mut text);
    let ok = child.wait().is_ok_and(|s| s.success());
    let said = format!("cargo {} -- {}", args.join(" "), harness.join(" "));
    Ok((said, ok, text))
}

/// Drifted rule ids per domain, then `explored` per domain.
type Prechecked = (
    BTreeMap<String, Vec<String>>,
    BTreeMap<String, Explored>,
    Index,
);

/// The check-mode compile before the tests: refuses on anything but drift; the drifted ids come from the trace reports.
fn precheck(root: &Path, names: &[String], db: &Path) -> Result<Prechecked, ActionError> {
    let f = front(root, names)?;
    let mut lines: Vec<String> = f.typed.iter().map(|(p, _, d)| line_of(p, d)).collect();
    if f.blocked {
        return Err(refusal("law_invalid", lines.join("\n")));
    }
    let (index, reports) = back(root, names, db, &f);
    lines.extend(reports.iter().map(|r| line_of(&r.file, &r.diag)));
    let hard = reports
        .iter()
        .any(|r| r.severity == Severity::Error && r.diag.code != "spec_drift");
    let unspecced = f
        .laws
        .iter()
        .any(|l| !root.join(spec_path(&l.law.domain)).is_file());
    if hard || unspecced {
        if unspecced {
            lines.push("spec_drift: a law has no compiled .spec".to_string());
        }
        return Err(refusal("law_check_failed", lines.join("\n")));
    }
    let mut drift: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for r in reports.iter().filter(|r| r.diag.code == "spec_drift") {
        let domain = r
            .file
            .strip_prefix("laws/")
            .and_then(|x| x.strip_suffix(".law"));
        if let (Some(d), Some(id)) = (domain, r.diag.message.split_whitespace().nth(1)) {
            drift.entry(d.to_string()).or_default().push(id.to_string());
        }
    }
    let models = f
        .laws
        .iter()
        .filter_map(|l| {
            let d = l.path.strip_prefix("laws/")?.strip_suffix(".law")?;
            Some((d.to_string(), explored_of(&f, &l.path)))
        })
        .collect();
    Ok((drift, models, index))
}

/// One `law.verify` at a time in this process.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Module name a `#[path]` attribute gives to each mounted file of `names`; `None` for a file mounted twice.
// ponytail: line scan; an attribute built by a macro or split over lines is not seen, its checks stay MISSING.
fn mounts(root: &Path, names: &[String]) -> BTreeMap<String, Option<String>> {
    let mut out: BTreeMap<String, Option<String>> = BTreeMap::new();
    for n in names.iter().filter(|n| n.ends_with(".rs")) {
        let text = repo::read_file(root, n).unwrap_or_default();
        let mut lines = text.lines().map(str::trim);
        while let Some(line) = lines.next() {
            let Some(rel) = line
                .strip_prefix("#[path = \"")
                .and_then(|r| r.strip_suffix("\"]"))
            else {
                continue;
            };
            let Some(name) = lines
                .by_ref()
                .find(|l| !l.starts_with("#["))
                .and_then(|l| l.strip_suffix(';')?.rsplit_once("mod ").map(|m| m.1))
            else {
                continue;
            };
            let mut at: Vec<&str> = n.split('/').collect();
            at.pop();
            for part in rel.split('/') {
                match part {
                    ".." => drop(at.pop()),
                    _ => at.push(part),
                }
            }
            out.entry(at.join("/"))
                .and_modify(|m| *m = None)
                .or_insert_with(|| Some(name.to_string()));
        }
    }
    out
}

/// End of the runtime name of `check`, a test of `file` mounted by `#[path]` as `module`: `::module::<name in the file>`.
fn mounted_name(check: &str, file: &str, module: &str) -> Option<String> {
    let stem = file.rsplit('/').next()?.strip_suffix(".rs")?;
    let inner = check.split_once(&format!("::{stem}::"))?.1;
    Some(format!("::{module}::{inner}"))
}

/// Gives the outcome of a test in a `#[path]` module the id the code index knows it by, when only one test can be meant.
/// `ignored`: tests cargo named without running them; `mounted`: the end of a check's runtime name, `None` outside a `#[path]` module.
// ponytail: a check behind a feature that is off can still take the outcome of a macro-made test of the same module and name.
fn align(
    mut outcomes: Vec<Outcome>,
    ignored: &[String],
    checks: &[String],
    same_name: &dyn Fn(&str) -> Vec<String>,
    mounted: &dyn Fn(&str) -> Option<String>,
) -> Vec<Outcome> {
    let krate = |id: &str| id.split("::").next().unwrap_or(id).to_string();
    for check in checks {
        let Some(end) = mounted(check) else { continue };
        if outcomes.iter().any(|o| &o.test == check) {
            continue;
        }
        let k = krate(check);
        let ids = same_name(last(check));
        let free: Vec<&String> = ids
            .iter()
            .filter(|i| krate(i) == k && !outcomes.iter().any(|o| o.test == **i))
            .collect();
        let could_be = |id: &String| krate(id) == k && id.ends_with(&end) && !ids.contains(id);
        if free != [check] || ignored.iter().any(could_be) {
            continue;
        }
        let mut unknown = outcomes.iter_mut().filter(|o| could_be(&o.test));
        if let (Some(one), None) = (unknown.next(), unknown.next()) {
            one.test = check.clone();
        }
    }
    outcomes
}

/// The `laws/*.spec` of `root`, sorted: path and text.
fn spec_texts(root: &Path) -> Result<Vec<(std::path::PathBuf, String)>, ActionError> {
    let dir = std::fs::read_dir(root.join("laws"))
        .map_err(|_| refusal("law_unreadable", "cannot read laws/"))?;
    let mut files: Vec<_> = dir
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "spec"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|f| {
            let text = std::fs::read_to_string(&f)
                .map_err(|_| refusal("law_unreadable", format!("cannot read {}", f.display())))?;
            Ok((f, text))
        })
        .collect()
}

/// The revisions of the domains of `specs`, in order.
fn revisions(root: &Path, names: &[String], specs: &[Spec]) -> Vec<Revision> {
    specs
        .iter()
        .map(|s| revision(root, names, &s.domain, Some(s)))
        .collect()
}

/// Runs the tagged tests of the repository holding `cwd`, gives one verdict per rule and stores a record per domain; refuses on a blocking verdict.
async fn verify<S: Store>(
    input: &Value,
    cwd: &Path,
    db: &Path,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let root = repo::root(cwd)?;
    // One run at a time: runs may share a target dir.
    let one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let names = listed(&root)?;
    // The revision is read before what it dates: specs here, laws and code in `precheck` (RG-209-9).
    let texts = spec_texts(&root);
    let parsed: Vec<_> = texts
        .iter()
        .flatten()
        .map(|(f, text)| (f, text, parse_spec(text)))
        .collect();
    let readable: Vec<Spec> = parsed
        .iter()
        .filter_map(|(_, _, s)| s.clone().ok())
        .collect();
    let before = revisions(&root, &names, &readable);
    let (drift, models, index) = precheck(&root, &names, db)?;
    let mut specs = Vec::new();
    for (f, text, spec) in parsed {
        let shown = f.display().to_string();
        // The listed files, as `front` reads them: an ignored law was not checked for drift.
        let stem = f.file_stem().unwrap_or_default().to_string_lossy();
        if !names.contains(&format!("laws/{stem}.law")) {
            return Err(refusal(
                "law_check_failed",
                format!("{shown} has no .law of the same name"),
            ));
        }
        let spec = spec.map_err(|d| refusal("law_unreadable", line_of(&shown, &d)))?;
        specs.push((spec, sha256_hex(text.as_bytes())));
    }
    texts?;
    if specs
        .iter()
        .zip(&before)
        .any(|((_, read), rev)| *read != rev.spec_hash)
    {
        return Err(refusal(
            "revision_moved",
            "a .spec changed while it was read; run law.verify again",
        ));
    }
    let specs: Vec<Spec> = specs.into_iter().map(|(s, _)| s).collect();
    let crates = check_crates(specs.iter());
    let crate_list = super::code::crates(&root, &names);
    let target = match input {
        Value::Object(o) => match o.get("target_dir") {
            Some(Value::Str(s)) => Some(s.clone()),
            _ => None,
        },
        _ => None,
    }
    .or_else(|| std::env::var("CARGO_TARGET_DIR").ok())
    .map_or_else(|| root.join("target"), |t| root.join(t));
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let hits = target
        .join("law-hits")
        .join(format!("{}-{n}", std::process::id()));
    // A killed run with the same pid may have left hits.
    let _ = std::fs::remove_dir_all(&hits);
    std::fs::create_dir_all(&hits).map_err(|_| {
        refusal(
            "law_unwritable",
            format!("cannot create {}", hits.display()),
        )
    })?;
    let build = match Build::open(&root, &target, &crate_list) {
        Ok(build) => build,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&hits);
            return Err(e);
        }
    };
    let checks: Vec<String> = specs
        .iter()
        .flat_map(|s| s.rules.iter().flat_map(|r| r.checks.clone()))
        .collect();
    let mounts = mounts(&root, &names);
    let mounted = |check: &str| {
        let file = index.files.get(check)?;
        mounted_name(check, file, mounts.get(file)?.as_deref()?)
    };
    let mut found = Vec::new();
    let mut skipped = Vec::new();
    let mut commands = Vec::new();
    let mut failed = None;
    for krate in &crates {
        let features = crate_list
            .iter()
            .find(|(n, _)| n == krate)
            .and_then(|(_, d)| repo::read_file(&root, &format!("{d}Cargo.toml")).ok())
            .map(|t| law_features(&t))
            .unwrap_or_default();
        let run = |harness: &[&str]| cargo_test(&root, krate, &features, harness, &build, &hits);
        let (said, ok, list) = run(&["--list"])?;
        commands.push(said);
        if !ok {
            failed = Some((krate, list));
            break;
        }
        // align reads "ran" and "ignored" apart: every namesake of a mounted check runs
        let namesakes: BTreeSet<&str> = checks
            .iter()
            .filter(|c| c.starts_with(&format!("rust:{krate}::")) && mounted(c).is_some())
            .map(|c| last(c))
            .collect();
        let tests = selected(krate, &list, &checks, &namesakes);
        if tests.is_empty() {
            continue;
        }
        let harness: Vec<&str> = std::iter::once("--exact").chain(tests).collect();
        let (said, _, text) = run(&harness)?;
        if !text.lines().any(|l| l.trim_start().starts_with("Running ")) {
            failed = Some((krate, text));
            break;
        }
        commands.push(said);
        skipped.extend(ignored(krate, &text));
        found.extend(outcomes(krate, &text));
    }
    let mut hit_text = String::new();
    if let Ok(rd) = std::fs::read_dir(&hits) {
        let mut names: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        names.sort();
        for p in names {
            hit_text.push_str(&std::fs::read_to_string(p).unwrap_or_default());
        }
    }
    let _ = std::fs::remove_dir_all(&hits);
    build.close()?;
    if let Some((krate, text)) = failed {
        let tail: Vec<&str> = text.lines().rev().take(20).collect();
        return Err(refusal(
            "law_test_run_failed",
            format!(
                "cargo test -p {krate} ran no test:\n{}",
                tail.into_iter().rev().collect::<Vec<_>>().join("\n")
            ),
        ));
    }
    if revisions(&root, &names, &specs) != before {
        return Err(refusal(
            "revision_moved",
            "the law, the spec or the tree (Cargo.lock included) changed while the tests ran; run law.verify again",
        ));
    }
    drop(one);
    let same_name = |name: &str| index.functions(name);
    let found = align(found, &skipped, &checks, &same_name, &mounted);
    let (recs, diags) = records(&hit_text);
    let none = Vec::new();
    let all: Vec<(&Spec, Vec<Verdict>)> = specs
        .iter()
        .map(|s| {
            let ids = drift.get(&s.domain).unwrap_or(&none);
            (s, verdicts(s, &recs, &found, ids))
        })
        .collect();
    let at = ctx.clock.now() / 1000;
    let records: Vec<VerdictRecord> = all
        .iter()
        .zip(&before)
        .map(|((s, vs), rev)| VerdictRecord {
            repo: root.display().to_string(),
            domain: s.domain.clone(),
            rev: rev.clone(),
            at,
            action: "law.verify".into(),
            commands: commands.clone(),
            rows: vs.iter().map(row_of).collect(),
        })
        .collect();
    let lines: Vec<String> = all.iter().flat_map(|(_, v)| v).map(verdict_line).collect();
    let writes: Vec<_> = records
        .iter()
        .map(|r| {
            (
                VERDICT_CATEGORY.to_string(),
                verdict_id(&root, &r.domain),
                Change::field(VERDICT_FIELD, record_text(r).as_bytes()),
            )
        })
        .collect();
    if ctx.store.apply(&writes).await.is_err() {
        return Err(refusal("verdict_not_recorded", lines.join("\n")));
    }
    let notes: Vec<String> = diags.iter().map(|d| line_of(&d.file, d)).collect();
    if all.iter().flat_map(|(_, v)| v).any(|v| v.blocking) {
        let said = [lines, notes].concat().join("\n");
        return Err(refusal("law_verify_failed", said));
    }
    let rows: Vec<Value> = records
        .iter()
        .flat_map(|rec| {
            // A `.spec` with no `.law` was not compiled.
            let model = models
                .get(&rec.domain)
                .cloned()
                .unwrap_or_else(|| explored(None, None));
            rec.rows.iter().map(move |r| {
                let domain = vec![("domain", Value::Str(rec.domain.clone()))];
                row_value(r, &model, domain)
            })
        })
        .collect();
    let revs: Vec<Value> = records
        .iter()
        .map(|rec| {
            let mut kv = revision_value(&rec.rev);
            kv.insert(0, ("domain", Value::Str(rec.domain.clone())));
            object(kv)
        })
        .collect();
    Ok(object([
        (
            "verdicts",
            Value::List(lines.into_iter().map(Value::Str).collect()),
        ),
        (
            "diagnostics",
            Value::List(notes.into_iter().map(Value::Str).collect()),
        ),
        ("rows", Value::List(rows)),
        ("revisions", Value::List(revs)),
    ]))
}

fn row_of(v: &Verdict) -> Row {
    Row {
        id: v.rule.clone(),
        verdict: verdict_word(&v.kind).into(),
        detail: v.detail.clone(),
        blocking: v.blocking,
        cases: v.cases,
        minimum: v.minimum,
        tests: Some(v.tests),
        examples_unread: v.examples_unread.clone(),
    }
}

/// Category of the verdict records in module `law` (RG-209-8): id `<repo hash>/<domain>`, one field `record` holding the JSON record
/// `{repo, domain, head, clean, law_hash, spec_hash, at, action, commands, rows: [{id, verdict, detail, blocking, cases?, minimum?, tests?}]}`.
pub(super) const VERDICT_CATEGORY: &str = "verdict";
pub(super) const VERDICT_FIELD: &str = "record";

/// `<sha256 hex of the canonical repository root>/<domain>`.
pub(super) fn verdict_id(root: &Path, domain: &str) -> String {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    format!("{}/{domain}", sha256_hex(root.to_string_lossy().as_bytes()))
}

/// The one entry of every action; the store and the clock come from `ctx` (law.verify writes, law.status reads, law.check touches neither).
pub(super) async fn run_in<S: Store>(
    action: &str,
    input: &Value,
    cwd: &Path,
    db: &Path,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let cwd = repo_dir(input, cwd);
    match action {
        "law.verify" => verify(input, &cwd, db, ctx).await,
        "law.status" => status(&cwd, db, ctx).await,
        "law.check" => check(input, &cwd, db),
        _ => compile(input, &cwd, db),
    }
}

/// `run_in` on a throwaway in-memory store, for the tests that need none.
#[cfg(test)]
pub(super) fn run(
    action: &str,
    input: &Value,
    cwd: &Path,
    db: &Path,
) -> Result<Value, ActionError> {
    let store = anvil_core::SimStore::new(anvil_core::DeviceId::from_u128(1));
    let clock = anvil_core::SimClock::new(1_700_000_000);
    let ctx = Context {
        projects: &[],
        author: anvil_core::Author::UiUser,
        clock: &clock,
        store: ModuleStore::new(&store, "law", anvil_core::Author::UiUser, &clock),
        ai: None,
        principal: anvil_core::Principal::Pilot,
    };
    crate::store::block_on(run_in(action, input, cwd, db, &ctx))?
}

/// The tree `law.check` reads: `asked` when it is a worktree of the repository of `root`, else the main checkout (RG-209-27).
fn worktree(root: &Path, asked: Option<&str>) -> Result<std::path::PathBuf, ActionError> {
    let unreadable = |e: &str| anvil_diff::report::repository_unreadable(e);
    let Some(asked) = asked else {
        return anvil_diff::checkout::main_tree(root).map_err(|e| unreadable(&e));
    };
    let list = anvil_diff::checkout::worktrees(root).map_err(|e| unreadable(&e))?;
    let path = Path::new(asked);
    path.is_absolute()
        .then(|| path.canonicalize().ok())
        .flatten()
        .filter(|p| list.iter().any(|w| w.canonicalize().is_ok_and(|w| &w == p)))
        .ok_or_else(|| {
            refusal(
                "worktree_unknown",
                format!("{asked:?} is no worktree of the repository"),
            )
        })
}

/// `law.check {repo, domain, text, worktree?}`: the diagnostics and facts of a draft, nothing written (RG-209-24..28).
fn check(input: &Value, cwd: &Path, db: &Path) -> Result<Value, ActionError> {
    let asked = text(input, "worktree");
    let root = worktree(&repo::root(cwd)?, asked)?;
    let names = listed(&root)?;
    let domain = text(input, "domain").unwrap_or_default();
    let file = format!("laws/{domain}.law");
    if !is_law_path(&file) || !names.contains(&file) {
        return Err(refusal(
            "domain_unknown",
            format!("there is no {file} in {}", root.display()),
        ));
    }
    let mut others = Vec::new();
    for p in names.iter().filter(|p| is_law_path(p) && **p != file) {
        let law = repo::read_file(&root, p)
            .map_err(|_| refusal("law_unreadable", format!("cannot read {p}")))?;
        let stem = stem_of(p);
        others.push((stem.to_string(), law));
    }
    let draft_text = text(input, "text").unwrap_or_default();
    let found = draft(domain, draft_text, &index(&root, &names, db), &others);
    let diagnostics = found
        .diagnostics
        .iter()
        .map(|d| {
            let kind = match d.source {
                Source::Parse => "syntax",
                Source::Sort => "sort",
                Source::Model => "model_check",
                _ => "resolve",
            };
            typed_value(kind, d)
        })
        .collect();
    Ok(object(vec![
        ("domain", Value::Str(domain.to_string())),
        ("file", Value::Str(file)),
        ("diagnostics", Value::List(diagnostics)),
        ("law_hash", Value::Str(found.law_hash)),
        ("spec_hash", Value::Str(found.spec_hash)),
        ("rules", rules_value(&found.rules)),
        explored_entry(&found.explored),
    ]))
}

fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        mutating(action(
            "law.compile",
            "Compile every laws/*.law: print diagnostics, write laws/<domain>.spec; with check, write nothing and fail on any error or drift.",
            vec![
                prop(
                    "check",
                    "Write nothing; fail on any error or drift (false: compile and write).",
                    true,
                    Schema::Boolean,
                ),
                prop(
                    "repo",
                    "Repository path (default: the working directory).",
                    false,
                    string(None),
                ),
            ],
            vec![
                prop("written", "Spec files written.", true, list(string(None))),
                prop(
                    "diagnostics",
                    "One line per diagnostic: file:line:col code message.",
                    true,
                    list(string(None)),
                ),
            ],
        )),
        mutating(action(
            "law.verify",
            "Run the tagged tests and print one verdict per rule (PASS, FAIL, VACUOUS, MISSING, DRIFT); stores a record per domain; fails on a blocking verdict.",
            vec![prop(
                "repo",
                "Repository path (default: the working directory).",
                false,
                string(None),
            )],
            vec![
                prop(
                    "verdicts",
                    "One line per rule: id VERDICT detail.",
                    true,
                    list(string(None)),
                ),
                prop(
                    "diagnostics",
                    "One line per diagnostic: file:line:col code message.",
                    true,
                    list(string(None)),
                ),
                prop(
                    "rows",
                    "One row per rule.",
                    true,
                    list(row_props(vec![prop(
                        "domain",
                        "Domain.",
                        true,
                        string(None),
                    )])),
                ),
                prop(
                    "revisions",
                    "The revision each domain was verified at.",
                    true,
                    list({
                        let mut v = vec![prop("domain", "Domain.", true, string(None))];
                        v.extend(revision_props());
                        Schema::Object(v)
                    }),
                ),
            ],
        )),
        action(
            "law.check",
            "Diagnostics and facts of a draft law text against the code of a worktree; evaluates nothing, writes nothing.",
            vec![
                prop(
                    "domain",
                    "Domain: the stem of an existing laws/*.law.",
                    true,
                    string(None),
                ),
                prop("text", "The draft law text.", true, string(None)),
                prop(
                    "repo",
                    "Absolute path of a repository of a declared project (its top level).",
                    true,
                    string(None),
                ),
                prop(
                    "worktree",
                    "Path of a worktree of the repository (default: the main checkout).",
                    false,
                    string(None),
                ),
            ],
            vec![
                prop("domain", "Domain.", true, string(None)),
                prop("file", "laws/<domain>.law.", true, string(None)),
                prop(
                    "diagnostics",
                    "Typed diagnostics.",
                    true,
                    list(diag_schema()),
                ),
                prop("law_hash", "sha256 of the text.", true, string(None)),
                prop(
                    "spec_hash",
                    "sha256 of the spec the draft would compile to; empty when it does not parse.",
                    true,
                    string(None),
                ),
                prop("rules", "Facts per rule.", true, list(rule_schema())),
                explored_prop(),
                not_explored_prop(),
            ],
        ),
        action(
            "law.status",
            "Per domain: law and spec text, typed diagnostics, skeleton lock, last verdicts; writes nothing.",
            vec![prop(
                "repo",
                "Repository path (default: the working directory).",
                false,
                string(None),
            )],
            vec![prop(
                "domains",
                "One row per laws/*.law, sorted.",
                true,
                list(Schema::Object(vec![
                    prop("domain", "Domain name.", true, string(None)),
                    prop("law", "Source of the law.", true, string(None)),
                    prop(
                        "spec",
                        "Compiled spec; empty when none.",
                        true,
                        string(None),
                    ),
                    prop("file", "laws/<domain>.law.", true, string(None)),
                    prop(
                        "diagnostics",
                        "Typed diagnostics.",
                        true,
                        list(diag_schema()),
                    ),
                    prop("law_hash", "sha256 of the law file.", true, string(None)),
                    prop(
                        "spec_hash",
                        "sha256 of the spec file; empty when none.",
                        true,
                        string(None),
                    ),
                    explored_prop(),
                    not_explored_prop(),
                    prop(
                        "rules",
                        "Facts per rule of the law as it is now.",
                        true,
                        list(rule_schema()),
                    ),
                    prop(
                        "revision",
                        "Current head and cleanliness of the tree.",
                        true,
                        Schema::Object(vec![
                            prop("head", "Git head; empty when none.", true, string(None)),
                            prop(
                                "clean",
                                "No tracked change, no untracked file under laws/ or a verified package.",
                                true,
                                Schema::Boolean,
                            ),
                        ]),
                    ),
                    prop("skeleton_lock", "locked or free.", true, string(None)),
                    prop(
                        "locked_by",
                        "Stories holding the lock.",
                        true,
                        list(string(None)),
                    ),
                    prop(
                        "verdicts",
                        "Last verdicts of law.verify, with the revision they were computed at.",
                        true,
                        list(row_props({
                            let mut v = revision_props();
                            v.extend([
                                prop("at", "Unix seconds.", true, int()),
                                prop(
                                    "stale",
                                    "The revision moved since verify.",
                                    true,
                                    Schema::Boolean,
                                ),
                                prop(
                                    "stale_reasons",
                                    "Subset of head, law, spec, dirty.",
                                    true,
                                    list(string(None)),
                                ),
                            ]);
                            v
                        })),
                    ),
                ])),
            )],
        ),
    ]
}

fn explored_prop() -> Property {
    prop(
        "explored",
        "The model was explored; else not_explored.",
        false,
        Schema::Object(vec![
            prop("states", "States reached.", true, int()),
            prop("bound", "Exploration bound.", true, int()),
        ]),
    )
}

fn not_explored_prop() -> Property {
    prop(
        "not_explored",
        "parse_error, no_state_rules, no_initial or state_space_too_large.",
        false,
        string(None),
    )
}

fn range_schema() -> Schema {
    Schema::Object(vec![
        prop("start", "First character.", true, pos_schema()),
        prop("end", "Last character.", true, pos_schema()),
    ])
}

fn rule_schema() -> Schema {
    Schema::Object(vec![
        prop("id", "Rule id.", true, string(None)),
        prop("hash", "Canonical hash of the rule.", true, string(None)),
        prop(
            "range",
            "Keyword to last character, inclusive.",
            false,
            range_schema(),
        ),
        prop(
            "resolves",
            "Terms against the code.",
            true,
            list(Schema::Object(vec![
                prop("term", "As the law writes it.", true, string(None)),
                prop("ids", "Code items.", true, list(string(None))),
                prop("status", "exact, ambiguous or missing.", true, string(None)),
            ])),
        ),
        prop("checks", "Tagged tests.", true, list(string(None))),
        prop(
            "examples",
            "Generated boundary rows.",
            true,
            list(Schema::Object(vec![
                prop("mark", "in, out or probe.", true, string(None)),
                prop("subject", "Path or deadline keyword.", true, string(None)),
                prop("value", "Printed value.", true, string(None)),
            ])),
        ),
    ])
}

fn pos_schema() -> Schema {
    Schema::Object(vec![
        prop("line", "Line, 1-based.", true, int()),
        prop("col", "Column, 1-based, in characters.", true, int()),
    ])
}

fn diag_schema() -> Schema {
    Schema::Object(vec![
        prop("line", "Line; 0 for a whole-file finding.", true, int()),
        prop("col", "Column; 0 for a whole-file finding.", true, int()),
        prop("code", "Diagnostic code.", true, string(None)),
        prop(
            "kind",
            "syntax, sort, model_check or resolve.",
            true,
            string(None),
        ),
        prop("message", "Message.", true, string(None)),
        prop("file", "Repository-relative file.", true, string(None)),
        prop("severity", "error, warning or note.", true, string(None)),
        prop(
            "source",
            "parse, sort, model, resolve, trace, verdict, precheck or lock.",
            true,
            string(None),
        ),
        prop(
            "range",
            "Start and inclusive end; absent for a whole-file finding.",
            false,
            range_schema(),
        ),
    ])
}

fn words_schema() -> Schema {
    Schema::Object(vec![
        prop(
            "test_passed",
            "passed, failed or not_run.",
            true,
            string(None),
        ),
        prop(
            "rule_exercised",
            "How far the tests exercised the rule.",
            true,
            Schema::Object(vec![
                prop(
                    "state",
                    "met, below_minimum or not_measured.",
                    true,
                    string(None),
                ),
                prop("cases", "Distinct cases reported.", false, int()),
                prop("minimum", "Distinct cases required.", false, int()),
                prop(
                    "examples_unread",
                    "0-based indexes of the unread examples.",
                    true,
                    list(int()),
                ),
                prop(
                    "text",
                    "The measure in words; empty when not measured.",
                    true,
                    string(None),
                ),
            ]),
        ),
        prop(
            "model_checked",
            "Whether the model was explored.",
            true,
            Schema::Object(vec![
                prop("state", "explored or not_explored.", true, string(None)),
                prop("states", "States reached.", false, int()),
                prop("bound", "Exploration bound.", false, int()),
                prop("reason", "Why not explored.", false, string(None)),
            ]),
        ),
        prop("proof", "Always none.", true, string(None)),
    ])
}

/// The properties of a verdict row, then `extra`.
fn row_props(extra: Vec<Property>) -> Schema {
    let mut v = vec![
        prop("id", "Rule id.", true, string(None)),
        prop(
            "verdict",
            "PASS, FAIL, VACUOUS, MISSING or DRIFT.",
            true,
            string(None),
        ),
        prop("detail", "Detail.", true, string(None)),
        prop("blocking", "The row blocks.", true, Schema::Boolean),
        prop("cases", "Distinct cases (PASS, VACUOUS).", false, int()),
        prop(
            "minimum",
            "Minimum distinct cases (PASS, VACUOUS).",
            false,
            int(),
        ),
        prop(
            "tests",
            "Checks of the rule whose outcome was found.",
            false,
            int(),
        ),
        prop(
            "words",
            "The four words of the guarantee.",
            true,
            words_schema(),
        ),
    ];
    v.extend(extra);
    Schema::Object(v)
}

fn revision_props() -> Vec<Property> {
    vec![
        prop("head", "Git head; empty when none.", true, string(None)),
        prop(
            "clean",
            "No tracked change, no untracked file under laws/ or a verified package.",
            true,
            Schema::Boolean,
        ),
        prop("law_hash", "sha256 of the law file.", true, string(None)),
        prop(
            "spec_hash",
            "sha256 of the spec file; empty when none.",
            true,
            string(None),
        ),
    ]
}

fn int() -> Schema {
    Schema::Integer {
        minimum: Some(0),
        maximum: None,
    }
}

impl<S: Store> Module<S> for Law {
    fn id(&self) -> &'static str {
        "law"
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        descriptors()
    }

    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            let cwd = std::env::current_dir().map_err(|_| {
                ActionError::refusal("code_repo_unreadable", "cannot read the working directory")
            })?;
            run_in(action, &input, &cwd, &super::code::cache_db(), ctx).await
        })
    }

    fn revalidate<'a>(
        &'a self,
        _records: &'a [(String, String)],
        _view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        Box::pin(async { Ok(vec![]) })
    }
}

#[cfg(test)]
#[path = "law_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "law_features_tests.rs"]
mod features_tests;
