//! The current report of each pull request (ST-207 `02c_wave2b.md`, S1 to S8). The rules on a stored
//! report live in `anvil_diff::stored`; this file owns the records, the lock and the facts of the forge.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use anvil_core::{ActionError, Author, Change, ModuleStore, Output, Store, Value, decode, encode};
use anvil_diff::carry::Carry;
use anvil_diff::compose;
use anvil_diff::model::{Comparison, Report};
use anvil_diff::stored::{self, Stored};
use anvil_sources::forge::pr_locator;
use anvil_sqlite::SqliteStore;

use super::diff_read::{Analysis, stored_comparison};
use super::present;
use crate::clock::SystemClock;
use crate::modules::foundation::{object, text};
use crate::modules::{prs, snapshot};
use crate::store::{map_apply, map_store, wait};

/// id `<owner/repo#n>/<stored id>`, field `body`; written once.
pub(super) const REPORT: &str = "report";
/// id `<owner/repo#n>` in lower case, fields `report` and `decided`.
pub(super) const CURRENT: &str = "current";

/// The actions that get `data_dir` and `forge`.
const WITH_FORGE: [&str; 3] = ["diff.report", "diff.interpret", "diff.interpretation.purge"];

/// Adds the directory of the store and what the last `prs.refresh` said of the pull request `pr`
/// (`forge`: `head`, `base_ref`, `base_oid`; absent when unknown), replacing what the caller sent.
pub(crate) fn with_forge(name: &str, input: Value, store: &SqliteStore) -> Value {
    if !WITH_FORGE.contains(&name) {
        return input;
    }
    let Value::Object(mut m) = input else {
        return input;
    };
    m.remove("data_dir");
    m.remove("forge");
    if let Some(dir) = store.path().parent() {
        m.insert("data_dir".into(), Value::Str(dir.display().to_string()));
    }
    let pr = match m.get("pr") {
        Some(Value::Str(p)) => pr_key(p),
        _ => None,
    };
    if let Some(forge) = pr.and_then(|pr| facts(store, &pr)) {
        m.insert("forge".into(), forge);
    }
    Value::Object(m)
}

/// The row of `pr` in the latest snapshot of `prs.refresh` that has it (S1).
fn facts(store: &SqliteStore, pr: &str) -> Option<Value> {
    let view = ModuleStore::new(store, "prs", Author::System, &SystemClock);
    let found = prs::ENVIRONMENTS.iter().filter_map(|env| {
        let login = wait(prs::login_of(&view, env)).ok()??;
        let snap = snapshot::read(&view, env, &login).ok()??;
        Some((snap.fetched_at, row(&snap.body, pr)?))
    });
    found.max_by_key(|f| f.0).map(|f| f.1)
}

fn row(body: &str, pr: &str) -> Option<Value> {
    let Value::Object(body) = decode(body)? else {
        return None;
    };
    let Value::List(rows) = body.get("prs")? else {
        return None;
    };
    rows.iter().find_map(|r| {
        text(r, "locator").filter(|l| l.eq_ignore_ascii_case(pr))?;
        let fact = |k| Some(Value::Str(text(r, k)?.into()));
        Some(object([
            ("head", fact("head")?),
            ("base_ref", fact("base")?),
            ("base_oid", fact("base_oid")?),
        ]))
    })
}

/// `<owner/repo#n>` in lower case.
pub(super) fn pr_key(pr: &str) -> Option<String> {
    let (owner, repo, n) = pr_locator(pr)?;
    Some(format!("{owner}/{repo}#{n}").to_ascii_lowercase())
}

/// The data directory, when the report of `head` against the named `base` can be current (S2).
pub(super) fn current_able(
    input: &Value,
    head: &str,
    base: Option<(&str, &str)>,
    requested_ref: &str,
) -> Option<PathBuf> {
    let Value::Object(m) = input else {
        return None;
    };
    let forge = m.get("forge")?;
    let same_base = match base {
        Some((oid, name)) => {
            text(forge, "base_oid") == Some(oid) && text(forge, "base_ref") == Some(name)
        }
        None => {
            let name = requested_ref
                .strip_prefix("origin/")
                .unwrap_or(requested_ref);
            text(forge, "base_ref") == Some(name)
        }
    };
    let dir = text(input, "data_dir").map(PathBuf::from);
    dir.filter(|_| same_base && text(forge, "head") == Some(head))
}

/// Both fields of `current/<pr>`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Current {
    pub report: String,
    pub decided: Option<String>,
}

pub(super) async fn current<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
) -> Result<Option<Current>, ActionError> {
    let st = present(view.state(CURRENT, pr).await.map_err(map_store)?);
    Ok(st.and_then(|s| {
        Some(Current {
            report: s.text("report")?,
            decided: s.text("decided"),
        })
    }))
}

fn report_unreadable(id: &str) -> ActionError {
    ActionError::tool_error("report_unreadable", format!("report {id}: cannot be read"))
}

/// The record `key` (`<pr>/<id>`) with `body`, when it decodes to a report of that id.
fn decoded(key: &str, body: Option<&str>) -> Option<Stored> {
    let stored = Stored::from_value(&decode(body?)?).ok()?;
    (key.rsplit('/').next() == Some(stored.id().as_str())).then_some(stored)
}

/// The stored report `id` of `pr`; `report_unreadable` names it when it does not decode.
pub(super) async fn read<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
    id: &str,
) -> Result<Stored, ActionError> {
    let key = format!("{pr}/{id}");
    let st = present(view.state(REPORT, &key).await.map_err(map_store)?);
    let body = st.and_then(|s| s.text("body"));
    decoded(&key, body.as_deref()).ok_or_else(|| report_unreadable(id))
}

/// `true` when the record `id` with `body` is not a stored report of that id.
pub(super) fn unreadable(id: &str, body: Option<&str>) -> bool {
    decoded(id, body).is_none()
}

/// Every decision id of the stored reports of `pr` (I9).
pub(super) async fn used_ids<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
) -> Result<BTreeSet<String>, ActionError> {
    let prefix = format!("{pr}/");
    let mut used = BTreeSet::new();
    for (key, st) in view.records(REPORT).await.map_err(map_store)? {
        let Some(st) = present(Some(st)).filter(|_| key.starts_with(&prefix)) else {
            continue;
        };
        let id = key.strip_prefix(&prefix).unwrap_or(&key);
        let stored =
            decoded(&key, st.text("body").as_deref()).ok_or_else(|| report_unreadable(id))?;
        used.extend(stored.used());
    }
    Ok(used)
}

/// The comparison the stored report `id` was composed from.
pub(super) async fn comparison_of<S: Store>(
    view: &ModuleStore<'_, S>,
    id: &str,
    stored: &Stored,
) -> Result<Comparison, ActionError> {
    if let Some(c) = &stored.comparison {
        return Ok(c.clone());
    }
    let found = stored_comparison(view, &stored.report.comparison).await?;
    found.ok_or_else(|| report_unreadable(id))
}

/// The decisions of the stored report `id` followed to `a`.
pub(super) async fn carry_of<S: Store>(
    view: &ModuleStore<'_, S>,
    id: &str,
    stored: &Stored,
    a: &Analysis,
) -> Result<Carry, ActionError> {
    let comparison = comparison_of(view, id, stored).await?;
    stored
        .carry(&a.inputs(), &comparison)
        .map_err(|_| report_unreadable(id))
}

/// The writes that store `stored` and move the named fields of `current/<pr>` to it.
pub(super) fn writes(pr: &str, stored: &Stored, moved: &[&str]) -> Vec<(String, String, Change)> {
    let id = stored.id();
    let body = encode(&stored.to_value());
    let report = Change::field("body", body.as_bytes());
    let mut out = vec![(REPORT.to_string(), format!("{pr}/{id}"), report)];
    out.extend(moved.iter().map(|field| {
        let change = Change::field(field, id.as_bytes());
        (CURRENT.to_string(), pr.to_string(), change)
    }));
    out
}

fn answer(id: &str, report: &Report, comparison: Option<&Comparison>) -> Output {
    let mut m = BTreeMap::from([
        ("id".to_string(), Value::Str(id.into())),
        ("report".into(), report.to_value()),
    ]);
    m.extend(comparison.map(|c| ("comparison".to_string(), c.to_value())));
    Value::Object(m)
}

/// An exclusive lock on `<data>/<name>`, held until the file is dropped.
pub(super) fn lock(data: &Path, name: &str) -> Result<File, ActionError> {
    let f = lock_file(data, name)?;
    f.lock().map_err(lock_failed)?;
    Ok(f)
}

pub(super) fn lock_file(data: &Path, name: &str) -> Result<File, ActionError> {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(data.join(name));
    file.map_err(lock_failed)
}

fn lock_failed(e: std::io::Error) -> ActionError {
    ActionError::tool_error("report_lock_failed", e.to_string())
}

pub(super) const REPORT_LOCK: &str = "diff-report.lock";

fn key_of(repo: &str, pr: u32) -> String {
    format!("{repo}#{pr}").to_ascii_lowercase()
}

/// The current report of `a`: the stored one, else composed from the last decided one, stored (S5).
pub(super) async fn built<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    a: &Analysis,
) -> Result<Output, ActionError> {
    let pr = key_of(&a.pr.repo, a.pr.pr);
    let _lock = lock(data, REPORT_LOCK)?;
    let now = current(view, &pr).await?;
    let mut decided = None;
    if let Some(now) = &now {
        let s = read(view, &pr, &now.report).await?;
        if s.base_key == stored::base_key(&a.inputs(), &a.pr) && s.report.decisions.is_some() {
            let c = comparison_of(view, &now.report, &s).await?;
            return Ok(answer(&now.report, &s.report, Some(&c)));
        }
        decided = now.decided.clone();
    }
    let carry = match &decided {
        Some(id) => carry_of(view, id, &read(view, &pr, id).await?, a).await?,
        None => Carry::default(),
    };
    let report = compose::report(&a.inputs(), &a.pr, carry, None);
    let s = Stored::new(&a.inputs(), &a.pr, report, decided);
    view.apply(&writes(&pr, &s, &["report", "decided"]))
        .await
        .map_err(map_apply)?;
    Ok(answer(&s.id(), &s.report, Some(&a.comparison)))
}

/// An `unavailable` report is stored and moves `report` only (S4).
pub(super) async fn unavailable<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    report: Report,
) -> Result<Output, ActionError> {
    let pr = key_of(&report.repo, report.pr);
    let _lock = lock(data, REPORT_LOCK)?;
    let mut predecessor = None;
    if let Some(now) = current(view, &pr).await? {
        let s = read(view, &pr, &now.report).await?;
        if s.base_key == report.key {
            return Ok(answer(&now.report, &s.report, None));
        }
        predecessor = now.decided;
    }
    let s = Stored {
        base_key: report.key.clone(),
        revisions: BTreeMap::new(),
        report,
        predecessor,
        comparison: None,
    };
    view.apply(&writes(&pr, &s, &["report"]))
        .await
        .map_err(map_apply)?;
    Ok(answer(&s.id(), &s.report, None))
}
