//! Assembler of the code pack from plain inputs, and its real sources (ST-139 T-2, T-3).

use std::collections::BTreeSet;
use std::path::Path;

use anvil_agents::chantier::Chantier;
use anvil_agents::pack::{Pack, render};
use anvil_agents::sheet::parse_sheet;
use anvil_core::scope_key;
use anvil_ctdd::lock::Lock;
use anvil_diff::checkout;
use anvil_memory::kg::context::Freshness;
use anvil_memory::kg::validate::Facts;

use super::chantier::reads_of;
use crate::modules::foundation::kg::{CodeAnchors, StoreFacts};
use crate::modules::foundation::memory::same_dir;
use crate::store::{open_existing, wait};

/// Memory lines for a list of files, or the source's error.
pub(super) type Notes<'a> = &'a dyn Fn(&[String]) -> Result<Vec<String>, String>;

/// What the assembler reads; every read is injected (`read`: blob at the launch base).
pub(super) struct Inputs<'a> {
    pub sheet: &'a str,
    pub num: &'a str,
    pub lock: Option<&'a Lock>,
    pub specs: &'a [String],
    pub read: &'a dyn Fn(&str) -> Option<String>,
    /// Files the skeleton added (whole text in `Code`).
    pub created: &'a [String],
    /// Memory lines `node (reason, freshness): statement` for the sorted, deduplicated files.
    pub notes: Notes<'a>,
}

/// The four sources in order; a source that errs adds its name to `unavailable`, never a block.
pub(super) fn assemble(i: &Inputs) -> Pack {
    let sheet = parse_sheet(i.sheet, i.num);
    let files = sheet.files();
    let mut pack = Pack::default();
    let mut add = |title: &'static str, name: &'static str, got: Result<String, ()>| match got {
        Ok(b) if !b.is_empty() => pack.blocks.push((title, b)),
        Ok(_) => {}
        Err(()) => pack.unavailable.push(name),
    };
    add(
        "Sealed tests",
        "tests",
        i.lock.map_or(Ok(String::new()), |l| tests(i, l)),
    );
    let cited: BTreeSet<&str> = sheet
        .tasks
        .iter()
        .flat_map(|t| t.rules.iter().flatten().map(String::as_str))
        .collect();
    add("Spec rules", "spec", spec(i.specs, &cited));
    if !files.is_empty() {
        add("Code", "code", code(i, &files));
        let sorted: Vec<String> = files
            .iter()
            .map(|f| f.to_string())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        add(
            "Memory",
            "memory",
            (i.notes)(&sorted).map(|l| l.join("\n")).map_err(drop),
        );
    }
    pack
}

/// Source of each sealed symbol `{path}#{symbol_id}`, headed by its id.
fn tests(i: &Inputs, lock: &Lock) -> Result<String, ()> {
    let mut chunks = Vec::new();
    for s in &lock.tests {
        let (path, id) = s.symbol.split_once('#').ok_or(())?;
        let text = (i.read)(path).ok_or(())?;
        let sym = anvil_codegraph::extract_rust(&text)
            .symbols
            .into_iter()
            .find(|x| x.symbol_id == id)
            .ok_or(())?;
        let src = text.get(sym.span.start_byte..sym.span.end_byte).ok_or(())?;
        chunks.push(format!("{}\n{src}", s.symbol));
    }
    Ok(chunks.join("\n"))
}

/// The cited rules of every spec, as printed; a spec with none cited adds nothing.
fn spec(specs: &[String], cited: &BTreeSet<&str>) -> Result<String, ()> {
    let mut out = String::new();
    if cited.is_empty() {
        return Ok(out);
    }
    for text in specs {
        let mut s = anvil_ctdd::spec::parse(text).map_err(drop)?;
        s.rules.retain(|r| cited.contains(r.id.as_str()));
        if !s.rules.is_empty() {
            (s.explored, s.terminals) = (vec![], vec![]);
            out.push_str(&anvil_ctdd::spec::print(&s));
        }
    }
    Ok(out)
}

/// Signatures of each `.rs` file, the whole text of a file the skeleton created.
fn code(i: &Inputs, files: &[&str]) -> Result<String, ()> {
    let mut seen = BTreeSet::new();
    let mut chunks = Vec::new();
    for f in files
        .iter()
        .filter(|f| f.ends_with(".rs") && seen.insert(**f))
    {
        let text = (i.read)(f).ok_or(())?;
        let body = if i.created.iter().any(|c| c == f) {
            text
        } else {
            let index = anvil_codegraph::extract_rust(&text);
            let sigs: Vec<&str> = index
                .symbols
                .iter()
                .map(|s| s.signature_skeleton.as_str())
                .collect();
            sigs.join("\n")
        };
        if !body.is_empty() {
            chunks.push(format!("{f}\n{body}"));
        }
    }
    Ok(chunks.join("\n"))
}

/// The pack text of a codeur's code-phase launch at `base` (`""` when no source gives anything).
/// `fallback_head` is the head stored on the session record of a contested code hand-over
/// (RG-253-15), taken by the range when that hand-over stores no commit.
pub(super) fn pack_for(
    root: &Path,
    name: &str,
    rec: &Chantier,
    sheet: Option<&str>,
    base: &str,
    store: &Path,
    fallback_head: Option<&str>,
) -> String {
    let Some(r) = reads_of(root, name, rec, sheet) else {
        return String::new();
    };
    let tree = |sha: &str| checkout::tree_files(root, sha).unwrap_or_default();
    let read = |p: &str| checkout::blob_at(root, base, p).ok().flatten();
    let specs: Vec<String> = tree(base)
        .iter()
        .filter(|p| {
            p.strip_prefix("laws/")
                .is_some_and(|x| x.ends_with(".spec") && !x.contains('/'))
        })
        .filter_map(|p| read(p))
        .collect();
    let created: Vec<String> = match &r.skeleton_base {
        Some(b) => {
            let before = tree(&r.sheet_base);
            tree(b)
                .into_iter()
                .filter(|p| !before.contains(p))
                .collect()
        }
        None => vec![],
    };
    let notes = |files: &[String]| memory_lines(store, root, files);
    let mut pack = assemble(&Inputs {
        sheet: r.text.as_deref().unwrap_or_default(),
        num: &r.num,
        lock: r.lock.as_ref(),
        specs: &specs,
        read: &read,
        created: &created,
        notes: &notes,
    });
    // RG-253-15: a code phase reopened after a new skeleton round names the previous
    // hand-over's range to take back first, then make the new sealed tests green.
    let phase = rec
        .current()
        .map(|i| rec.phases[i].name.as_str())
        .unwrap_or_default();
    if let Some((base, head)) =
        anvil_agents::pack::previous_code_range(&rec.history, phase, fallback_head)
    {
        pack.blocks.push((
            "Previous work",
            format!(
                "Code was handed over before at commits {base}..{head}. Take it back first (git cherry-pick {base}..{head}), then make the new sealed tests green."
            ),
        ));
    }
    render(&pack)
}

/// `context_for` over the files, in the repo's own project only (RG-139-6); no store or project gives no line.
fn memory_lines(store: &Path, repo: &Path, files: &[String]) -> Result<Vec<String>, String> {
    let err = |e: anvil_core::ActionError| format!("{e:?}");
    let Some(db) = open_existing(store).map_err(err)? else {
        return Ok(vec![]);
    };
    let here = repo.to_string_lossy();
    let projects = wait(anvil_memory::ops::projects(&db)).map_err(err)?;
    let Some(p) = projects
        .iter()
        .find(|p| p.repos.iter().any(|r| same_dir(r, &here)))
    else {
        return Ok(vec![]);
    };
    let repos: Vec<(String, String)> = p
        .names
        .iter()
        .cloned()
        .zip(p.repos.iter().cloned())
        .collect();
    let Some(me) = p
        .repos
        .iter()
        .position(|r| same_dir(r, &here))
        .and_then(|i| p.names.get(i))
    else {
        return Ok(vec![]);
    };
    let seeds: Vec<String> = files.iter().map(|f| format!("file:{me}:{f}")).collect();
    let readable = [scope_key(&p.environment, Some(&p.name))];
    let anchors = CodeAnchors::new(repos);
    let picks = wait(anvil_memory::kg::context::context_for(
        &db,
        &readable,
        &anchors,
        &[],
        &seeds,
        &[],
        None,
        10,
    ))
    .map_err(err)?;
    let facts = StoreFacts { store: &db };
    Ok(picks
        .iter()
        .map(|p| {
            let fresh = match p.freshness {
                Freshness::Fresh => "fresh",
                Freshness::ToRecheck => "to_recheck",
                Freshness::Unresolved => "unresolved",
            };
            let head = format!("{} ({}, {fresh})", p.node, p.reason);
            match facts.node(&p.node) {
                Some(n) => format!(
                    "{head}: {}",
                    n.statement.chars().take(300).collect::<String>()
                ),
                None => head,
            }
        })
        .collect())
}

#[cfg(test)]
#[path = "agents_pack_tests.rs"]
mod tests;
