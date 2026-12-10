//! Module `law`: `law.compile` (ST-132) and `law.verify` (ST-133) over `arbitre_ctdd`.
//! Reads every `laws/*.law` of the repository, writes `laws/<domain>.spec`.

use std::collections::BTreeMap;
use std::path::Path;

use arbitre_agents::precheck::Finding;
use arbitre_agents::sheet::Sheet;
use arbitre_codegraph::{EXTRACTOR_VERSION, Kind, Project, index_tree};
use arbitre_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, Module, ModuleStore, Output, Problem,
    Schema, Store, StoreError, Value,
};
use arbitre_ctdd::check::{Severity, explore};
use arbitre_ctdd::spec::{Spec, build, parse as parse_spec, print};
use arbitre_ctdd::symbols::{Report, Sym, SymKind, Symbols, TaggedTest};
use arbitre_ctdd::trace::{self, LawFile};
use arbitre_ctdd::verdict::Outcome;
use arbitre_ctdd::{Diagnostic, parse::parse, sort::infer};
use arbitre_diff::repo;

use super::code::crates;
use super::foundation::{action, list, object, prop, string};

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

/// Compiles the laws of the repository holding `cwd`; with `check`, writes nothing and refuses on any error or drift.
pub(super) fn run(
    action: &str,
    input: &Value,
    cwd: &Path,
    db: &Path,
) -> Result<Value, ActionError> {
    if action == "law.verify" {
        // ponytail: stub, ST-133 T-3.
        return Ok(object([
            ("verdicts", Value::List(vec![])),
            ("diagnostics", Value::List(vec![])),
        ]));
    }
    let check =
        matches!(input, Value::Object(o) if matches!(o.get("check"), Some(Value::Bool(true))));
    let root = repo::root(cwd)?;
    let names = repo::list(&root)?;
    let unreadable = |p: &str| refusal("law_unreadable", format!("cannot read {p}"));
    // Passes 1 to 3 need no code: their errors come first and stop the compile.
    let mut lines: Vec<String> = Vec::new();
    let mut laws = Vec::new();
    let mut explored = Vec::new();
    let mut blocked = false;
    for p in names.iter().filter(|p| is_law_path(p)) {
        let text = repo::read_file(&root, p).map_err(|_| unreadable(p))?;
        let (law, diags) = parse(&text);
        blocked |= !diags.is_empty();
        lines.extend(diags.iter().map(|d| line_of(p, d)));
        if !diags.is_empty() {
            continue;
        }
        let (sorts, sd) = infer(&law);
        blocked |= !sd.is_empty();
        lines.extend(sd.iter().map(|d| line_of(p, d)));
        let exp = explore(&law, &sorts);
        for f in exp.findings.iter().filter(|f| f.severity != Severity::Note) {
            blocked |= f.severity == Severity::Error;
            let line = f
                .rule
                .as_deref()
                .and_then(|id| law.rules.iter().find(|r| r.id == id))
                .map_or(1, |r| r.line);
            let d = Diagnostic {
                code: f.code,
                line,
                col: 1,
                message: f.detail.clone(),
            };
            lines.push(line_of(p, &d));
        }
        explored.push((p.clone(), sorts, exp));
        laws.push(LawFile {
            path: p.clone(),
            law,
        });
    }
    if blocked {
        return Err(refusal("law_invalid", lines.join("\n")));
    }
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (indexed, _) = index_tree(&root, &refs, db, EXTRACTOR_VERSION);
    let crate_list = crates(&root, &names);
    let crate_refs: Vec<(&str, &str)> = crate_list
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_str()))
        .collect();
    let index = Index::build(&Project::build(indexed, &crate_refs));
    let committed: Vec<Spec> = laws
        .iter()
        .filter_map(|f| repo::read_file(&root, &spec_path(&f.law.domain)).ok())
        .filter_map(|t| parse_spec(&t).ok())
        .collect();
    let mut reports: Vec<Report> = Vec::new();
    for (f, (_, sorts, _)) in laws.iter().zip(&explored) {
        let r = arbitre_ctdd::resolve::resolve(&f.law, sorts, &index, true);
        reports.extend(r.reports.into_iter().map(|mut x| {
            x.file = f.path.clone();
            x
        }));
    }
    reports.extend(trace::check(&trace::Input {
        laws: &laws,
        syms: &index,
        committed: &committed,
        base: &[],
        tasks: None,
        phase_skeleton_done: false,
    }));
    let drift = reports.iter().any(|r| r.diag.code == "spec_drift");
    let unspecced = laws
        .iter()
        .any(|f| !root.join(spec_path(&f.law.domain)).is_file());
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
        for (f, (_, sorts, exp)) in laws.iter().zip(&explored) {
            let path = spec_path(&f.law.domain);
            let text = print(&build(&f.law, sorts, &index, exp));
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
#[allow(dead_code)] // ponytail: stub, ST-133 T-3.
pub(super) fn outcomes(_krate: &str, _output: &str) -> Vec<Outcome> {
    Vec::new()
}

fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        action(
            "law.compile",
            "Compile every laws/*.law: print diagnostics, write laws/<domain>.spec; with check, write nothing and fail on any error or drift.",
            vec![prop(
                "check",
                "Write nothing; fail on any error or drift (false: compile and write).",
                true,
                Schema::Boolean,
            )],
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
            vec![],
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
    ]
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
