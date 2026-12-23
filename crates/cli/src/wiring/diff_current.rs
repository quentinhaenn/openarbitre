//! The current report of each pull request (ST-207 `02c_wave2b.md`, S1 to S8). The rules on a stored
//! report live in `anvil_diff::stored`; this file owns the records, the lock and the facts of the forge.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use anvil_core::{ActionError, Author, Change, ModuleStore, Output, Store, Value, decode, encode};
use anvil_diff::account::PrContext;
use anvil_diff::carry::{self, Carry};
use anvil_diff::comparison;
use anvil_diff::compose;
use anvil_diff::model::{Comparison, Report, ReportLimit, Status};
use anvil_diff::stored::{self, Stored};
use anvil_sources::forge::pr_locator;
use anvil_sqlite::SqliteStore;

use super::diff_prepared;
use super::diff_read::{Analysis, stored_comparison};
use super::{clone_of, diff_review, present, refusal};
use crate::clock::SystemClock;
use crate::modules::foundation::{object, text};
use crate::modules::{prs, snapshot};
use crate::store::{map_apply, map_store, wait};

/// id `<owner/repo#n>/<stored id>`, field `body`; written once.
pub(super) const REPORT: &str = "report";
/// id `<owner/repo#n>` in lower case, fields `report` and `decided`.
pub(super) const CURRENT: &str = "current";

/// The actions that get `data_dir` and `forge`.
const WITH_FORGE: [&str; 11] = [
    "diff.report",
    "diff.interpret",
    "diff.interpretation.purge",
    "diff.summarize",
    "diff.verdict",
    "diff.ask",
    "diff.answer",
    "diff.objection.resolve",
    "diff.reviews",
    "diff.gate",
    "diff.override",
];

/// Adds the directory of the store and what the last `prs.refresh` said of the pull request `pr`
/// (`forge`: `head`, `base_ref`, `base_oid`, `body_hash`; absent when unknown), and for
/// `diff.report` of the open ones (`prepared`), replacing what the caller sent.
pub(crate) fn with_forge(name: &str, input: Value, store: &SqliteStore) -> Value {
    if !WITH_FORGE.contains(&name) {
        return input;
    }
    let Value::Object(mut m) = input else {
        return input;
    };
    m.remove("data_dir");
    m.remove("forge");
    m.remove("prepared");
    m.remove("cycle");
    if name == "diff.report"
        && let Some(listed) = diff_prepared::listed(store)
    {
        m.insert("prepared".into(), listed);
    }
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
    if let (true, Some(Value::Str(p))) = (
        matches!(name, "diff.gate" | "diff.override"),
        m.get("pr").cloned(),
    ) {
        let now = Value::Object(m.clone());
        let cycle = diff_review::merge_verdict::cycle_value(store, &p, &now);
        m.insert("cycle".into(), cycle);
    }
    Value::Object(m)
}

/// `(fetched_at, body)` of the list of each environment bound to an account; `None` when it cannot be read.
pub(super) fn snapshots(store: &SqliteStore) -> Vec<Option<(u64, String)>> {
    let view = ModuleStore::new(store, "prs", Author::System, &SystemClock);
    let bound = prs::ENVIRONMENTS
        .iter()
        .filter_map(|env| match wait(prs::login_of(&view, env)) {
            Ok(None) => None,
            Ok(Some(login)) => {
                let snap = snapshot::read(&view, env, &login).ok().flatten();
                Some(snap.map(|s| (s.fetched_at, s.body)))
            }
            Err(_) => Some(None),
        });
    bound.collect()
}

/// The rows of a list body, and whether the list was cut short.
pub(crate) fn list_of(body: &str) -> Option<(Vec<Value>, bool)> {
    let Value::Object(mut body) = decode(body)? else {
        return None;
    };
    let truncated = body.get("truncated") != Some(&Value::Bool(false));
    match body.remove("prs")? {
        Value::List(rows) => Some((rows, truncated)),
        _ => None,
    }
}

/// The row of `pr` in the latest snapshot of `prs.refresh` that has it (S1).
fn facts(store: &SqliteStore, pr: &str) -> Option<Value> {
    let found = snapshots(store)
        .into_iter()
        .flatten()
        .filter_map(|(at, body)| Some((at, row(&body, pr)?)));
    found.max_by_key(|f| f.0).map(|f| f.1)
}

fn row(body: &str, pr: &str) -> Option<Value> {
    list_of(body)?.0.iter().find_map(|r| {
        text(r, "locator").filter(|l| l.eq_ignore_ascii_case(pr))?;
        let fact = |k| Some(Value::Str(text(r, k)?.into()));
        let mut facts = vec![
            ("head", fact("head")?),
            ("base_ref", fact("base")?),
            ("base_oid", fact("base_oid")?),
        ];
        let body = text(r, "body_hash").filter(|h| !h.is_empty());
        facts.extend(body.map(|h| ("body_hash", Value::Str(h.into()))));
        // the head branch, only of a pull request known not to be a fork (ST-245 rule 5)
        if matches!(r, Value::Object(o) if o.get("cross_repo") == Some(&Value::Bool(false))) {
            facts.extend(fact("head_ref").map(|b| ("branch", b)));
        }
        Some(object(facts))
    })
}

/// What the forge last said of `key`, if `input` carries it.
pub(super) fn forge<'a>(input: &'a Value, key: &str) -> Option<&'a str> {
    let Value::Object(m) = input else {
        return None;
    };
    text(m.get("forge")?, key)
}

/// The data directory `with_forge` added.
pub(super) fn data_dir(input: &Value) -> Result<PathBuf, ActionError> {
    let dir = text(input, "data_dir").map(PathBuf::from);
    dir.ok_or_else(|| ActionError::tool_error("report_lock_failed", "the store has no directory"))
}

/// What the analysis of the stored report `id` is composed from.
pub(super) async fn analysis_of<S: Store>(
    view: &ModuleStore<'_, S>,
    id: &str,
    stored: &Stored,
) -> Result<Analysis, ActionError> {
    let report = &stored.report;
    let (owner, repo) = report
        .repo
        .split_once('/')
        .ok_or_else(|| report_unreadable(id))?;
    let root = clone_of(view, owner, repo).await?;
    comparison::guards(&root).map_err(|e| refusal(e.id(), format!("{e:?}")))?;
    let kept = comparison_of(view, id, stored).await?;
    let pr = PrContext {
        repo: report.repo.clone(),
        pr: report.pr,
        requested_ref: report.base.requested_ref.clone(),
    };
    Ok(Analysis::new(root, kept, pr))
}

/// Built with the pull request body the forge gives now, and with its block contents.
fn fresh(s: &Stored, body: Option<&str>) -> bool {
    s.contents.is_some() && body.is_none_or(|b| s.body.as_deref() == Some(b))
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
        None => text(forge, "base_ref") == Some(stored::branch(requested_ref)),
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

const UNREADABLE: &str = "report_unreadable";

fn report_unreadable(id: &str) -> ActionError {
    ActionError::tool_error(UNREADABLE, format!("report {id}: cannot be read"))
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

/// `(id, report)` of every record of `pr`; `None` when unreadable.
// ponytail: reads the reports of every pull request; index by pull request when it is slow.
async fn reports_of<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
) -> Result<Vec<(String, Option<Stored>)>, ActionError> {
    let prefix = format!("{pr}/");
    let all = view.records(REPORT).await.map_err(map_store)?;
    Ok(all
        .into_iter()
        .filter_map(|(key, st)| {
            let id = key.strip_prefix(&prefix)?.to_string();
            let st = present(Some(st))?;
            Some((id, decoded(&key, st.text("body").as_deref())))
        })
        .collect())
}

/// Every decision id of the stored reports of `pr` (I9).
pub(super) async fn used_ids<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
) -> Result<BTreeSet<String>, ActionError> {
    let mut used = BTreeSet::new();
    for (id, stored) in reports_of(view, pr).await? {
        used.extend(stored.ok_or_else(|| report_unreadable(&id))?.used());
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

/// The decisions of the stored report `id`, composed from `comparison`, followed to `a`.
pub(super) fn carry_of(
    id: &str,
    stored: &Stored,
    comparison: &Comparison,
    a: &Analysis,
) -> Result<Carry, ActionError> {
    stored
        .carry(&a.inputs(), comparison)
        .map_err(|_| report_unreadable(id))
}

/// Restores what earlier reports of the analysis `base_key` held; an unreadable one is skipped (S5).
async fn restore<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
    base_key: &str,
    a: &Analysis,
    out: &mut Carry,
) -> Result<(), ActionError> {
    for (id, stored) in reports_of(view, pr).await? {
        let Some(s) = stored.filter(|s| s.base_key == base_key && s.report.decisions.is_some())
        else {
            continue;
        };
        let earlier = match comparison_of(view, &id, &s).await {
            Ok(c) => carry_of(&id, &s, &c, a),
            Err(e) => Err(e),
        };
        match earlier {
            Ok(earlier) => {
                // As stored: the analysis is the same, and `carry` reorders the fragments.
                let ids: BTreeSet<&str> = earlier.kept.iter().map(|d| d.id.as_str()).collect();
                let held = s.report.decisions.iter().flatten();
                let held = held.filter(|d| ids.contains(d.id.as_str())).cloned();
                carry::restore(out, held.collect());
            }
            Err(e) if e.id() == UNREADABLE => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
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

pub(super) fn lock_failed(e: std::io::Error) -> ActionError {
    ActionError::tool_error("report_lock_failed", e.to_string())
}

pub(super) const REPORT_LOCK: &str = "diff-report.lock";

fn key_of(repo: &str, pr: u32) -> String {
    format!("{repo}#{pr}").to_ascii_lowercase()
}

/// Whether `current` moved since the action started, to another head (S6).
async fn overtaken<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
    (seen, now): (Option<&Current>, Option<&Current>),
    head: &str,
) -> Result<bool, ActionError> {
    let Some(now) = now.filter(|n| seen.is_none_or(|s| s.report != n.report)) else {
        return Ok(false);
    };
    Ok(read(view, pr, &now.report).await?.report.head != head)
}

/// The answer that stores nothing and has no `id`, saying which record cannot be read (S6, S8).
fn aside(mut report: Report, comparison: Option<&Comparison>, why: Option<ActionError>) -> Output {
    if let Some(e) = why {
        let marker = report
            .limits
            .iter()
            .position(|l| l.code == "review_fields_unavailable");
        let limit = ReportLimit {
            analyzer: None,
            code: UNREADABLE.into(),
            text: e.message().into(),
        };
        let at = marker.unwrap_or(report.limits.len());
        report.limits.insert(at, limit);
    }
    let mut m = BTreeMap::from([("report".to_string(), report.to_value())]);
    m.extend(comparison.map(|c| ("comparison".to_string(), c.to_value())));
    Value::Object(m)
}

/// The current report of `a`: the stored one, else composed from the last decided one, stored (S5).
pub(super) async fn built<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    a: &Analysis,
    seen: Option<&Current>,
    (body, now): (Option<&str>, i64),
) -> Result<Output, ActionError> {
    let pr = key_of(&a.pr.repo, a.pr.pr);
    let _lock = lock(data, REPORT_LOCK)?;
    let why = match current_of(view, &pr, a, seen, (body, now)).await {
        Ok(Some(answer)) => return Ok(answer),
        Ok(None) => None,
        Err(e) if e.id() == UNREADABLE => Some(e),
        Err(e) => return Err(e),
    };
    let report = compose::report(&a.inputs(), &a.pr, Carry::default(), None);
    Ok(aside(report, Some(&a.comparison), why))
}

/// `built` under the lock; `None` when the head is no longer the one to store.
async fn current_of<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
    a: &Analysis,
    seen: Option<&Current>,
    (body, clock): (Option<&str>, i64),
) -> Result<Option<Output>, ActionError> {
    let now = current(view, pr).await?;
    if overtaken(view, pr, (seen, now.as_ref()), &a.comparison.head).await? {
        return Ok(None);
    }
    let base_key = stored::base_key(&a.inputs(), &a.pr);
    let mut decided = None;
    if let Some(now) = &now {
        let s = read(view, pr, &now.report).await?;
        let all_ok = a
            .comparison
            .analyzers
            .iter()
            .all(|x| x.status == Status::Ok);
        let outdated = s.comparison.is_some() && all_ok;
        let same = s.base_key == base_key && s.report.decisions.is_some();
        if same && !outdated && fresh(&s, body) {
            let c = comparison_of(view, &now.report, &s).await?;
            return Ok(Some(answer(&now.report, &s.report, Some(&c))));
        }
        decided = now.decided.clone();
    }
    let mut carry = Carry::default();
    let mut previous = None;
    if let Some(id) = &decided {
        let s = read(view, pr, id).await?;
        let c = comparison_of(view, id, &s).await?;
        carry = carry_of(id, &s, &c, a)?;
        restore(view, pr, &base_key, a, &mut carry).await?;
        previous = Some(s);
    }
    let report = compose::report(&a.inputs(), &a.pr, carry, None);
    let s = Stored {
        body: body.map(Into::into),
        ..Stored::new(&a.inputs(), &a.pr, report, decided)
    };
    let mut all = writes(pr, &s, &["report", "decided"]);
    all.extend(diff_review::lineage_writes(view, pr, &s, previous.as_ref(), clock).await?);
    view.apply(&all).await.map_err(map_apply)?;
    Ok(Some(answer(&s.id(), &s.report, Some(&a.comparison))))
}

/// An `unavailable` report is stored and moves `report` only (S4).
pub(super) async fn unavailable<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    report: Report,
    seen: Option<&Current>,
    body: Option<&str>,
) -> Result<Output, ActionError> {
    let pr = key_of(&report.repo, report.pr);
    let _lock = lock(data, REPORT_LOCK)?;
    let why = match unavailable_of(view, &pr, &report, seen, body).await {
        Ok(Some(answer)) => return Ok(answer),
        Ok(None) => None,
        Err(e) if e.id() == UNREADABLE => Some(e),
        Err(e) => return Err(e),
    };
    Ok(aside(report, None, why))
}

async fn unavailable_of<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
    report: &Report,
    seen: Option<&Current>,
    body: Option<&str>,
) -> Result<Option<Output>, ActionError> {
    let now = current(view, pr).await?;
    if overtaken(view, pr, (seen, now.as_ref()), &report.head).await? {
        return Ok(None);
    }
    let mut predecessor = None;
    if let Some(now) = now {
        let s = read(view, pr, &now.report).await?;
        if s.base_key == report.key && fresh(&s, body) {
            return Ok(Some(answer(&now.report, &s.report, None)));
        }
        predecessor = now.decided;
    }
    let s = Stored {
        base_key: report.key.clone(),
        revisions: BTreeMap::new(),
        report: report.clone(),
        predecessor,
        comparison: None,
        contents: Some(BTreeMap::new()),
        body: body.map(Into::into),
    };
    view.apply(&writes(pr, &s, &["report"]))
        .await
        .map_err(map_apply)?;
    Ok(Some(answer(&s.id(), &s.report, None)))
}
