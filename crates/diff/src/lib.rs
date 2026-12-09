//! `arbitre diff check`: import boundaries (ST-22). Language-neutral core, one reader per language.

pub mod check;
pub mod checkout;
pub mod compare;
pub mod coverage;
pub mod eval;
pub mod extract;
pub mod facts;
pub mod hook;
pub mod invariants;
pub mod line;
pub mod repo;
pub mod report;
pub mod rust;
pub mod summary;
pub mod verdict;
pub mod zones;

use std::collections::BTreeSet;
use std::path::Path;

pub use check::{check_snapshot, prepare, run, run_union};
pub use facts::{Extraction, Location, QName, Reader, Reference, Snapshot, Unreadable};
pub use report::{Report, output_schema};

use arbitre_core::{ActionError, Value};

use summary::Summary;

/// Readers shipped in this build; adding a language is one line here.
pub fn readers() -> Vec<Box<dyn Reader>> {
    vec![Box::new(rust::Rust)]
}

/// The check of the repository containing `cwd` (RG-ST22-2.2, precedence RG-ST22-2.6).
pub fn check(cwd: &Path) -> Result<Value, ActionError> {
    check_against(cwd, None)
}

/// `check`, and with `base` also the invariants of the merge-base of `base` and `HEAD`
/// (RG-ST24-1 to 8).
pub fn check_against(cwd: &Path, base: Option<&str>) -> Result<Value, ActionError> {
    let root = repo::root(cwd)?;
    if let Some(rev) = base {
        repo::check_rev(rev)?;
    }
    let text = repo::read_invariants(&root).map_err(|i| report::refused(&[i]))?;
    let owned = readers();
    let readers: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
    let head = prepare(text.as_deref(), &readers).map_err(|p| report::refused(&p))?;
    let Some(rev) = base else {
        let Some(invariants) = head else {
            return check::nothing_declared().into_result();
        };
        let paths = repo::list(&root)?;
        return run(&invariants, &repo::snapshot(&root, paths), &readers).into_result();
    };
    let sha = repo::merge_base(&root, rev)?;
    let (at_base, refused) = match repo::read_invariants_at(&root, &sha) {
        Ok(text) => prepare(text.as_deref(), &readers).map_err(|p| p.len()),
        Err(_) => Err(1),
    }
    .map_or_else(
        |n| (None, Some(report::base_refused_note(n))),
        |b| (b, None),
    );
    let (at_base, head) = (at_base.unwrap_or_default(), head.unwrap_or_default());
    let changed = repo::changed(&root, &sha)?;
    if at_base.invariants.is_empty() && head.invariants.is_empty() {
        let mut r = check::nothing_declared();
        r.note = Some(
            [r.note.take(), refused]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("; "),
        );
        (r.base, r.changed_files) = (Some(sha), changed);
        return r.into_result();
    }
    let paths = repo::list(&root)?;
    let snapshot = repo::snapshot(&root, paths);
    let mut r = run_union(&at_base, &head, (&sha, changed), &snapshot, &readers);
    r.note = refused;
    r.into_result()
}

/// A summary and whether it was made against the default base (the only one that may be stored).
pub struct Computed {
    pub summary: Summary,
    pub default_base: bool,
}

fn unreadable(why: impl std::fmt::Display) -> ActionError {
    ActionError::refusal("check_failed_unreadable", why.to_string())
}

/// Rule names of an invariants text; a refused or absent file declares none.
fn names(text: Option<String>, readers: &[&dyn Reader]) -> BTreeSet<String> {
    let parsed = prepare(text.as_deref(), readers).ok().flatten();
    let rules = parsed.into_iter().flat_map(|i| i.invariants);
    rules.map(|i| i.name).collect()
}

/// The zones files of the tree `sha`, plus the full-paths list of `list_at` when given.
fn zones_side(root: &Path, sha: &str, list_at: Option<&str>) -> Result<zones::Zones, ActionError> {
    let files = checkout::zone_files(root, sha).map_err(unreadable)?;
    let z = zones::parse(&files).map_err(|e| unreadable(e.0))?;
    let Some(at) = list_at else { return Ok(z) };
    Ok(
        match checkout::blob_at(root, at, "scripts/full-paths.toml") {
            Ok(text) => z.with_full_paths(text.as_deref()),
            Err(_) => z.all_full(),
        },
    )
}

/// Strictest of the head (no full-paths list: it is never read on the head) and the `others`.
fn zones_at(root: &Path, head: &str, others: &[&str]) -> Result<zones::Zones, ActionError> {
    let mut all = zones_side(root, head, None)?;
    for sha in others {
        all = all.strictest(&zones_side(root, sha, Some(sha))?);
    }
    Ok(all)
}

/// The decision summary of `head` (default `HEAD`) against the merge-base with `base` (default
/// `origin/main`, else `main`), checked on a data-only checkout (RG-ST64-5.1 to 6). Stores nothing.
pub fn summarize(
    cwd: &Path,
    head: Option<&str>,
    base: Option<&str>,
) -> Result<Computed, ActionError> {
    let root = repo::root(cwd)?;
    let head = checkout::commit_sha(&root, head.unwrap_or("HEAD")).ok_or_else(|| {
        ActionError::refusal(
            "head_unavailable",
            "the head is not a commit of this repository",
        )
    })?;
    let default_base = base.is_none();
    let Some(base) = base
        .map(String::from)
        .or_else(|| checkout::default_base(&root))
    else {
        return Err(unreadable(
            "no base: origin/main and main are absent; pass --base",
        ));
    };
    let owned = readers();
    let readers: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
    let checked = checkout::with_checkout(&root, &head, |tree| {
        let report = match check_against(tree, Some(&base)) {
            Ok(v) => v,
            Err(e) if e.id() == "check_failed" => e
                .data()
                .cloned()
                .ok_or_else(|| unreadable("check_failed without a report"))?,
            Err(e) => return Err(unreadable(format!("{}: {}", e.id(), e.message()))),
        };
        let at_head = names(repo::read_invariants(tree).ok().flatten(), &readers);
        Ok((report, at_head))
    });
    let (report, mut declared) =
        checked.map_err(|e| unreadable(format!("cannot check out {head}: {e}")))??;
    let Some(Value::Str(base_sha)) = summary::field(&report, "base") else {
        return Err(unreadable("the report has no base"));
    };
    declared.extend(names(
        repo::read_invariants_at(&root, base_sha).ok().flatten(),
        &readers,
    ));
    let changed: Vec<String> = match summary::field(&report, "changed_files") {
        Some(Value::List(l)) => l
            .iter()
            .filter_map(|v| match v {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let tip = checkout::default_base(&root).and_then(|r| checkout::commit_sha(&root, &r));
    let mut others: Vec<&str> = vec![base_sha.as_str()];
    others.extend(tip.as_deref());
    let zones = zones_at(&root, &head, &others)?;
    let zones = zones::summarize(&zones, &changed);
    let files = checkout::tree_files(&root, &head).map_err(unreadable)?;
    let lowered = zones::lowered(
        &zones_side(&root, base_sha, Some(base_sha))?,
        &zones_side(&root, &head, Some(&head))?,
        &files,
    );
    let summary = summary::from_report(&head, &report, &declared, &zones, &lowered)
        .map_err(|u| unreadable(u.0))?;
    Ok(Computed {
        summary,
        default_base,
    })
}
