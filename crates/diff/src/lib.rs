//! `arbitre diff check`: import boundaries (ST-22). Language-neutral core, one reader per language.

pub mod bounds;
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

/// The zones files of the tree `sha`.
fn zones_of_tree(root: &Path, sha: &str) -> Result<zones::Zones, ActionError> {
    let files = checkout::zone_files(root, sha).map_err(unreadable)?;
    zones::parse(&files).map_err(|e| unreadable(e.0))
}

/// `z` plus the full-paths list of the tree `at`; an unreadable list makes every path `Full`.
fn with_list(root: &Path, z: zones::Zones, at: &str) -> zones::Zones {
    match checkout::blob_at(root, at, "scripts/full-paths.toml") {
        Ok(text) => z.with_full_paths(text.as_deref()),
        Err(_) => z.all_full(),
    }
}

/// The structural decisions of the change, or the `decisions_error` key; never fails the summary.
fn decisions_of(
    root: &Path,
    head: &str,
    base_sha: &str,
    changed: &[String],
    readers: &[&dyn Reader],
) -> Result<Vec<summary::SummaryDecision>, &'static str> {
    const UNREADABLE: &str = "decisions_unreadable";
    let extracted = checkout::with_checkout(root, head, |head_tree| {
        checkout::with_checkout(root, base_sha, |base_tree| {
            fn snap(t: &Path) -> Result<Snapshot<'_>, ActionError> {
                Ok(repo::snapshot(t, repo::list(t)?))
            }
            let (head_snap, base_snap) = (snap(head_tree)?, snap(base_tree)?);
            let unreadable = readers
                .iter()
                .any(|r| (r.read(&head_snap).unreadable.iter()).any(|u| changed.contains(&u.path)));
            if unreadable {
                return Ok::<_, ActionError>(Err(UNREADABLE));
            }
            Ok(
                match extract::extract(&base_snap, &head_snap, changed, readers) {
                    Ok(x) => Ok(x.decisions),
                    Err(extract::ExtractError::ChangeTooLarge { .. }) => Err("change_too_large"),
                },
            )
        })
    });
    let found = match extracted {
        Ok(Ok(Ok(r))) => r,
        _ => return Err(UNREADABLE),
    };
    Ok(found?
        .into_iter()
        .map(|d| summary::SummaryDecision {
            id: d.id,
            category: d.category,
            summary: d.summary,
            files: d.files,
            locations: d.locations,
            risk: d.risk,
            coverage: d.coverage,
        })
        .collect())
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
    // The list is read on the base and the tip, never on the head (ST-115 AC-2).
    let (at_head, at_base) = (
        zones_of_tree(&root, &head)?,
        zones_of_tree(&root, base_sha)?,
    );
    let at_base_listed = with_list(&root, at_base, base_sha);
    let mut all = at_head.clone().strictest(&at_base_listed);
    if let Some(tip) = checkout::default_base(&root).and_then(|r| checkout::commit_sha(&root, &r)) {
        all = all.strictest(&with_list(&root, zones_of_tree(&root, &tip)?, &tip));
    }
    let zones = zones::summarize(&all, &changed);
    let files = checkout::tree_files(&root, &head).map_err(unreadable)?;
    let lowered = zones::lowered(&at_base_listed, &with_list(&root, at_head, &head), &files);
    let mut summary = summary::from_report(&head, &report, &declared, &zones, &lowered)
        .map_err(|u| unreadable(u.0))?;
    match decisions_of(&root, &head, base_sha, &changed, &readers) {
        Ok(ds) => summary.decisions = Some(ds),
        Err(e) => summary.decisions_error = Some(e.into()),
    }
    Ok(Computed {
        summary,
        default_base,
    })
}
