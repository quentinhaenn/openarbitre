//! `diff.interpret`, its policy and its purge (ST-207 `02c_wave2b.md`, I1 to I9, P1 to P3).
//! What is sent, checked and recorded is decided in `anvil_diff::{compose, interpret}`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{DirBuilder, OpenOptions, TryLockError};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Instant;

use anvil_codegraph::rust::items::sha256_hex;
use anvil_core::{
    ActionDescriptor, ActionError, AiError, Change, Context, ModuleStore, Network, Output, Schema,
    Store, Value, decode, encode,
};
use anvil_diff::account::PrContext;
use anvil_diff::carry::Carry;
use anvil_diff::comparison;
use anvil_diff::compose::{self, Run};
use anvil_diff::interpret::{
    self, Attempt, Built, Cost, Outcome, Policy, PrMeta, RequestError, RunInput, TIMEOUT_MS,
};
use anvil_diff::stored::{self, Stored};
use anvil_sources::forge::pr_locator;

use super::diff_current::{self, REPORT_LOCK};
use super::diff_read::{Analysis, shipped_versions};
use super::{clone_of, present, refusal};
use crate::modules::foundation::{self, action, object, prop, string, text};
use crate::modules::interpret_ai;
use crate::store::{map_apply, map_store};

/// id = run id, field `body`; the bytes of the request are never in it.
pub(super) const RUN: &str = "interpretation-run";
/// id `<owner/repo>` in lower case, field `allow_cycle_docs`.
pub(super) const POLICY: &str = "policy";

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    let pilot = |d: ActionDescriptor| ActionDescriptor {
        mutating: true,
        pilot_only: true,
        ..d
    };
    vec![
        ActionDescriptor {
            requires_network: BTreeSet::from([Network::Ai]),
            ..pilot(action(
                "diff.interpret",
                "Sends to the model, once, the changed lines of the current report not explained yet, those of cycle documents included whatever the policy, with lines around them and the author's words (commit messages, comments); other text of cycle documents only if diff.policy.set allows it. Stores the report it gives; each run is paid.",
                vec![
                    prop("pr", "Pull request <owner>/<repo>#<n>.", true, string(None)),
                    prop(
                        "report",
                        "Id of the current report, as diff.report gave it.",
                        true,
                        string(None),
                    ),
                    prop(
                        "again",
                        "Pay for another run of a report already interpreted.",
                        true,
                        Schema::Boolean,
                    ),
                ],
                vec![
                    prop("id", "Id of the stored report.", true, string(None)),
                    prop("report", "The report.", true, Schema::Any),
                    prop(
                        "current",
                        "False when a newer report became current during the run.",
                        true,
                        Schema::Boolean,
                    ),
                ],
            ))
        },
        pilot(action(
            "diff.policy.set",
            "Says whether cycle documents may be sent to the model as extra context for a repository (off by default). Off is not a full exclusion: the changed lines of cycle documents are part of the diff and are sent either way.",
            vec![
                prop("repo", "Repository <owner>/<repo>.", true, string(None)),
                prop(
                    "allow_cycle_docs",
                    "Send cycle documents as extra context; their changed lines are sent either way.",
                    true,
                    Schema::Boolean,
                ),
            ],
            vec![
                prop("repo", "The repository.", true, string(None)),
                prop("allow_cycle_docs", "As recorded.", true, Schema::Boolean),
            ],
        )),
        pilot(action(
            "diff.interpretation.purge",
            "Deletes for good the request a run sent. The record of the run stays, and so do the quotes already stored in reports (commit messages, comments, cycle documents).",
            vec![prop("run", "Id of the run.", true, string(None))],
            vec![prop("run", "The run.", true, string(None))],
        )),
    ]
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn flag(input: &Value, key: &str) -> bool {
    matches!(input, Value::Object(m) if m.get(key) == Some(&Value::Bool(true)))
}

fn field<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

fn int(v: &Value, key: &str) -> Option<i64> {
    match field(v, key) {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    }
}

fn not_current() -> ActionError {
    refusal(
        "report_not_current",
        "not the current report of the pull request at the head the forge last gave; read diff.report again",
    )
}

/// The current report named by the caller.
struct Target {
    key: String,
    id: String,
    stored: Stored,
}

/// The report `input` names, if current and at the head of the forge (I1).
async fn target<S: Store>(
    view: &ModuleStore<'_, S>,
    input: &Value,
    key: String,
) -> Result<Target, ActionError> {
    let id = text(input, "report").unwrap_or_default().to_string();
    let now = diff_current::current(view, &key).await?;
    if now.is_none_or(|n| n.report != id) {
        return Err(not_current());
    }
    let stored = diff_current::read(view, &key, &id).await?;
    let forge = field(input, "forge");
    let head = forge.and_then(|f| text(f, "head"));
    let base_ref = forge.and_then(|f| text(f, "base_ref"));
    let report = &stored.report;
    let base = &report.base.requested_oid;
    if report.comparison != comparison::key(&shipped_versions(), base, &report.head)
        || head != Some(report.head.as_str())
        || base_ref != Some(stored::branch(&report.base.requested_ref))
    {
        return Err(not_current());
    }
    Ok(Target { key, id, stored })
}

/// A run already recorded for this analysis is told, not paid again (I4, I6).
async fn not_paid_yet<S: Store>(view: &ModuleStore<'_, S>, t: &Target) -> Result<(), ActionError> {
    let all = view.records(RUN).await.map_err(map_store)?;
    let last = all
        .into_iter()
        .filter_map(|(_, st)| decode(&present(Some(st))?.text("body")?))
        .filter(|r| matches!(r, Value::Object(_)))
        .filter(|r| {
            text(r, "base_key") == Some(t.stored.base_key.as_str())
                && int(r, "pr") == Some(i64::from(t.stored.report.pr))
                && text(r, "repo").is_some_and(|x| x.eq_ignore_ascii_case(&t.stored.report.repo))
        })
        .max_by_key(|r| int(r, "started_ms"));
    let Some(run) = last else {
        return Ok(());
    };
    let outcome = match text(&run, "outcome").unwrap_or("started") {
        "started" => "interrupted",
        other => other,
    };
    let cost = field(&run, "cost")
        .and_then(|c| int(c, "microusd"))
        .map_or_else(|| "unknown".into(), |n| format!("{n} micro-USD"));
    Err(refusal(
        "already_interpreted",
        format!(
            "already interpreted: outcome {outcome}, cost {cost}; pass again to pay another run"
        ),
    ))
}

async fn policy<S: Store>(view: &ModuleStore<'_, S>, repo: &str) -> Result<Policy, ActionError> {
    let id = repo.to_ascii_lowercase();
    let st = present(view.state(POLICY, &id).await.map_err(map_store)?);
    Ok(Policy {
        allow_memory_notes: false,
        allow_cycle_docs: st.and_then(|s| s.text(ALLOW)).as_deref() == Some("true"),
    })
}

fn nothing() -> ActionError {
    refusal(
        "nothing_to_interpret",
        "no changed line is left to explain and may be sent",
    )
}

/// What one run would send, and what it composes with (I5).
struct Prepared {
    analysis: Analysis,
    carry: Carry,
    built: Built,
}

async fn prepare<S: Store>(view: &ModuleStore<'_, S>, t: &Target) -> Result<Prepared, ActionError> {
    let report = &t.stored.report;
    if report.decisions.is_none() {
        return Err(nothing());
    }
    let (owner, repo) = report.repo.split_once('/').ok_or_else(not_current)?;
    let root = clone_of(view, owner, repo).await?;
    comparison::guards(&root).map_err(|e| refusal(e.id(), format!("{e:?}")))?;
    let kept = diff_current::comparison_of(view, &t.id, &t.stored).await?;
    let pr = PrContext {
        repo: report.repo.clone(),
        pr: report.pr,
        requested_ref: report.base.requested_ref.clone(),
    };
    let analysis = Analysis::new(root, kept, pr);
    let carry = diff_current::carry_of(&t.id, &t.stored, &analysis.comparison, &analysis)?;
    let skip: BTreeSet<String> = carry
        .kept
        .iter()
        .flat_map(|d| d.fragments.iter().cloned())
        .collect();
    let candidates = compose::candidates(&analysis.inputs(), &skip);
    let meta = PrMeta {
        number: Some(i64::from(analysis.pr.pr)),
        title: None,
    };
    let policy = policy(view, &analysis.pr.repo).await?;
    let built =
        interpret::build_request(&analysis.pr.repo, &meta, &candidates, &policy).map_err(|e| {
            match e {
                RequestError::TooLarge => interpret::failure_error("request_too_large", None),
                RequestError::DuplicateId => ActionError::tool_error(
                    "request_invalid",
                    "two items of the request share an id",
                ),
            }
        })?;
    if !built.kinds.contains_key("fragment") {
        return Err(nothing());
    }
    Ok(Prepared {
        analysis,
        carry,
        built,
    })
}

fn request_file(data: &Path, run: &str) -> PathBuf {
    data.join("interpretation").join(format!("{run}.json"))
}

fn file_failed(e: std::io::Error) -> ActionError {
    ActionError::tool_error("request_file_failed", e.to_string())
}

/// The bytes sent, in a private file beside the store (P2).
fn write_request(path: &Path, bytes: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    }
    let mut f = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(bytes.as_bytes())
}

fn remove(path: &Path) -> Result<(), ActionError> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(file_failed(e)),
        _ => Ok(()),
    }
}

/// Deletes the request files of runs past their retention (P2).
async fn prune<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    now: i64,
) -> Result<(), ActionError> {
    for (run, st) in view.records(RUN).await.map_err(map_store)? {
        let body = present(Some(st)).and_then(|s| decode(&s.text("body")?));
        if body
            .and_then(|b| int(&b, "expires_ms"))
            .is_some_and(|t| t <= now)
        {
            remove(&request_file(data, &run))?;
        }
    }
    Ok(())
}

fn run_write(run: &str, body: &Value) -> (String, String, Change) {
    let change = Change::field("body", encode(body).as_bytes());
    (RUN.into(), run.into(), change)
}

/// The record `started`, then the request file: both exist before the process does (I6).
async fn start<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    p: &Prepared,
    base_key: &str,
    (run, started): (&str, i64),
) -> Result<(), ActionError> {
    let expires = started.saturating_add(interpret::RETENTION_MS);
    let record = object([
        ("schema", Value::Int(1)),
        ("run", s(run)),
        ("repo", s(&p.analysis.pr.repo)),
        ("pr", Value::Int(i64::from(p.analysis.pr.pr))),
        ("head", s(&p.analysis.comparison.head)),
        ("base_key", s(base_key)),
        ("started_ms", Value::Int(started)),
        ("expires_ms", Value::Int(expires)),
        ("outcome", s("started")),
        ("cost", s("unknown")),
    ]);
    view.apply(&[run_write(run, &record)])
        .await
        .map_err(map_apply)?;
    if let Err(e) = write_request(&request_file(data, run), &p.built.bytes) {
        discard(view, data, run).await?;
        return Err(file_failed(e));
    }
    Ok(())
}

/// Removes the record and the file of a run that sent nothing (I7).
async fn discard<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    run: &str,
) -> Result<(), ActionError> {
    view.apply(&[(RUN.into(), run.into(), Change::Delete)])
        .await
        .map_err(map_apply)?;
    remove(&request_file(data, run))
}

/// The failure of a result for which no process was started.
fn unsent(res: &Result<Value, AiError>) -> Option<&str> {
    match res {
        Err(AiError::NotConfigured) => Some("ai_not_configured"),
        Ok(v) => field(v, "meta")
            .and_then(|m| text(m, "failure"))
            .filter(|f| *f == "confinement_unsafe"),
        Err(_) => None,
    }
}

/// The attempts the port gave, else the one the action measured (I8).
fn attempts(meta: Option<&Value>, outcome: &Outcome, duration_ms: i64) -> Vec<Attempt> {
    let given = match meta.and_then(|m| field(m, "attempts")) {
        Some(Value::List(l)) => l.as_slice(),
        _ => &[],
    };
    let parsed: Vec<Attempt> = given
        .iter()
        .filter_map(|a| {
            Some(Attempt {
                outcome: text(a, "outcome")?.into(),
                n: foundation::int(a, "n")?,
                duration_ms: foundation::int(a, "duration_ms")?,
                cost: field(a, "cost")
                    .and_then(|c| int(c, "microusd"))
                    .map_or(Cost::Unknown, Cost::Micro),
            })
        })
        .collect();
    if !parsed.is_empty() {
        return parsed;
    }
    vec![Attempt {
        n: 1,
        outcome: match outcome {
            Outcome::Ok(_) => "ok".into(),
            Outcome::Failed { id, .. } => id.clone(),
        },
        duration_ms,
        cost: Cost::Unknown,
    }]
}

/// What the call gave, and when it began.
struct Answered {
    res: Result<Value, AiError>,
    outcome: Outcome,
    started: i64,
    duration_ms: i64,
}

/// The final run record: `run_record` without the request, with the base key.
fn final_record(p: &Prepared, a: &Answered, base_key: &str) -> BTreeMap<String, Value> {
    let meta = a.res.as_ref().ok().and_then(|v| field(v, "meta"));
    let argv = Value::List(interpret_ai::argv().iter().map(|x| s(x)).collect());
    let input = RunInput {
        repo: &p.analysis.pr.repo,
        pr: i64::from(p.analysis.pr.pr),
        head: &p.analysis.comparison.head,
        trigger: "explicit",
        started_ms: a.started,
        model_id: meta.and_then(|m| text(m, "model_id")),
        claude_version: meta.and_then(|m| text(m, "claude_version")),
        argv_sha256: &sha256_hex(encode(&argv).as_bytes()),
        attempts: &attempts(meta, &a.outcome, a.duration_ms),
        outcome: &a.outcome,
    };
    let mut record = match interpret::run_record(&input, &p.built) {
        Value::Object(m) => m,
        _ => BTreeMap::new(),
    };
    record.remove("request");
    record.insert("base_key".into(), s(base_key));
    record
}

/// Stores the outcome of a paid call; if that fails, its run record alone (known limit).
async fn keep<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    t: &Target,
    p: Prepared,
    run: &str,
    a: &Answered,
) -> Result<Output, ActionError> {
    let record = Value::Object(final_record(&p, a, &t.stored.base_key));
    let kept = store(view, data, t, p, (run, &record), &a.outcome).await;
    if kept.is_err() {
        // The first error is the one told.
        let _ = view.apply(&[run_write(run, &record)]).await;
    }
    kept
}

/// Composes, stores and, if the interpreted report is still current, moves `current` (S7).
async fn store<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    t: &Target,
    p: Prepared,
    (run, record): (&str, &Value),
    outcome: &Outcome,
) -> Result<Output, ActionError> {
    let cost = field(record, "cost")
        .cloned()
        .unwrap_or_else(|| s("unknown"));
    let _lock = diff_current::lock(data, REPORT_LOCK)?;
    let still = diff_current::current(view, &t.key)
        .await?
        .is_some_and(|n| n.report == t.id);
    let taken = diff_current::used_ids(view, &t.key).await?;
    let inputs = p.analysis.inputs();
    let composed = match outcome {
        Outcome::Ok(answer) => Ok(compose::compose(&inputs, answer, &p.built, &taken)),
        Outcome::Failed { offline: true, .. } => Err("offline"),
        Outcome::Failed { id, .. } => Err(id.as_str()),
    };
    let kinds = p.built.kinds.keys().map(|k| s(k)).collect();
    let by = Run {
        id: run,
        outcome: composed,
    };
    let mut report = compose::report(&inputs, &p.analysis.pr, p.carry, Some(by));
    if let Some(Value::Object(m)) = &mut report.interpretation {
        m.insert("trigger".into(), s("explicit"));
        m.insert("sent".into(), Value::List(kinds));
        m.insert("cost".into(), cost);
    }
    let stored = Stored::new(&inputs, &p.analysis.pr, report, Some(t.id.clone()));
    let moved: &[&str] = if still { &["report", "decided"] } else { &[] };
    let mut all = diff_current::writes(&t.key, &stored, moved);
    all.push(run_write(run, record));
    view.apply(&all).await.map_err(map_apply)?;
    Ok(object([
        ("id", s(&stored.id())),
        ("report", stored.report.to_value()),
        ("current", Value::Bool(still)),
    ]))
}

/// `diff.interpret` (I1 to I9).
pub(super) async fn interpret<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let ai = ctx.ai.ok_or(AiError::NotConfigured)?;
    let key = text(input, "pr")
        .and_then(diff_current::pr_key)
        .ok_or_else(|| refusal("pr_input_invalid", "pr must be <owner>/<repo>#<n>"))?;
    let data = PathBuf::from(text(input, "data_dir").ok_or_else(not_current)?);
    let one = diff_current::lock_file(&data, "diff-interpret.lock")?;
    one.try_lock().map_err(|e| match e {
        TryLockError::WouldBlock => {
            refusal("interpret_running", "another interpretation is running")
        }
        TryLockError::Error(e) => diff_current::lock_failed(e),
    })?;
    let view = &ctx.store;
    let t = target(view, input, key).await?;
    if !flag(input, "again") {
        not_paid_yet(view, &t).await?;
    }
    let p = prepare(view, &t).await?;
    // An unreadable record stops the run before it is paid.
    diff_current::used_ids(view, &t.key).await?;

    let started = i64::try_from(ctx.clock.now()).unwrap_or(i64::MAX);
    let run = interpret::run_id(&p.built.sha256, started);
    prune(view, &data, started).await?;
    start(view, &data, &p, &t.stored.base_key, (&run, started)).await?;
    let began = Instant::now();
    let res = ai.complete(&p.built.request, TIMEOUT_MS).await;
    if let Some(failure) = unsent(&res) {
        discard(view, &data, &run).await?;
        return Err(interpret::failure_error(failure, None));
    }
    let answered = Answered {
        outcome: interpret::outcome(&res, &p.built.request),
        res,
        started,
        duration_ms: i64::try_from(began.elapsed().as_millis()).unwrap_or(i64::MAX),
    };
    keep(view, &data, &t, p, &run, &answered).await
}

const ALLOW: &str = "allow_cycle_docs";

/// `diff.policy.set` (P1).
pub(super) async fn set_policy<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let repo = text(input, "repo")
        .filter(|r| pr_locator(&format!("{r}#1")).is_some())
        .ok_or_else(|| refusal("policy_input_invalid", "repo must be <owner>/<repo>"))?
        .to_ascii_lowercase();
    let on = flag(input, ALLOW);
    let change = Change::field(ALLOW, on.to_string().as_bytes());
    ctx.store
        .apply(&[(POLICY.into(), repo.clone(), change)])
        .await
        .map_err(map_apply)?;
    Ok(object([("repo", s(&repo)), (ALLOW, Value::Bool(on))]))
}

/// `diff.interpretation.purge` (P2): the file goes, the record stays.
pub(super) async fn purge<S: Store>(
    input: &Value,
    _ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let not_found = || refusal("interpret_not_found", "no request is kept for this run");
    let run = text(input, "run")
        .filter(|r| r.len() == 64 && r.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        .ok_or_else(not_found)?;
    let file = request_file(
        Path::new(text(input, "data_dir").ok_or_else(not_found)?),
        run,
    );
    if !file.is_file() {
        return Err(not_found());
    }
    std::fs::remove_file(&file).map_err(file_failed)?;
    Ok(object([("run", s(run))]))
}
