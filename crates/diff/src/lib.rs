//! `anvil diff check`: import boundaries (ST-22). Language-neutral core, one reader per language.

pub mod account;
pub mod analyzers;
pub mod blobs;
pub mod blocks;
pub mod bounds;
pub mod carry;
pub mod check;
pub mod checkout;
pub mod compare;
pub mod comparison;
pub mod compose;
pub mod coverage;
pub mod declared;
pub mod eval;
pub mod evidence;
pub mod extract;
pub mod facts;
pub mod gate;
pub mod hook;
pub mod interpret;
pub mod invariants;
pub mod lineage;
pub mod mechanical;
pub mod merge;
pub mod model;
pub mod radius;
pub mod reads;
pub mod repo;
pub mod report;
pub mod request;
pub mod review;
pub mod revision;
pub mod rust;
pub mod stored;
pub mod summary;
pub mod verdict;
pub mod zones;

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

pub use check::{check_snapshot, prepare, run, run_union};
pub use facts::{Extraction, Location, QName, Reader, Reference, Snapshot, Unreadable};
pub use report::{Report, output_schema};

use anvil_codegraph::{FileIndex, extract_rust};
use anvil_core::{ActionError, Value};

use repo::NoInvariants;
use summary::Summary;

/// Readers shipped in this build; adding a language is one line here.
pub fn readers() -> Vec<Box<dyn Reader + 'static>> {
    readers_with(&extract_rust)
}

/// `readers` on an injected per-file indexer (ST-119: the CLI passes a cached one).
pub fn readers_with<'a>(index: &'a dyn Fn(&str) -> FileIndex) -> Vec<Box<dyn Reader + 'a>> {
    vec![Box::new(rust::Indexed(index))]
}

/// The check of the repository containing `cwd` (RG-ST22-2.2, precedence RG-ST22-2.6); with `base` also the invariants of the merge-base of `base` and `HEAD`
/// (RG-ST24-1 to 8).
pub fn check_against(cwd: &Path, base: Option<&str>) -> Result<Value, ActionError> {
    check_report(cwd, base, &extract_rust)?.0.into_result()
}

/// The `check_against` report and the files its invariants cover.
fn check_report(
    cwd: &Path,
    base: Option<&str>,
    index: &dyn Fn(&str) -> FileIndex,
) -> Result<(Report, BTreeSet<String>), ActionError> {
    let root = repo::root(cwd)?;
    if let Some(rev) = base {
        repo::check_rev(rev)?;
        checkout::partial_clone_guard_any_git(&root).map_err(|e| {
            let why = match &e {
                reads::ReadError::PartialCloneUnsupported => {
                    "the base may be missing from a partial clone; clone again without --filter"
                        .into()
                }
                other => format!("cannot tell whether this is a partial clone: {other}"),
            };
            ActionError::tool_error(e.id(), why)
        })?;
    }
    let text = repo::read_invariants(&root).map_err(|i| report::refused(&[i]))?;
    if text.is_none() {
        repo::refuse_left_out(&root, |p| p == invariants::PATH)?;
    }
    check_body(
        &root,
        (base, "HEAD"),
        text,
        index,
        || {
            let readers = readers_with(index);
            repo::refuse_left_out(&root, |p| check::reads(p, &readers))?;
            Ok(repo::snapshot(&root, repo::list(&root)?))
        },
        |sha| repo::changed(&root, sha),
    )
}

/// `check_report` on the commit `head` against `rev`, read from git, no checkout.
fn check_tree(
    root: &Path,
    head: &str,
    rev: &str,
    index: &dyn Fn(&str) -> FileIndex,
) -> Result<(Report, BTreeSet<String>), ActionError> {
    repo::check_rev(rev)?;
    let text = repo::read_invariants_at(root, head).map_err(|e| match e {
        NoInvariants::Unreadable(d) => report::repository_unreadable(&d),
        NoInvariants::Refused(i) => report::refused(&[i]),
    })?;
    check_body(
        root,
        (Some(rev), head),
        text,
        index,
        || checkout::read_tree(root, head).map_err(|e| report::repository_unreadable(&e)),
        |sha| repo::changed_between(root, sha, head),
    )
}

/// The check proper: `text` is the head's invariants, `snap` and `changed` read the head side.
fn check_body<'s>(
    root: &Path,
    (base, head): (Option<&str>, &str),
    text: Option<String>,
    index: &dyn Fn(&str) -> FileIndex,
    snap: impl FnOnce() -> Result<Snapshot<'s>, ActionError>,
    changed: impl FnOnce(&str) -> Result<Vec<String>, ActionError>,
) -> Result<(Report, BTreeSet<String>), ActionError> {
    let owned = readers_with(index);
    let readers: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
    let head_inv = prepare(text.as_deref(), &readers).map_err(|p| report::refused(&p))?;
    let Some(rev) = base else {
        let Some(invariants) = head_inv else {
            return Ok((check::nothing_declared(), BTreeSet::new()));
        };
        return Ok(check::run_detailed(&invariants, &snap()?, &readers));
    };
    let sha = repo::merge_base_at(root, rev, head)?;
    let (at_base, refused) = match repo::read_invariants_at(root, &sha) {
        Ok(text) => prepare(text.as_deref(), &readers),
        Err(NoInvariants::Unreadable(d)) => {
            return Err(ActionError::tool_error(
                "base_unreadable",
                format!("cannot read the invariants of base {rev}: {d}"),
            ));
        }
        Err(NoInvariants::Refused(i)) => Err(vec![i]),
    }
    .map_or_else(|p| (None, p), |b| (b, vec![]));
    let (at_base, head_inv) = (at_base.unwrap_or_default(), head_inv.unwrap_or_default());
    let changed = changed(&sha)?;
    if at_base.invariants.is_empty() && head_inv.invariants.is_empty() {
        if !refused.is_empty() {
            return Err(report::base_refused(&refused));
        }
        let mut r = check::nothing_declared();
        (r.base, r.changed_files) = (Some(sha), changed);
        return Ok((r, BTreeSet::new()));
    }
    let (mut r, covered) =
        check::run_union_detailed(&at_base, &head_inv, (&sha, changed), &snap()?, &readers);
    r.base_refused = !refused.is_empty();
    let (untested, unread) = summary::untested_rules(root, (&sha, head), index);
    r.untested_rules = untested;
    let notes = [
        (r.base_refused).then(|| report::base_refused_note(refused.len())),
        (!unread.is_empty()).then(|| report::unread_rules_note(&unread)),
    ];
    let notes: Vec<String> = notes.into_iter().flatten().collect();
    r.note = (!notes.is_empty()).then(|| notes.join("; "));
    Ok((r, covered))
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

/// Zones of the tree `sha` with its full-paths list; `None` when unreadable (ST-181).
pub fn base_zones(root: &Path, sha: &str) -> Option<zones::Zones> {
    let zones = zones_of_tree(root, sha).ok()?;
    Some(with_list(root, zones, sha))
}

/// `z` plus the full-paths list of the tree `at`; an unreadable list makes every path `Full`.
fn with_list(root: &Path, z: zones::Zones, at: &str) -> zones::Zones {
    match checkout::blob_at(root, at, "scripts/full-paths.toml") {
        Ok(text) => z.with_full_paths(text.as_deref()),
        Err(_) => z.all_full(),
    }
}

/// Zones a report reads (RG-41): the head's zones files plus the base's `scripts/full-paths.toml`; unreadable means every path `Full`.
pub fn report_zones(root: &Path, base: &str, head: &str) -> zones::Zones {
    match zones_of_tree(root, head) {
        Ok(z) => with_list(root, z, base),
        Err(_) => zones::Zones::default().all_full(),
    }
}

/// What the head and base trees give: the structural decisions (or the `decisions_error` key)
/// and the radius; never fails the summary.
type Derived = (
    Result<Vec<summary::SummaryDecision>, &'static str>,
    Option<summary::Radius>,
);

fn derive(
    root: &Path,
    index: &dyn Fn(&str) -> FileIndex,
    (head, base_sha): (&str, &str),
    changed: &[String],
    (covering, zones): (&coverage::Covering, &zones::Zones),
    readers: &[&dyn Reader],
) -> Derived {
    const UNREADABLE: &str = "decisions_unreadable";
    let Ok((head_snap, base_snap)) =
        checkout::read_tree(root, head).and_then(|h| Ok((h, checkout::read_tree(root, base_sha)?)))
    else {
        return (Err(UNREADABLE), None);
    };
    let radius = radius::radius(&head_snap, &base_snap, changed, index);
    let unreadable = readers
        .iter()
        .any(|r| (r.read(&head_snap).unreadable.iter()).any(|u| changed.contains(&u.path)));
    if unreadable {
        return (Err(UNREADABLE), radius);
    }
    let found = match extract::extract(&base_snap, &head_snap, changed, readers) {
        Ok(x) => Ok(x.decisions),
        Err(extract::ExtractError::ChangeTooLarge { .. }) => Err("change_too_large"),
    };
    let decisions = found.map(|ds| {
        extract::risk::risk(coverage::coverage(ds, covering), zones)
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
            .collect()
    });
    (decisions, radius)
}

/// The decision summary of `head` (default `HEAD`) against the merge-base with `base` (default
/// `origin/main`, else `main`), read from git trees (RG-ST64-5.1 to 6), on an injected per-file Rust
/// indexer (ST-119; the CLI passes a cached one). Stores nothing.
pub fn summarize_with(
    cwd: &Path,
    head: Option<&str>,
    base: Option<&str>,
    index: &dyn Fn(&str) -> FileIndex,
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
    let seen: RefCell<HashMap<String, FileIndex>> = RefCell::default();
    // The check, the radius and the decisions read the same files: each text is indexed once.
    let once = |text: &str| {
        if let Some(found) = seen.borrow().get(text) {
            return found.clone();
        }
        let found = index(text);
        seen.borrow_mut().insert(text.into(), found.clone());
        found
    };
    let index: &dyn Fn(&str) -> FileIndex = &once;
    let owned = readers_with(index);
    let readers: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
    let (found, covered) = check_tree(&root, &head, &base, index)
        .map_err(|e| unreadable(format!("{}: {}", e.id(), e.message())))?;
    let mut declared = names(
        repo::read_invariants_at(&root, &head).ok().flatten(),
        &readers,
    );
    let covering = coverage::Covering::from_report(&found, covered);
    let report = found.to_value();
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
    summary.base_refused = Some(found.base_refused);
    summary.analysis = Some(analyzers::indexed_version().into());
    let (decisions, radius) = derive(
        &root,
        index,
        (&head, base_sha),
        &changed,
        (&covering, &all),
        &readers,
    );
    match decisions {
        Ok(ds) => summary.decisions = Some(ds),
        Err(e) => summary.decisions_error = Some(e.into()),
    }
    summary.impact = radius;
    Ok(Computed {
        summary,
        default_base,
    })
}
