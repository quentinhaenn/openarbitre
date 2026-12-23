//! The one merge verdict on the real paths (ST-223 RG-19 to RG-23, `.ctdd/stories/ST-223/04b_remaining.md`
//! "Merge"): the facts, read over the store and the pull request as the forge gives it now. The rules
//! are `anvil_diff::merge`; what cannot be read is a refusal, never a pass.

use anvil_agents::gesture::parse_object;
use anvil_core::{
    ActionError, Author, Clock, Context, ForgeObject, ForgeState, ModuleStore, Output, Store,
    Value, decode, enabled_from, state_record,
};
use anvil_diff::merge::{self, Bound, Cycle, Level, Override, Read, Reviewed, Row};
use anvil_diff::request::{self, Target};
use anvil_diff::verdict as old_review;
use anvil_diff::zones::{Zone, zone_of};
use anvil_diff::{analyzers, comparison, stored};
use anvil_prs::{PullForge, Token};
use anvil_sqlite::SqliteStore;

use super::{
    Analysis, Facts, OVERRIDE, diff_current, head_of, load, locked, need, no, outstanding, pr_of,
    record, s, texts,
};
use crate::clock::SystemClock;
use crate::modules::foundation::{object, text};
use crate::modules::pulls::GhPulls;
use crate::modules::{agents, envforge};
use crate::store::{block_on, map_apply, map_store, wait};

/// Inputs of `prs.merge` only this check writes: no caller can send them, the schema has none.
pub(crate) const BASE_OID: &str = "judged_base_oid";
pub(crate) const BODY_HASH: &str = "judged_body_hash";

/// Longest a read of the forge may take.
const READ_MS: u64 = 5_000;

/// What the forge says of the pull request now.
#[derive(Debug, Clone)]
pub(crate) struct Live {
    pub head: String,
    pub base_ref: String,
    pub base_oid: String,
    pub body_hash: String,
    /// The head branch, empty for a fork.
    pub branch: String,
}

/// The verdict on one pull request.
pub(crate) struct Judged {
    /// The rows before any override.
    pub raw: Vec<Row>,
    pub rows: Vec<Row>,
    /// The current report, when there is one.
    pub report: Option<String>,
    pub version: i64,
    /// The overrides that lifted a refusal.
    pub used: Vec<Override>,
}

impl Judged {
    pub(crate) fn merges(&self) -> bool {
        merge::merges(&self.rows)
    }

    /// `merge_refused` with `{pr, rows}`.
    pub(crate) fn refusal(&self, pr: &str) -> ActionError {
        let refused = self.rows.iter().filter(|r| r.state() == Level::Refused);
        let said: Vec<String> = refused
            .flat_map(|r| r.reasons.iter().filter(|x| x.level == Level::Refused))
            .map(|r| r.text.clone())
            .collect();
        let message = format!("Not merged: {}", said.join(" "));
        let data = object([("pr", s(pr)), ("rows", rows_value(&self.rows))]);
        ActionError::refusal("merge_refused", message).with_data(data)
    }
}

fn level_word(l: Level) -> &'static str {
    match l {
        Level::Ok => "ok",
        Level::Warning => "warning",
        Level::Refused => "refused",
    }
}

pub(crate) fn rows_value(rows: &[Row]) -> Value {
    let reason = |r: &merge::Reason| {
        object([
            ("code", s(&r.code)),
            ("text", s(&r.text)),
            ("override_allowed", Value::Bool(r.override_allowed)),
        ])
    };
    let row = |r: &Row| {
        object([
            ("dimension", s(r.dimension)),
            ("state", s(level_word(r.state()))),
            (
                "reasons",
                Value::List(r.reasons.iter().map(reason).collect()),
            ),
        ])
    };
    Value::List(rows.iter().map(row).collect())
}

fn short(sha: &str) -> &str {
    sha.get(..8).unwrap_or(sha)
}

// ---- the facts

/// Why the report is not the one to merge, in words; `Err` when it cannot be told.
fn outdated(
    f: &Facts,
    live: &Read<Live>,
    asked: Option<&str>,
    a: Option<&Result<Analysis, String>>,
) -> Read<Vec<String>> {
    let Some((_, st)) = &f.current else {
        return Ok(vec!["There is no report of this pull request.".into()]);
    };
    let live = live.as_ref().map_err(Clone::clone)?;
    let known = [&live.head, &live.base_ref, &live.base_oid, &live.body_hash];
    if known.iter().any(|x| x.is_empty()) {
        return Err("the forge did not give the head, the base and the description".into());
    }
    let r = &st.report;
    let mut why = Vec::new();
    if let Some(h) = asked.filter(|h| *h != live.head) {
        let now = short(&live.head);
        why.push(format!(
            "The pull request is at {now}, not at {}.",
            short(h)
        ));
    }
    if r.head != live.head {
        let (was, now) = (short(&r.head), short(&live.head));
        why.push(format!(
            "The report is of {was}; the pull request is at {now}."
        ));
    }
    if stored::branch(&r.base.requested_ref) != live.base_ref {
        why.push(format!(
            "The pull request now merges into {}.",
            live.base_ref
        ));
    }
    if r.base.requested_oid != live.base_oid {
        why.push("The base branch moved since the report.".into());
    }
    match st.body.as_deref() {
        Some(b) if b == live.body_hash => {}
        Some(_) => why.push("The description changed since the report.".into()),
        None => why.push("The report does not say which description it was made for.".into()),
    }
    if let Some(a) = a {
        let a = a.as_ref().map_err(Clone::clone)?;
        if stored::base_key(&a.inputs(), &a.pr) != st.base_key {
            why.push("The base or the declared sources changed since the report.".into());
        }
        let all = analyzers::all();
        let refs: Vec<&dyn comparison::Analyzer> = all.iter().map(|x| x.as_ref()).collect();
        let versions = comparison::Versions::of(&refs);
        if comparison::key(&versions, &r.base.requested_oid, &r.head) != r.comparison {
            why.push("The analyzers changed since the report.".into());
        }
    }
    Ok(why)
}

fn analysis(f: &Facts) -> Read<merge::Analysis> {
    let Some((_, st)) = &f.current else {
        return Err("there is no report".into());
    };
    let why = || {
        st.report
            .reason
            .clone()
            .unwrap_or_else(|| "no reason given".into())
    };
    match st.report.status.as_str() {
        "complete" => Ok(merge::Analysis::Complete),
        "partial" => Ok(merge::Analysis::Partial(why())),
        "unavailable" => Ok(merge::Analysis::Unavailable(why())),
        other => Err(format!("the report has the status {other}")),
    }
}

/// The decisions with their state, and the questions on lines still waiting.
fn review(f: &Facts) -> Read<(Vec<Reviewed>, usize)> {
    if let Some(why) = &f.unreadable {
        return Err(why.clone());
    }
    let Some(now) = f.now() else {
        return Err("there is no report".into());
    };
    let reviewed = |d: &anvil_diff::model::Decision| {
        let (_, state) = now.decisions.get(&d.id)?;
        Some(Reviewed {
            id: d.id.clone(),
            importance: d.importance.clone(),
            state: *state,
        })
    };
    let decisions = f.live().iter().filter_map(reviewed).collect();
    let open = request::open(&f.requests, &f.answers, |t| f.applies(t));
    let on_lines = open
        .iter()
        .filter(|r| matches!(r.target, Target::Lines { .. }));
    Ok((decisions, on_lines.count()))
}

/// Lines and facts nobody explains: in a `Full` zone, then elsewhere. A zones file makes `Full` what
/// it does not cover; without one no zone is known.
fn residuals(f: &Facts, a: Option<&Result<Analysis, String>>) -> Read<(u32, u32)> {
    let Some((_, st)) = &f.current else {
        return Err("there is no report".into());
    };
    // an unavailable report has no analysis: its rows say so
    let Some(a) = a else {
        return Ok((0, 0));
    };
    let i = a.as_ref().map_err(Clone::clone)?.inputs();
    let mut count = (0u32, 0u32);
    let mut add = |path: &str, n: usize| {
        let n = u32::try_from(n).unwrap_or(u32::MAX);
        if i.zones.declared() && zone_of(path, i.zones) == Zone::Full {
            count.0 = count.0.saturating_add(n);
        } else {
            count.1 = count.1.saturating_add(n);
        }
    };
    let cited = &st.report.attributions.fragments;
    for b in i
        .comparison
        .blocks
        .iter()
        .filter(|b| b.mechanical.is_none())
    {
        add(
            &b.path,
            b.fragments
                .iter()
                .filter(|x| !cited.contains_key(&x.id))
                .count(),
        );
    }
    for id in &st.report.unaddressed {
        let first = i.comparison.observations.iter().find(|o| &o.id == id);
        let first = first.and_then(|o| o.fragments.first());
        let block = first.and_then(|g| {
            i.comparison
                .blocks
                .iter()
                .find(|b| b.fragments.iter().any(|x| &x.id == g))
        });
        add(block.map_or("", |b| b.path.as_str()), 1);
    }
    Ok(count)
}

/// The names of the violated, then of the weakened invariants at `head`.
async fn invariants<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
    head: &str,
) -> Read<(Vec<String>, Vec<String>)> {
    let input = object([("pr", s(pr)), ("head", s(head))]);
    let v = super::super::summary(&input, view).await;
    let v = v.map_err(|e| e.message().to_string())?;
    if text(&v, "head") != Some(head) {
        return Err("the summary is of another head".into());
    }
    let Value::Object(m) = &v else {
        return Err("the summary is not readable".into());
    };
    let Some(Value::List(rules)) = m.get("rules") else {
        return Err("the summary has no rules".into());
    };
    let (mut violated, mut weakened) = (Vec::new(), Vec::new());
    for r in rules {
        let name = text(r, "name")
            .unwrap_or_default()
            .replace(['\n', '\r'], " ");
        match text(r, "state") {
            Some("ok") => {}
            Some("violated") => violated.push(name),
            Some("weakened") => weakened.push(name),
            _ => return Err("a rule has a state nobody knows".into()),
        }
    }
    Ok((violated, weakened))
}

/// The cycle of the work item of `locator`, as the agents module holds it, for the pull request at
/// `live`.
fn cycle_fact(store: &SqliteStore, locator: &str, live: &Read<Live>) -> Read<Cycle> {
    let pr = live.as_ref().ok().map(|l| ForgeObject {
        state: ForgeState::Open,
        version: 0,
        head: Some(l.head.clone()),
        base: Some(l.base_ref.clone()),
        passed: false,
    });
    let view = ModuleStore::new(store, "agents", Author::System, &SystemClock);
    let branch = live.as_ref().map_or("", |l| l.branch.as_str());
    let found = block_on(async {
        let by_review = agents::cycle_of(&view, locator, pr.as_ref()).await?;
        if branch.is_empty() {
            return Ok(by_review);
        }
        let projects = crate::call::projects_of("agents", store)?;
        let pr = pr.as_ref();
        agents::cycle_by_branch(&view, &projects, locator, branch, pr, by_review).await
    });
    match found {
        Ok(Ok(None)) => Ok(Cycle::NoWorkItem),
        Ok(Ok(Some(refusals))) => Ok(Cycle::Item {
            refusals,
            checks_absent: true,
        }),
        Ok(Err(e)) | Err(e) => Err(e.message().to_string()),
    }
}

/// `cycle_fact` as an input of `diff.gate` and `diff.override`, which cannot read the agents module;
/// `input` carries what the forge last said.
pub(crate) fn cycle_value(store: &SqliteStore, locator: &str, input: &Value) -> Value {
    match cycle_fact(store, locator, &snapshot(input)) {
        Ok(Cycle::NoWorkItem) => object([("state", s("none"))]),
        Ok(Cycle::Item { refusals, .. }) => {
            let all = Value::List(refusals.iter().map(|r| s(r)).collect());
            object([("state", s("item")), ("refusals", all)])
        }
        Err(why) => object([("state", s("unreadable")), ("why", s(&why))]),
    }
}

fn cycle_input(input: &Value) -> Read<Cycle> {
    let unread = || "the cycle was not read".to_string();
    let Value::Object(m) = input else {
        return Err(unread());
    };
    let Some(c @ Value::Object(c_fields)) = m.get("cycle") else {
        return Err(unread());
    };
    match text(c, "state") {
        Some("none") => Ok(Cycle::NoWorkItem),
        Some("item") => {
            let Some(Value::List(all)) = c_fields.get("refusals") else {
                return Err(unread());
            };
            let refusals = all.iter().filter_map(|x| match x {
                Value::Str(x) => Some(x.clone()),
                _ => None,
            });
            Ok(Cycle::Item {
                refusals: refusals.collect(),
                checks_absent: true,
            })
        }
        Some("unreadable") => Err(text(c, "why").unwrap_or("not readable").to_string()),
        _ => Err(unread()),
    }
}

// ---- the verdict

/// The verdict on `pr` (lower case key) from facts read now; `live` is the forge, `asked` the head
/// the caller means to merge.
pub(crate) async fn judge<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
    (live, asked, cycle): (Read<Live>, Option<&str>, Read<Cycle>),
) -> Result<Judged, ActionError> {
    let f = load(view, pr).await?;
    judge_with(view, &f, pr, (live, asked, cycle)).await
}

async fn judge_with<S: Store>(
    view: &ModuleStore<'_, S>,
    f: &Facts,
    pr: &str,
    (live, asked, cycle): (Read<Live>, Option<&str>, Read<Cycle>),
) -> Result<Judged, ActionError> {
    let current = f.current.as_ref();
    let analysable = current.filter(|c| c.1.report.status != "unavailable");
    let a = match analysable {
        Some((id, st)) => {
            let made = diff_current::analysis_of(view, id, st).await;
            Some(made.map_err(|e| e.message().to_string()))
        }
        None => None,
    };
    let head = asked.map(String::from);
    let head = head.or_else(|| live.as_ref().ok().map(|l| l.head.clone()));
    let invariants = match head {
        Some(h) => invariants(view, pr, &h).await,
        None => Err("the head is not known".into()),
    };
    let parts = merge::Facts {
        cycle,
        outdated: outdated(f, &live, asked, a.as_ref()),
        rejections: outstanding(f),
        invariants,
        laws: Ok(vec![]),
        tests: Ok(vec![]),
        analysis: analysis(f),
        review: review(f),
        residuals: residuals(f, a.as_ref()),
    };
    let raw = merge::merge_verdict(&parts);
    let mut rows = raw.clone();
    let mut used = Vec::new();
    if let Some((id, st)) = current {
        let now = Bound {
            head: st.report.head.clone(),
            report: id.clone(),
            version: f.version,
        };
        let refused = |rows: &[Row]| {
            let all = rows.iter().flat_map(|r| &r.reasons);
            all.filter(|r| r.level == Level::Refused).count()
        };
        for (_, o) in f.overrides.iter().filter(|(_, o)| o.bound == now) {
            let before = refused(&rows);
            rows = merge::lift(rows, Some(o), &now);
            if refused(&rows) < before {
                used.push(o.clone());
            }
        }
    }
    Ok(Judged {
        raw,
        rows,
        report: current.map(|c| c.0.clone()),
        version: f.version,
        used,
    })
}

fn snapshot(input: &Value) -> Read<Live> {
    let get = |k: &str| diff_current::forge(input, k).map(String::from);
    let missing = || "the last list does not hold this pull request".to_string();
    Ok(Live {
        head: get("head").ok_or_else(missing)?,
        base_ref: get("base_ref").ok_or_else(missing)?,
        base_oid: get("base_oid").ok_or_else(missing)?,
        body_hash: get("body_hash").unwrap_or_default(),
        branch: get("branch").unwrap_or_default(),
    })
}

/// `diff.gate`: the verdict on the last list of the forge.
pub(crate) async fn gate<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let pr = pr_of(text(input, "pr"))?;
    let head = head_of(input)?;
    let facts = (snapshot(input), Some(head), cycle_input(input));
    let j = judge(&ctx.store, &pr, facts).await?;
    let mut out = vec![
        ("enforced", Value::Bool(true)),
        ("merges", Value::Bool(j.merges())),
        ("review_version", Value::Int(j.version)),
        ("head", s(head)),
        ("rows", rows_value(&j.rows)),
    ];
    out.extend(j.report.as_deref().map(|r| ("report", s(r))));
    Ok(object(out))
}

/// `diff.override`: lifts the refusals it names, for the report and the version on screen.
pub(crate) async fn overriding<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let pr = pr_of(text(input, "pr"))?;
    let head = head_of(input)?;
    let (report, reason) = (
        need(input, "report")?,
        text(input, "reason").unwrap_or_default(),
    );
    let Value::Object(m) = input else {
        return Err(no("review_input_invalid"));
    };
    let Some(Value::Int(version)) = m.get("review_version") else {
        return Err(no("review_input_invalid"));
    };
    let Some(Value::List(named)) = m.get("codes") else {
        return Err(no("review_input_invalid"));
    };
    let codes: Vec<String> = named
        .iter()
        .filter_map(|c| match c {
            Value::Str(c) => Some(c.clone()),
            _ => None,
        })
        .collect();
    if codes.len() != named.len() {
        return Err(no("review_input_invalid"));
    }
    let view = &ctx.store;
    let (_lock, f) = locked(view, &diff_current::data_dir(input)?, &pr).await?;
    let held = f.current.as_ref();
    let seen = held.is_some_and(|c| c.0 == report && c.1.report.head == head);
    if !seen || f.version != *version {
        return Err(no("report_not_current"));
    }
    if !old_review::valid_reason(reason) {
        return Err(no("review_reason_invalid"));
    }
    let facts = (snapshot(input), Some(head), cycle_input(input));
    let j = judge_with(view, &f, &pr, facts).await?;
    if !merge::override_allowed(&j.raw, &codes) {
        return Err(no("override_not_allowed"));
    }
    let at = f.at(ctx.clock.now());
    let body = object([
        ("head", s(head)),
        ("report", s(report)),
        ("version", Value::Int(*version)),
        ("codes", texts(&codes)),
        ("reason", s(reason)),
        ("at", Value::Int(at)),
    ]);
    let write = record(OVERRIDE, format!("{pr}/{at}"), body);
    view.apply(&[write]).await.map_err(map_apply)?;
    Ok(object([
        ("codes", texts(&codes)),
        ("review_version", Value::Int(f.version)),
    ]))
}

// ---- where it applies

/// The pull request as the forge gives it now, read as the account of `env`.
fn live(store: &SqliteStore, env: Option<&str>, locator: &str) -> Read<Live> {
    if crate::sandbox::is_sandbox(store.path()) {
        return Err("a sandbox store cannot reach the outside".into());
    }
    let env = env.ok_or("no GitHub account is set for this repository")?;
    let token = envforge::gh_token(store, env, READ_MS);
    let token = token.ok_or_else(|| format!("no GitHub account is set for {env}"))?;
    let pr = GhPulls::new(READ_MS, READ_MS).get(&Token::new(&token), locator);
    let pr = pr.map_err(|e| format!("the pull request cannot be read ({e:?})"))?;
    Ok(Live {
        head: pr.head,
        base_ref: pr.base,
        base_oid: pr.base_oid,
        body_hash: pr.body_hash,
        branch: if pr.cross_repo {
            String::new()
        } else {
            pr.head_ref
        },
    })
}

/// RG-23: the verdict is read through the module `diff`.
fn diff_on(store: &SqliteStore) -> Result<(), ActionError> {
    let record = state_record(wait(store.device())?);
    let st = wait(store.state(&record))?;
    if enabled_from(st.as_ref(), &["diff"]).contains("diff") {
        return Ok(());
    }
    Err(ActionError::refusal(
        "diff_module_off",
        "The module diff is off, so nothing merges through Anvil: turn it on \
         (`anvil module enable --module diff`, or in Settings), then merge again.",
    ))
}

fn trailers(message: &str, used: &[Override]) -> String {
    let one = |o: &Override| {
        format!(
            "Review-Override: {} (lifted: {})",
            o.reason,
            o.codes.join(", ")
        )
    };
    let block: Vec<String> = used.iter().map(one).collect();
    let block = block.join("\n");
    if message.trim().is_empty() {
        block
    } else {
        format!("{}\n\n{block}", message.trim_end())
    }
}

/// `prs.merge`: the verdict on the pull request as the forge gives it now, for the report and the
/// version the pilot saw (RG-22). The input, with the overrides in the commit message.
fn merging(input: Value, store: &SqliteStore, clock: &dyn Clock) -> Result<Value, ActionError> {
    let t = |k: &str| text(&input, k).unwrap_or_default();
    let (env, locator) = (t("environment"), t("locator"));
    let Some(pr) = diff_current::pr_key(locator) else {
        return Err(ActionError::refusal(
            "pr_input_invalid",
            "the locator is owner/repo#n",
        ));
    };
    diff_on(store)?;
    let head = Some(t("head")).filter(|h| super::head_ok(h));
    let view = ModuleStore::new(store, "diff", Author::System, clock);
    let now = live(store, Some(env), locator);
    let cycle = cycle_fact(store, locator, &now);
    let facts = (now.clone(), head, cycle);
    let j = block_on(judge(&view, &pr, facts))??;
    let version = match &input {
        Value::Object(m) => m.get("review_version"),
        _ => None,
    };
    let seen = j.report.as_deref() == Some(t("report")) && version == Some(&Value::Int(j.version));
    if j.report.is_some() && !seen {
        return Err(no("report_not_current"));
    }
    if !j.merges() {
        return Err(j.refusal(locator));
    }
    let message = t("message").to_string();
    let Value::Object(mut m) = input else {
        return Ok(input);
    };
    // what the merge's own read of the forge must still say (RG-22)
    if let Ok(l) = now {
        m.insert(BASE_OID.into(), Value::Str(l.base_oid));
        m.insert(BODY_HASH.into(), Value::Str(l.body_hash));
    }
    if !j.used.is_empty() {
        m.insert("message".into(), Value::Str(trailers(&message, &j.used)));
    }
    Ok(Value::Object(m))
}

/// The pull requests of a merge or production gesture, each judged; the overrides that lifted a
/// refusal. A gesture that merges nothing is not judged.
pub(crate) fn gesture(
    id: &str,
    store: &SqliteStore,
    clock: &dyn Clock,
) -> Result<Vec<Override>, ActionError> {
    // a sandbox store runs no gesture: the launch refuses it (`gesture_exec_unavailable`)
    if crate::sandbox::is_sandbox(store.path()) {
        return Ok(vec![]);
    }
    let view = ModuleStore::new(store, "agents", Author::System, clock);
    let st = block_on(view.state("gesture", id))?.map_err(map_store)?;
    let Some(st) = super::super::present(st) else {
        return Ok(vec![]);
    };
    let t = |k: &str| st.text(k).unwrap_or_default();
    if !matches!(t("scope").as_str(), "merge" | "production") {
        return Ok(vec![]);
    }
    let objects = match decode(&t("objects")) {
        Some(Value::List(all)) => all,
        _ => vec![],
    };
    let reviews: Vec<String> = objects
        .iter()
        .filter_map(|o| match o {
            Value::Str(o) => parse_object(o),
            _ => None,
        })
        .filter(|o| o.kind == "code_review")
        .map(|o| o.locator)
        .collect();
    if reviews.is_empty() {
        return Ok(vec![]);
    }
    diff_on(store)?;
    let projects = block_on(anvil_memory::ops::projects(store))?;
    let projects =
        projects.map_err(|e| ActionError::tool_error("storage_unavailable", format!("{e:?}")))?;
    let env = envforge::environment_of(&t("repo"), &projects);
    let diff = ModuleStore::new(store, "diff", Author::System, clock);
    let mut used = Vec::new();
    for locator in reviews {
        let unread = || {
            let why = format!("{locator} is not a pull request Anvil can judge");
            ActionError::tool_error("merge_verdict_unreadable", why)
        };
        let pr = diff_current::pr_key(&locator).ok_or_else(unread)?;
        let now = live(store, env, &locator);
        let cycle = cycle_fact(store, &locator, &now);
        let facts = (now, None, cycle);
        let j = block_on(judge(&diff, &pr, facts))??;
        if !j.merges() {
            return Err(j.refusal(&locator));
        }
        used.extend(j.used);
    }
    Ok(used)
}

/// The check `call::execute` makes before `prs.merge` and `agents.gesture.grant`; the input to run.
pub(crate) fn guard(
    name: &str,
    input: Value,
    store: &SqliteStore,
    clock: &dyn Clock,
) -> Result<Value, ActionError> {
    match name {
        "prs.merge" => merging(input, store, clock),
        "agents.gesture.grant" => {
            let id = text(&input, "id").unwrap_or_default().to_string();
            gesture(&id, store, clock).map(|_| input)
        }
        _ => Ok(input),
    }
}
