//! Module `law`: `law.compile` (ST-132) and `law.verify` (ST-133) over `anvil_ctdd`.
//! Reads every `laws/*.law` of the repository, writes `laws/<domain>.spec`.

use std::collections::BTreeMap;
use std::path::Path;

use anvil_agents::precheck::Finding;
use anvil_agents::sheet::Sheet;
use anvil_codegraph::{EXTRACTOR_VERSION, Kind, Project, index_tree, lang_of};
use anvil_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, Module, ModuleStore, Output, Problem,
    Schema, Status, Store, StoreError, Value,
};
use anvil_ctdd::check::{Exploration, Severity, explore};
use anvil_ctdd::sort::Sorts;
use anvil_ctdd::spec::{Spec, build, parse as parse_spec, print};
use anvil_ctdd::symbols::{Report, Sym, SymKind, Symbols, TaggedTest};
use anvil_ctdd::trace::{self, LawFile};
use anvil_ctdd::verdict::{Kind as VKind, Outcome, Verdict, records, verdicts};
use anvil_ctdd::{Diagnostic, parse::parse, sort::infer};
use anvil_diff::repo;

use super::code::crates;
use super::foundation::{action, list, object, prop, string, text};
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
        };
        for (id, n) in nodes {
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
        format!("{file}:{}:{} ", d.line, d.col)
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
        f.typed
            .extend(diags.iter().map(|d| (p.clone(), "syntax", d.clone())));
        if !diags.is_empty() {
            continue;
        }
        let (sorts, sd) = infer(&law);
        f.blocked |= !sd.is_empty();
        f.typed
            .extend(sd.iter().map(|d| (p.clone(), "sort", d.clone())));
        let exp = explore(&law, &sorts);
        for x in exp.findings.iter().filter(|x| x.severity != Severity::Note) {
            f.blocked |= x.severity == Severity::Error;
            let line = x
                .rule
                .as_deref()
                .and_then(|id| law.rules.iter().find(|r| r.id == id))
                .map_or(1, |r| r.line);
            let d = Diagnostic {
                code: x.code,
                line,
                col: 1,
                message: x.detail.clone(),
            };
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

/// Passes 4 and 5 (resolve against the code, trace against the committed specs) of the laws of `f`; the code index with the reports.
fn back(root: &Path, names: &[String], db: &Path, f: &Front) -> (Index, Vec<Report>) {
    // Fixture trees carry sample tags and are not this repository's code.
    let refs: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| !n.starts_with("fixtures/"))
        .collect();
    let (indexed, _) = index_tree(root, &refs, db, EXTRACTOR_VERSION);
    let crate_list = crates(root, names);
    let crate_refs: Vec<(&str, &str)> = crate_list
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_str()))
        .collect();
    let index = Index::build(&Project::build(indexed, &crate_refs));
    let committed: Vec<Spec> = f
        .laws
        .iter()
        .filter_map(|l| repo::read_file(root, &spec_path(&l.law.domain)).ok())
        .filter_map(|t| parse_spec(&t).ok())
        .collect();
    let mut reports: Vec<Report> = Vec::new();
    for (l, (sorts, _)) in f.laws.iter().zip(&f.explored) {
        let r = anvil_ctdd::resolve::resolve(&l.law, sorts, &index, true);
        reports.extend(r.reports.into_iter().map(|mut x| {
            x.file = l.path.clone();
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
    (index, reports)
}

/// Compiles the laws of the repository of the call; with `check`, writes nothing and refuses on any error or drift.
pub(super) fn run(
    action: &str,
    input: &Value,
    cwd: &Path,
    db: &Path,
) -> Result<Value, ActionError> {
    let cwd = repo_dir(input, cwd);
    let cwd = cwd.as_path();
    match action {
        "law.verify" => return verify(input, cwd, db),
        "law.status" => return status(cwd, db),
        _ => {}
    }
    let check =
        matches!(input, Value::Object(o) if matches!(o.get("check"), Some(Value::Bool(true))));
    let root = repo::root(cwd)?;
    repo::refuse_left_out(&root, |p| {
        is_law_path(p)
            || (p.starts_with("laws/") && p.ends_with(".spec"))
            || lang_of(p).is_some()
            || anvil_diff::extract::paths::is_manifest(p)
    })?;
    let names = repo::list(&root)?;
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
        reports.retain(|r| r.diag.code != "spec_drift");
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

/// Verdict record file: next to the cache `db`, the temp dir when `db` has no directory.
fn verdict_file(db: &Path) -> std::path::PathBuf {
    let dir = db
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .map_or_else(std::env::temp_dir, Path::to_path_buf);
    dir.join("law-verdicts.json")
}

static VERDICTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn read_verdicts(db: &Path) -> serde_json::Map<String, serde_json::Value> {
    std::fs::read_to_string(verdict_file(db))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Stores the verdicts of `root`: git head, unix time, one entry per rule.
// ponytail: one file, last write wins across processes; upgrade: store records.
fn store_verdicts(db: &Path, root: &Path, all: &[Verdict]) {
    let _one = VERDICTS.lock().unwrap_or_else(|e| e.into_inner());
    let head = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let rows: Vec<serde_json::Value> = all
        .iter()
        .map(|v| serde_json::json!({"id": v.rule, "verdict": verdict_word(&v.kind), "detail": v.detail}))
        .collect();
    let mut all_repos = read_verdicts(db);
    all_repos.insert(
        root.display().to_string(),
        serde_json::json!({"head": head, "at": at, "verdicts": rows}),
    );
    let _ = std::fs::write(
        verdict_file(db),
        serde_json::Value::Object(all_repos).to_string(),
    );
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

fn typed_value(kind: &str, d: &Diagnostic) -> Value {
    object([
        ("line", Value::Int(i64::from(d.line))),
        ("col", Value::Int(i64::from(d.col))),
        ("code", Value::Str(d.code.to_string())),
        ("kind", Value::Str(kind.to_string())),
        ("message", Value::Str(d.message.clone())),
    ])
}

/// Per domain: source, spec, typed diagnostics, skeleton lock and last verdicts; a check-mode compile in memory, nothing written.
fn status(cwd: &Path, db: &Path) -> Result<Value, ActionError> {
    let root = repo::root(cwd)?;
    let names = repo::list(&root)?;
    let f = front(&root, &names)?;
    let reports = if f.laws.is_empty() {
        Vec::new()
    } else {
        back(&root, &names, db, &f).1
    };
    let record = {
        let _one = VERDICTS.lock().unwrap_or_else(|e| e.into_inner());
        read_verdicts(db).remove(&root.display().to_string())
    };
    let locks = story_locks(&root)?;
    let mut domains = Vec::new();
    for p in names.iter().filter(|p| is_law_path(p)) {
        let domain = p
            .strip_prefix("laws/")
            .and_then(|r| r.strip_suffix(".law"))
            .unwrap_or(p);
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
                .filter(|r| &r.file == p)
                .map(|r| typed_value("resolve", &r.diag)),
        );
        let rules: Vec<String> = parse_spec(&spec)
            .map(|s| s.rules.into_iter().map(|r| r.id).collect())
            .unwrap_or_default();
        let verdicts: Vec<Value> = record
            .as_ref()
            .and_then(|r| {
                let head = r["head"].as_str().unwrap_or("");
                let at = r["at"].as_i64().unwrap_or(0);
                Some(
                    r["verdicts"]
                        .as_array()?
                        .iter()
                        .filter(|v| rules.iter().any(|id| Some(id.as_str()) == v["id"].as_str()))
                        .map(|v| {
                            object([
                                ("id", Value::Str(v["id"].as_str().unwrap_or("").into())),
                                (
                                    "verdict",
                                    Value::Str(v["verdict"].as_str().unwrap_or("").into()),
                                ),
                                (
                                    "detail",
                                    Value::Str(v["detail"].as_str().unwrap_or("").into()),
                                ),
                                ("at", Value::Int(at)),
                                ("head", Value::Str(head.into())),
                            ])
                        })
                        .collect(),
                )
            })
            .unwrap_or_default();
        let by = locked_by(&locks, domain);
        domains.push(object([
            ("domain", Value::Str(domain.to_string())),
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
            ("verdicts", Value::List(verdicts)),
        ]));
    }
    Ok(object([("domains", Value::List(domains))]))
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
            "01_story.md".to_string()
        } else {
            format!("{}#{id}", r.file)
        };
        Some(Finding {
            rule,
            file,
            line: r.diag.line as usize,
        })
    })
    .collect()
}

/// Test outcomes of a plain `cargo test` output of crate `krate`, as check ids (`rust:x::tests::a`; an integration test of `tests/b.rs`: `rust:x::tests::b::a`).
pub(super) fn outcomes(krate: &str, output: &str) -> Vec<Outcome> {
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
        } else if let (Some(p), Some(r)) = (&prefix, t.strip_prefix("test "))
            && let Some((name, status)) = r.rsplit_once(" ... ")
        {
            let passed = match status {
                "ok" => true,
                "FAILED" => false,
                _ => continue,
            };
            let name = name.strip_suffix(" - should panic").unwrap_or(name);
            out.push(Outcome {
                test: format!("rust:{krate}::{p}{name}"),
                passed,
            });
        }
    }
    out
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

/// Ids of the rules the `spec_drift` lines of a failed `--check` name.
fn drifted(message: &str) -> Vec<String> {
    message
        .lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace().skip_while(|w| *w != "spec_drift");
            w.next()?;
            (w.next()? == "rule").then(|| w.next().map(str::to_string))?
        })
        .collect()
}

/// Runs `cargo test` of `krate` with the hits going to `hits`; the merged output of both streams.
fn cargo_test(root: &Path, krate: &str, target: &Path, hits: &Path) -> Result<String, ActionError> {
    let fail = |m: String| refusal("law_test_run_failed", m);
    let (mut reader, writer) = std::io::pipe().map_err(|e| fail(e.to_string()))?;
    let mut cmd = std::process::Command::new("cargo");
    cmd.args(["test", "-p", krate, "--no-fail-fast", "--color", "never"])
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target)
        .env("LAW_HITS_DIR", hits)
        .stdout(writer.try_clone().map_err(|e| fail(e.to_string()))?)
        .stderr(writer);
    let mut child = cmd.spawn().map_err(|e| fail(format!("cargo: {e}")))?;
    drop(cmd);
    let mut text = String::new();
    let _ = std::io::Read::read_to_string(&mut reader, &mut text);
    let _ = child.wait();
    Ok(text)
}

/// Runs the tagged tests of the repository holding `cwd` and gives one verdict per rule; refuses on a blocking verdict, on drift before any test runs.
fn verify(input: &Value, cwd: &Path, db: &Path) -> Result<Value, ActionError> {
    let check = Value::Object(
        [("check".to_string(), Value::Bool(true))]
            .into_iter()
            .collect(),
    );
    if let Err(e) = run("law.compile", &check, cwd, db) {
        let ids = drifted(e.message());
        if ids.is_empty() {
            return Err(e);
        }
        let lines: Vec<String> = ids
            .iter()
            .map(|i| format!("{i} DRIFT law changed since the .spec"))
            .collect();
        return Err(refusal("law_drift", lines.join("\n")));
    }
    let root = repo::root(cwd)?;
    let mut specs = Vec::new();
    let dir = std::fs::read_dir(root.join("laws"))
        .map_err(|_| refusal("law_unreadable", "cannot read laws/"))?;
    let mut files: Vec<_> = dir
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "spec"))
        .collect();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f)
            .map_err(|_| refusal("law_unreadable", format!("cannot read {}", f.display())))?;
        specs.push(
            parse_spec(&text)
                .map_err(|d| refusal("law_unreadable", line_of(&f.display().to_string(), &d)))?,
        );
    }
    let mut crates: Vec<String> = specs
        .iter()
        .flat_map(|s| s.rules.iter().flat_map(|r| r.checks.iter()))
        .filter_map(|c| {
            c.strip_prefix("rust:")?
                .split("::")
                .next()
                .map(str::to_string)
        })
        .collect();
    crates.sort();
    crates.dedup();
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
    std::fs::create_dir_all(&hits).map_err(|_| {
        refusal(
            "law_unwritable",
            format!("cannot create {}", hits.display()),
        )
    })?;
    // A target dir outside the repository may hold a same-named crate of another one, seen as fresh: clean the crate, one run at a time.
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut found = Vec::new();
    for krate in &crates {
        if !target.starts_with(&root) {
            let _ = std::process::Command::new("cargo")
                .args(["clean", "-p", krate])
                .current_dir(&root)
                .env("CARGO_TARGET_DIR", &target)
                .output();
        }
        let text = cargo_test(&root, krate, &target, &hits)?;
        let o = outcomes(krate, &text);
        if o.is_empty() {
            let tail: Vec<&str> = text.lines().rev().take(20).collect();
            let _ = std::fs::remove_dir_all(&hits);
            return Err(refusal(
                "law_test_run_failed",
                format!(
                    "cargo test -p {krate} ran no test:\n{}",
                    tail.into_iter().rev().collect::<Vec<_>>().join("\n")
                ),
            ));
        }
        found.extend(o);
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
    let (recs, diags) = records(&hit_text);
    let all: Vec<Verdict> = specs
        .iter()
        .flat_map(|s| verdicts(s, &recs, &found, &[]))
        .collect();
    store_verdicts(db, &root, &all);
    let lines: Vec<String> = all.iter().map(verdict_line).collect();
    if all.iter().any(|v| v.blocking) {
        return Err(refusal("law_verify_failed", lines.join("\n")));
    }
    Ok(object([
        (
            "verdicts",
            Value::List(lines.into_iter().map(Value::Str).collect()),
        ),
        (
            "diagnostics",
            Value::List(diags.iter().map(|d| Value::Str(line_of("", d))).collect()),
        ),
    ]))
}

fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        action(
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
        ),
        action(
            "law.verify",
            "Run the tagged tests and print one verdict per rule (PASS, FAIL, VACUOUS, MISSING, DRIFT); fails on a blocking verdict, or on drift before running any test.",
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
                    prop(
                        "diagnostics",
                        "Typed diagnostics.",
                        true,
                        list(Schema::Object(vec![
                            prop("line", "Line.", true, int()),
                            prop("col", "Column.", true, int()),
                            prop("code", "Diagnostic code.", true, string(None)),
                            prop(
                                "kind",
                                "syntax, sort, model_check or resolve.",
                                true,
                                string(None),
                            ),
                            prop("message", "Message.", true, string(None)),
                        ])),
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
                        "Last verdicts of law.verify.",
                        true,
                        list(Schema::Object(vec![
                            prop("id", "Rule id.", true, string(None)),
                            prop(
                                "verdict",
                                "PASS, FAIL, VACUOUS, MISSING or DRIFT.",
                                true,
                                string(None),
                            ),
                            prop("detail", "Detail.", true, string(None)),
                            prop("at", "Unix seconds.", true, int()),
                            prop(
                                "head",
                                "Git head at verify time; empty when none.",
                                true,
                                string(None),
                            ),
                        ])),
                    ),
                ])),
            )],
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
        _ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            let cwd = std::env::current_dir().map_err(|_| {
                ActionError::refusal("code_repo_unreadable", "cannot read the working directory")
            })?;
            run(action, &input, &cwd, &super::code::cache_db())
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
