//! `agents.reconcile` (ST-216 RG-216-7 to 13): gathers the facts, plans with
//! `anvil_agents::reconcile::plan_reconcile`, executes each action under the launch lock.
//! Specs: `.ctdd/stories/ST-216/`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use anvil_agents::adapters::claude_code::tool_name;
use anvil_agents::exec::Probe;
use anvil_agents::lease;
use anvil_agents::machine::{Launch, owed_launch};
use anvil_agents::orphan;
use anvil_agents::reconcile::{
    Action, Caller, Class, Facts, ItemFacts, MAX_TRIES, SessionRow, class_of, decision_check, owed,
    plan_reconcile,
};
use anvil_agents::refusal::{
    CONFIRMATION_REQUIRED, LAUNCH_EXISTS, LEGACY_UNSCOPED, NOT_PILOT_ACTION, OBSERVATION_AVAILABLE,
    PHASE_CHANGED, SESSION_LOST, SESSION_NOT_LOST,
};
use anvil_agents::session::{EndedAs, Lifecycle, T_READ_SECS, session_fenced, state_now};
use anvil_core::ActionDescriptor;

use super::chantier::{HAS_SESSION, close_item, load, story_of};
use super::session::{
    CAT as SESSION, Rec, lock, observed_since, read_at, recs, refuse, settings, write_read_at,
};
use super::*;
use crate::modules::review_port::StoreReviews;

pub const RECONCILE: &str = "agents.reconcile";
pub const DECLARE_ENDED: &str = "agents.session.declare-ended";
pub const DECLARE_LOST: &str = "agents.session.declare-lost";

fn rows(fields: &[&str]) -> Schema {
    Schema::Object(
        fields
            .iter()
            .map(|&n| match n {
                "attempt" => prop(
                    n,
                    "Attempt number.",
                    true,
                    Schema::Integer {
                        minimum: Some(1),
                        maximum: None,
                    },
                ),
                _ => word(n, "Report row field.", true),
            })
            .collect(),
    )
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let out = |n: &str, d: &str, s: Schema| prop(n, d, true, list(s));
    let declare = ActionDescriptor {
        pilot_only: true,
        ..mutating(action(
            DECLARE_ENDED,
            "Ends a lost session the pilot has confirmed gone; stops it when the tool still lists it.",
            vec![
                word("id", "Session id.", true),
                prop("confirm", "Must be true.", true, Schema::Boolean),
            ],
            vec![
                word("id", "Session id.", true),
                word("lifecycle", "ended.", true),
                word("ended_as", "stopped or not_found.", true),
                prop(
                    "stopped",
                    "The tool was told to stop it.",
                    true,
                    Schema::Boolean,
                ),
                word(
                    "found",
                    "yes, no or unknown (the list was unreadable).",
                    true,
                ),
                word(
                    "reconcile",
                    "due when an owed launch waits, else none.",
                    true,
                ),
            ],
        ))
    };
    let lost = ActionDescriptor {
        pilot_only: true,
        ..mutating(action(
            DECLARE_LOST,
            "Declares a running session lost when the tool list was unreadable for over five minutes.",
            vec![
                word("id", "Session id.", true),
                prop("confirm", "Must be true.", true, Schema::Boolean),
            ],
            vec![
                word("id", "Session id.", true),
                word("lifecycle", "lost.", true),
                prop("since", "When it was declared (ms).", true, int()),
            ],
        ))
    };
    vec![
        declare,
        lost,
        mutating(action(
            RECONCILE,
            "Retries owed launches, marks dead launches lost, adopts found sessions; reports, never repairs.",
            vec![
                word("chantier", "Only this work item.", false),
                super::scope::project_input(),
            ],
            vec![
                out(
                    "launched",
                    "Sessions started.",
                    rows(&["chantier", "session", "attempt"]),
                ),
                out(
                    "refused",
                    "Launches refused.",
                    rows(&["chantier", "attempt", "id", "class"]),
                ),
                out(
                    "skipped",
                    "Owed launches not tried: backoff, terminal, tries_exhausted, blocked_by_session, machine_full or legacy_unscoped.",
                    rows(&["chantier", "why"]),
                ),
                out("lost", "Sessions marked lost.", string(None)),
                out("adopted", "Sessions found by name.", string(None)),
                out("stopped", "Fenced idle sessions stopped.", string(None)),
                out(
                    "warnings",
                    "Decision warnings.",
                    rows(&["chantier", "id", "message"]),
                ),
                out(
                    "merged_outside",
                    "Work items whose review merged outside.",
                    string(None),
                ),
                out(
                    "orphans",
                    "Processes of ended sessions: stopped orphans and report-only processes.",
                    rows(&["session", "pid", "verdict", "outcome"]),
                ),
                prop(
                    "freed",
                    "Build folders given back at the tick: the copy and the bytes (RG-254-24).",
                    true,
                    list(Schema::Object(vec![
                        word("copy", "The copy whose target folder was deleted.", true),
                        prop("bytes", "Bytes freed.", true, int()),
                    ])),
                ),
                prop(
                    "observation",
                    "Whether the tool is observed, since when (ms).",
                    true,
                    Schema::Object(vec![
                        prop("available", "Observed now.", true, Schema::Boolean),
                        prop(
                            "since",
                            "Last good read (ms), absent when available.",
                            false,
                            int(),
                        ),
                    ]),
                ),
            ],
        )),
    ]
}

/// The facts of one run, and what the executor needs per work item: name, repo, owed launch.
struct Gathered {
    facts: Facts,
    items: BTreeMap<String, (String, String, Option<Launch>)>,
    /// Unscoped items that owe a launch and stay read-only (RG-134-4).
    unscoped: Vec<String>,
    /// Items whose budget is spent; no launch is planned, reported in skipped (RG-253-5).
    budget_spent: Vec<String>,
    /// Items the machine has no room for; no launch is planned, reported in skipped with why
    /// machine_full (RG-254-21).
    machine_full: Vec<String>,
    /// Last good read of the tool when older than `D_OBSERVE_SECS` (RG-216-17).
    since: Option<u64>,
    /// Whether a work item is live (`live().is_ok()`) (RG-254-7).
    live_item: bool,
}

#[derive(Default)]
struct Report {
    launched: Vec<Value>,
    refused: Vec<Value>,
    skipped: Vec<Value>,
    lost: Vec<String>,
    adopted: Vec<String>,
    stopped: Vec<String>,
    warnings: Vec<Value>,
    merged_outside: Vec<String>,
}

fn strs(v: &[String]) -> Value {
    Value::List(v.iter().cloned().map(Value::Str).collect())
}

fn text(v: &str) -> Value {
    Value::Str(v.into())
}

pub(super) fn warning_message(id: &str) -> &'static str {
    match id {
        "decision_missing" => "the phase waits for the pilot and no decision item is open",
        _ => "a decision item is open while the phase does not wait for the pilot",
    }
}

impl<R: anvil_core::Repo> Agents<R> {
    /// ST-254 RG-254-7: whether the tick is quiet — nothing to deliver and nothing to sweep.
    /// Reads only the already-open `ctx.store`; the quiet case opens the store zero times.
    /// Quiet means: no live work item, no running session, no armed resuming session, no
    /// pending push.
    async fn is_quiet<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gathered,
    ) -> Result<bool, ActionError> {
        if g.live_item {
            return Ok(false);
        }
        let now = ctx.clock.now();
        let all = recs(&ctx.store).await?;
        for r in &all {
            // a running session keeps the tick working
            if r.lifecycle().live() {
                return Ok(false);
            }
            // an armed resuming session keeps the tick working
            if let Some(at) = r.resuming
                && now.saturating_sub(at) < 300_000
            {
                return Ok(false);
            }
        }
        // a pending push keeps the tick working
        for (_, st) in ctx.store.records("push").await.map_err(map_store)? {
            if st.text("state").as_deref() == Some("pending") {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// One run: a session caller is refused `not_pilot_action`; `Author::System` is the system
    /// caller, any other the pilot (SD-4). Test seam `planned`: after the plan, before the first
    /// action. At most one `Launch` that reaches the tool per run (RG-216-8, D-2).
    pub(super) async fn reconcile<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        if ctx.principal.session().is_some() {
            let why = "only the pilot or the system takes this action";
            return Err(Refusal::new(NOT_PILOT_ACTION, "caller", why).to_action_error());
        }
        let data = self.data()?;
        // ST-254 RG-254-6: one open store is shared by the review reads of the whole run —
        // the launch message and deliver_questions read through it, so the integrity check
        // runs once per run, not once per read. Without a selected store (a dev run refuses
        // the default) there is no sharing and each read opens its own, as before.
        let run_reviews = super::exec::store_path().ok().map(StoreReviews::at);
        // the leases are held to the end of the run (RG-216-13)
        let mut guards = Vec::new();
        let g = self.gather(input, ctx, &data, &mut guards).await?;
        let plan = plan_reconcile(&g.facts);
        self.seam("planned");
        let mut rep = Report::default();
        let mut slot = true;
        for a in &plan {
            match a {
                Action::MarkLost { session, why } => {
                    if self.mark_lost(ctx, &data, session, why).await? {
                        rep.lost.push(session.clone());
                    }
                }
                Action::UndoReserved { session } => self.undo_reserved(ctx, &data, session).await?,
                Action::Adopt { session, tool_ref } => {
                    if self.adopt_by_name(ctx, &data, session, tool_ref).await? {
                        rep.adopted.push(session.clone());
                    }
                }
                Action::Launch { chantier, attempt } if slot => {
                    let (name, repo, launch) = &g.items[chantier];
                    let Some(l) = launch.as_ref().filter(|l| l.attempt == *attempt) else {
                        continue;
                    };
                    slot = !self
                        .launch_owed(ctx, name, repo, l, &mut rep, run_reviews.as_ref())
                        .await?;
                }
                Action::Warn { chantier, id } => rep.warnings.push(object([
                    ("chantier", text(&g.items[chantier].0)),
                    ("id", text(id)),
                    ("message", text(warning_message(id))),
                ])),
                Action::StopFenced { session } => {
                    let done = self.stop_fenced(ctx, &data, session).await?;
                    rep.stopped.extend(done.then(|| session.clone()));
                }
                Action::MergedOutside { chantier } => {
                    rep.merged_outside.push(g.items[chantier].0.clone());
                }
                // a second Launch: the slot is spent
                _ => {}
            }
        }
        // RG-252-8: the runs that ended without handing over, after the plan and before the
        // report, outside any lock this run holds (the pushes take their own).
        self.continue_ended(ctx).await?;
        // ST-254 RG-254-7: a quiet tick does no work beyond noticing it. Quiet means: no
        // live work item, no running session, no armed resuming session, no pending push.
        // All of these are read from the already-open `ctx.store`, so the quiet case opens
        // the store zero times.
        if !self.is_quiet(ctx, &g).await? {
            self.deliver_questions(ctx, run_reviews.as_ref()).await?;
        }
        let planned: BTreeSet<&str> = plan
            .iter()
            .filter_map(|a| match a {
                Action::Launch { chantier, .. } => Some(chantier.as_str()),
                _ => None,
            })
            .collect();
        for i in g.facts.items.iter().filter(|i| i.owed.is_some()) {
            if !planned.contains(i.key.as_str()) {
                let why = match &i.refused {
                    Some(r) if class_of(&r.id) == Class::Terminal => "terminal",
                    Some(r) if r.tries >= MAX_TRIES => "tries_exhausted",
                    _ => "backoff",
                };
                let row = [("chantier", text(&i.name)), ("why", text(why))];
                rep.skipped.push(object(row));
            }
        }
        for name in &g.budget_spent {
            let row = [("chantier", text(name)), ("why", text("budget_spent"))];
            rep.skipped.push(object(row));
        }
        for name in &g.machine_full {
            let row = [("chantier", text(name)), ("why", text("machine_full"))];
            rep.skipped.push(object(row));
        }
        for name in &g.unscoped {
            let row = [("chantier", text(name)), ("why", text(LEGACY_UNSCOPED))];
            rep.skipped.push(object(row));
        }
        // ST-254 RG-254-4/5: the orphan sweep of the ended sessions, before the report
        let all = recs(&ctx.store).await?;
        let orphans = sweep_orphans(&data, &all);
        // ST-254 RG-254-24: the build folders given back, beside the orphan sweep.
        let freed = self.sweep_targets(ctx, &data, &all).await?;
        let seen = [("available", Value::Bool(g.since.is_none()))];
        let since = g.since.map(|t| ("since", Value::Int(t as i64)));
        Ok(object([
            ("launched", Value::List(rep.launched)),
            ("refused", Value::List(rep.refused)),
            ("skipped", Value::List(rep.skipped)),
            ("lost", strs(&rep.lost)),
            ("adopted", strs(&rep.adopted)),
            ("stopped", strs(&rep.stopped)),
            ("warnings", Value::List(rep.warnings)),
            ("merged_outside", strs(&rep.merged_outside)),
            ("orphans", Value::List(orphans)),
            ("freed", Value::List(freed)),
            ("observation", object(seen.into_iter().chain(since))),
        ]))
    }

    /// Steps 1 to 3 of RG-216-8: the list read (only when a record needs it), the leases of the
    /// `Reserved` records (kept in `guards`), the facts.
    async fn gather<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
        data: &Path,
        guards: &mut Vec<lease::Taken>,
    ) -> Result<Gathered, ActionError> {
        let only = input_text(input, "chantier").unwrap_or_default();
        let project = input_text(input, "project").unwrap_or_default();
        let reg = scope::Registry(ctx.projects);
        let who = scope::caller_project(ctx).await?;
        let now = ctx.clock.now();
        let a_session_ms = settings(&ctx.store).await?.a_session_ms;
        let mut at = read_at(data);
        let all = recs(&ctx.store).await?;
        let caller = match ctx.author {
            anvil_core::Author::System => Caller::System,
            _ => Caller::Pilot,
        };
        let (stored_items, _) = ctx.store.items().await.map_err(map_store)?;
        let adoptable = |r: &Rec| {
            let l = r.lifecycle();
            l == Lifecycle::Lost || (l == Lifecycle::Running && r.tool_ref.is_none())
        };
        let read = all
            .iter()
            .any(adoptable)
            .then(|| self.launcher.read(Duration::from_secs(T_READ_SECS)));
        let seen = read.as_ref().and_then(|r| r.as_ref().ok());
        if seen.is_some() && write_read_at(data, now).is_ok() {
            at = Some(now);
        }
        let since = observed_since(all.iter(), at, now);
        let (mut items, mut info, mut chantiers) = (Vec::new(), BTreeMap::new(), Vec::new());
        let mut unscoped = Vec::new();
        let mut budget_spent_items = Vec::new();
        let mut live_item = false;
        let mut machine_full_items = Vec::new();
        // RG-254-21: the room verdict of the tick, store-wide — no owed launch without room
        // on the machine; the item is reported in skipped with why machine_full and nothing
        // is stored against it, so the next tick plans the launch by itself once there is room.
        let no_room = self.room_verdict(ctx, &all, true).await?.is_some();
        for row in scope::rows(&ctx.store, &reg, scope::Scope::of(&who), "chantier").await? {
            if !only.is_empty() && row.name != only {
                continue;
            }
            if !project.is_empty() && !scope::held_by(&reg, &row, project) {
                continue;
            }
            let Some(st) = load(&ctx.store, &row.key).await? else {
                continue;
            };
            let mine: Vec<&Rec> = all
                .iter()
                .filter(|r| scope::works_for(&reg, r, &row.key, &st.repo))
                .collect();
            let holders: Vec<Option<u32>> = mine.iter().map(|r| r.attempt).collect();
            let any_lost = mine.iter().any(|r| r.lifecycle() == Lifecycle::Lost);
            let story = story_of(&row.name).map(|(id, _)| id);
            // a legacy record is read-only while several projects exist (RG-134-4)
            let frozen = row.project.is_empty() && scope::ProjectOf::count(&reg) > 1;
            let owed = owed(&st.rec, &holders);
            if frozen && owed.is_some() {
                unscoped.push(row.name.clone());
            }
            // a launch goes to the repository's project, which must still be the item's
            let owed = owed.filter(|_| !frozen && !scope::moved(&reg, &row));
            // RG-253-5: no owed launch while the budget is spent; the item is reported
            // in skipped with why budget_spent.
            let budget_spent =
                super::chantier::budget_spent(st.rec.budget, &st.key, &st.repo, &all, &reg);
            if budget_spent && owed.is_some() {
                budget_spent_items.push(row.name.clone());
            }
            if no_room && owed.is_some() {
                machine_full_items.push(row.name.clone());
            }
            let owed = if budget_spent || no_room { None } else { owed };
            let launch = owed.and(owed_launch(&st.rec, &row.name, story.as_deref()));
            let open = !close_item(&stored_items, &st.decision).is_empty();
            items.push(ItemFacts {
                key: row.key.clone(),
                name: row.name.clone(),
                owed,
                // RG-254-23: when the current attempt's launch became owed (da A1: the `at`
                // of the entry that started the attempt); absent sorts last in the wait order.
                owed_since: anvil_agents::room::owed_since(&st.rec),
                refused: (st.launch_refused.clone())
                    .filter(|r| r.valid_for(st.rec.attempt(), &holders, any_lost)),
                decision_ok: decision_check(&st.rec, &st.decision, open),
                // the forge is read for a pilot run only (D-3)
                merged: match caller {
                    Caller::Pilot if st.rec.live().is_ok() => {
                        self.review_merged(&st.repo, &st.rec.review).await
                    }
                    _ => None,
                },
            });
            live_item |= st.rec.live().is_ok();
            chantiers.push((row.key.clone(), st.repo.clone(), st.rec));
            info.insert(row.key, (row.name, st.repo, launch));
        }
        items.sort_by(|a, b| a.key.cmp(&b.key));
        let mut sessions = Vec::new();
        let asked = |r: &&Rec| {
            (only.is_empty() || r.chantier == only)
                && (project.is_empty()
                    || scope::session_project(&reg, r).as_deref() == Some(project))
        };
        for r in all.iter().filter(asked) {
            let lifecycle = r.lifecycle();
            if lifecycle == Lifecycle::Released {
                continue;
            }
            let lease_free = (lifecycle == Lifecycle::Reserved)
                .then(|| lease::session_lease_path(data, &r.id).map(|p| lease::take(&p)))
                .flatten()
                .map(|t| t.map(|g| guards.push(g)).is_ok());
            let name = tool_name(&r.id);
            // the last match: rows sort a legacy record before a scoped one of the same name
            // ponytail: O(items x records) scan, an index by (name, project) if it ever shows
            let item = chantiers
                .iter()
                .rfind(|(key, repo, _)| scope::works_for(&reg, r, key, repo))
                .map(|(_, _, c)| c);
            let fenced = session_fenced(item, r.attempt, r.released);
            let copy_in_use = fenced && self.copy_in_use(ctx, r).await.is_err();
            sessions.push(SessionRow {
                id: r.id.clone(),
                lifecycle,
                lease_free,
                launching: r.launching,
                has_tool_ref: r.tool_ref.is_some(),
                found_by_name: seen
                    .and_then(|o| o.iter().find(|x| x.name == name))
                    .map(|x| x.tool_ref.clone()),
                observation: state_now(r.state, at, now, a_session_ms),
                fenced,
                copy_in_use,
            });
        }
        let facts = Facts {
            now: ctx.clock.now(),
            caller,
            read_ok: seen.is_some(),
            items,
            sessions,
        };
        Ok(Gathered {
            facts,
            items: info,
            unscoped,
            budget_spent: budget_spent_items,
            machine_full: machine_full_items,
            since,
            live_item,
        })
    }

    /// RG-216-19: the pilot declares a lost (or ref-less adopted) session ended.
    pub(super) async fn declare_ended<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let confirmed =
            matches!(input, Value::Object(o) if o.get("confirm") == Some(&Value::Bool(true)));
        if !confirmed {
            let why = "confirm must be true";
            return Err(Refusal::new(CONFIRMATION_REQUIRED, "confirm", why).to_action_error());
        }
        let id = input_text(input, "id").unwrap_or_default();
        let not_lost = || {
            let why = format!("{id} is not a lost session");
            Refusal::new(SESSION_NOT_LOST, "id", why).to_action_error()
        };
        let _lock = lock(&self.data()?)?;
        self.seam("locked");
        let keep = |r: &Rec| match r.lifecycle() {
            Lifecycle::Lost => true,
            Lifecycle::Running => r.tool_ref.is_none(),
            _ => false,
        };
        let rec = Self::reread(ctx, id, keep).await?.ok_or_else(not_lost)?;
        let name = tool_name(&rec.id);
        // ponytail: "not listed" is the tool's list only; a tool that hides a session ends it wrongly
        let listed = self.launcher.read(Duration::from_secs(T_READ_SECS));
        let found = listed.as_ref().ok().and_then(|o| {
            o.iter()
                .find(|x| x.name == name)
                .map(|x| x.tool_ref.clone())
        });
        if found.is_some() && rec.lifecycle() == Lifecycle::Running {
            return Err(not_lost()); // the tool shows it: reconcile adopts it by name (DA-8)
        }
        let (ended_as, word) = match (&listed, &found) {
            // ponytail: an unreadable list ends it as not_found; a live ref-less session stays
            // unseen (the ceiling is the tool list, RG-216-19)
            (Err(_), _) => ("not_found", "unknown"),
            (_, None) => ("not_found", "no"),
            _ => ("stopped", "yes"),
        };
        let mut fields = vec![("lost", String::new())];
        if let Some(r) = found {
            self.stop_live(ctx, &rec, &r).await?;
            fields.push(("tool_ref", r));
        } else {
            let more = [("state", "not_found"), ("ended_by_pilot", "1")];
            fields.extend(more.map(|(k, v)| (k, v.to_string())));
        }
        ctx.store
            .apply(&record(SESSION, &rec.id, fields))
            .await
            .map_err(map_apply)?;
        let due = self.owed_after(ctx, &rec).await?;
        Ok(object([
            ("id", text(&rec.id)),
            ("lifecycle", text("ended")),
            ("ended_as", text(ended_as)),
            ("stopped", Value::Bool(ended_as == "stopped")),
            ("found", text(word)),
            ("reconcile", text(if due { "due" } else { "none" })),
        ]))
    }

    /// RG-216-18: the pilot declares a running session lost once the list was unreadable for
    /// more than `D_OBSERVE_SECS`; writes `lost`, `lost_at`, `lost_why = declared` only.
    pub(super) async fn declare_lost<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let confirmed =
            matches!(input, Value::Object(o) if o.get("confirm") == Some(&Value::Bool(true)));
        if !confirmed {
            let why = "confirm must be true";
            return Err(Refusal::new(CONFIRMATION_REQUIRED, "confirm", why).to_action_error());
        }
        let id = input_text(input, "id").unwrap_or_default();
        let data = self.data()?;
        let _lock = lock(&data)?;
        let all = recs(&ctx.store).await?;
        let live = all
            .iter()
            .find(|r| r.id == id && r.lifecycle() == Lifecycle::Running);
        let Some(rec) = live else {
            return Err(refuse(
                "session_not_live",
                format!("{id} is not a live session"),
            ));
        };
        let now = ctx.clock.now();
        if self.launcher.read(Duration::from_secs(T_READ_SECS)).is_ok() {
            // a failed stamp leaves the old time: the poll's file stays the only source
            let _ = write_read_at(&data, now);
        }
        if observed_since(all.iter(), read_at(&data), now).is_none() {
            let why = "the tool list is readable: stop the session instead";
            return Err(Refusal::new(OBSERVATION_AVAILABLE, "id", why).to_action_error());
        }
        let fields = vec![
            ("lost", "1".into()),
            ("lost_at", now.to_string()),
            ("lost_why", "declared".into()),
        ];
        let w = record(SESSION, &rec.id, fields);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        let since = Value::Int(now as i64);
        Ok(object([
            ("id", text(&rec.id)),
            ("lifecycle", text("lost")),
            ("since", since),
        ]))
    }

    /// An owed launch waits on the work item of `rec` (the F-3 `reconcile` field).
    async fn owed_after<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        rec: &Rec,
    ) -> Result<bool, ActionError> {
        let reg = scope::Registry(ctx.projects);
        let holders: Vec<Option<u32>> = recs(&ctx.store)
            .await?
            .iter()
            .filter(|r| scope::same_item(&reg, r, rec))
            .map(|r| r.attempt)
            .collect();
        let Some(project) = scope::session_project(&reg, rec) else {
            return Ok(false);
        };
        let st = super::chantier::write_stored(ctx, &rec.chantier, &project).await?;
        Ok(st.is_some_and(|s| owed(&s.rec, &holders).is_some()))
    }

    /// `StopFenced` (RG-216-21): `true` when the tool was told to stop; `copy_in_use` skips.
    async fn stop_fenced<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        data: &Path,
        id: &str,
    ) -> Result<bool, ActionError> {
        let _lock = lock(data)?;
        let keep = |r: &Rec| r.lifecycle() == Lifecycle::Running;
        let Some(r) = Self::reread(ctx, id, keep).await? else {
            return Ok(false);
        };
        let Some(tool_ref) = r.tool_ref.clone() else {
            return Ok(false);
        };
        // a refused or failed stop is retried by the next tick
        Ok(self.stop_live(ctx, &r, &tool_ref).await.is_ok())
    }

    /// The record `id` as it is now, read under the launch lock by the caller.
    async fn reread<S: Store>(
        ctx: &Context<'_, S>,
        id: &str,
        keep: impl Fn(&Rec) -> bool,
    ) -> Result<Option<Rec>, ActionError> {
        Ok(recs(&ctx.store)
            .await?
            .into_iter()
            .find(|r| r.id == id && keep(r)))
    }

    /// `Reserved` with a free lease and the launch marker: `lost`, `launcher_died` (PD-11).
    async fn mark_lost<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        data: &Path,
        id: &str,
        why: &str,
    ) -> Result<bool, ActionError> {
        let _lock = lock(data)?;
        let keep = |r: &Rec| r.lifecycle() == Lifecycle::Reserved && r.launching;
        if Self::reread(ctx, id, keep).await?.is_none() {
            return Ok(false);
        }
        let at = ctx.clock.now().to_string();
        let fields = vec![
            ("lost", "1".into()),
            ("lost_at", at),
            ("lost_why", why.into()),
        ];
        ctx.store
            .apply(&record(SESSION, id, fields))
            .await
            .map_err(map_apply)?;
        Ok(true)
    }

    /// `Reserved` without the marker: nothing started; record first, then copy, files, lease.
    async fn undo_reserved<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        data: &Path,
        id: &str,
    ) -> Result<(), ActionError> {
        let _lock = lock(data)?;
        let keep = |r: &Rec| r.lifecycle() == Lifecycle::Reserved && !r.launching;
        let Some(r) = Self::reread(ctx, id, keep).await? else {
            return Ok(());
        };
        let gone = vec![(SESSION.to_string(), r.id.clone(), Change::Delete)];
        ctx.store.apply(&gone).await.map_err(map_apply)?;
        let _ = self.repo.worktree_remove(&r.repo, &r.copy).await;
        let _ = std::fs::remove_dir_all(data.join("sessions").join(&r.id));
        if let Some(l) = lease::session_lease_path(data, &r.id) {
            let _ = std::fs::remove_file(l);
        }
        Ok(())
    }

    /// Writes the found reference and clears `lost` only (F-9); a declared loss stays (PD-13).
    async fn adopt_by_name<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        data: &Path,
        id: &str,
        tool_ref: &str,
    ) -> Result<bool, ActionError> {
        let _lock = lock(data)?;
        let keep = |r: &Rec| {
            let l = r.lifecycle();
            let open = l == Lifecycle::Lost || (l == Lifecycle::Running && r.tool_ref.is_none());
            open && r.lost_why != "declared"
        };
        if Self::reread(ctx, id, keep).await?.is_none() {
            return Ok(false);
        }
        let fields = vec![
            ("tool_ref", tool_ref.to_string()),
            ("lost", String::new()),
            ("lost_why", String::new()),
        ];
        ctx.store
            .apply(&record(SESSION, id, fields))
            .await
            .map_err(map_apply)?;
        Ok(true)
    }

    /// The `Lost` record the launch of `attempt` of `name` just left, when it ended `Unconfirmed`.
    pub(super) async fn lost_by_launch<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        repo: &str,
        attempt: u32,
    ) -> Result<Option<String>, ActionError> {
        let reg = scope::Registry(ctx.projects);
        let held = |r: &Rec| {
            r.attempt == Some(attempt)
                && r.lifecycle() == Lifecycle::Lost
                && scope::works_for(&reg, r, &super::chantier::key_of(&reg, repo, name), repo)
        };
        Ok(recs(&ctx.store).await?.into_iter().find(held).map(|r| r.id))
    }

    /// The owed launch through the hand-launch path; `true` when it reached the tool (the slot).
    /// ponytail: one launch per run (RG-216-8), lift the slot or shorten the period if it queues.
    async fn launch_owed<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        repo: &str,
        l: &Launch,
        rep: &mut Report,
        run: Option<&StoreReviews>,
    ) -> Result<bool, ActionError> {
        let launching = self.launch_machine(
            name,
            repo,
            &l.role,
            &l.base,
            &l.message,
            Some(l.attempt),
            ctx,
            run,
        );
        let e = match launching.await {
            Ok(o) => {
                rep.launched.push(object([
                    ("chantier", text(name)),
                    (
                        "session",
                        text(input_text(&o, "session").unwrap_or_default()),
                    ),
                    ("attempt", Value::Int(i64::from(l.attempt))),
                ]));
                return Ok(true);
            }
            Err(e) => e,
        };
        match e.id() {
            PHASE_CHANGED => {}
            LAUNCH_EXISTS if e.message().ends_with(HAS_SESSION) => {}
            LAUNCH_EXISTS => {
                let row = [
                    ("chantier", text(name)),
                    ("why", text("blocked_by_session")),
                ];
                rep.skipped.push(object(row));
            }
            id => {
                if id == SESSION_LOST
                    && let Some(sid) = self.lost_by_launch(ctx, name, repo, l.attempt).await?
                {
                    rep.lost.push(sid);
                    return Ok(true);
                }
                self.store_refusal(ctx, name, repo, l.attempt, &e).await?;
                let class = match class_of(id) {
                    Class::Transient => "transient",
                    Class::Terminal => "terminal",
                };
                rep.refused.push(object([
                    ("chantier", text(name)),
                    ("attempt", Value::Int(i64::from(l.attempt))),
                    ("id", text(id)),
                    ("class", text(class)),
                ]));
            }
        }
        Ok(false)
    }

    /// The build folders given back of one run (ST-254 RG-254-24): the copies
    /// `anvil_agents::room::freed_candidates` answers from the per-session facts — the session
    /// has handed its phase over, or its run has ended and it is stopped; its run lease is
    /// free; no session of the same item is still running; git ignores `target` at the root of
    /// the copy (`git check-ignore` for the ignore fact), and the folder exists (da watch) —
    /// whose `<copy>/target` folder is deleted at the tick, the folder only, never the copy,
    /// its branch or any file git knows or would show, and nothing outside the copies Anvil
    /// created (the copies come from the session records); the copies of items still running
    /// are never touched. Each row is `{"copy", "bytes"}`; the rows are the `freed` field of
    /// the report. This overrides the "one mechanism" clause of docs/decisions/build-dirs.md
    /// for `<copy>/target` of the copies Anvil created only (da A4). The session lease is
    /// taken and held until the sweep ends, so a launch cannot start on a copy between the
    /// facts and the deletion.
    async fn sweep_targets<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        data: &Path,
        all: &[Rec],
    ) -> Result<Vec<Value>, ActionError> {
        let reg = scope::Registry(ctx.projects);
        let mut guards: Vec<lease::Taken> = Vec::new();
        let mut facts = Vec::new();
        // the build folder is checked first: a copy without one costs neither a lease nor a store read
        for r in all.iter().filter(|r| {
            !r.released && !r.copy.is_empty() && Path::new(&r.copy).join("target").is_dir()
        }) {
            // the run lease of the session: taken and held until the sweep ends
            let lease_free = lease::session_lease_path(data, &r.id)
                .and_then(|p| lease::take(&p).ok())
                .map(|g| {
                    guards.push(g);
                    true
                })
                .unwrap_or(false);
            let item = scope::session_item(&ctx.store, &reg, r).await?;
            // the session handed its phase over: a `submitted` entry of the current phase of
            // the item, by this session, at the current attempt
            let handed_over = item.as_ref().is_some_and(|st| {
                let Some(i) = st.rec.current() else {
                    return false;
                };
                let phase = st.rec.phases[i].name.as_str();
                let attempt = st.rec.attempt();
                st.rec.history.iter().any(|e| {
                    e.kind == "submitted"
                        && e.phase == phase
                        && e.by == r.id
                        && e.attempt == attempt
                })
            });
            // no session of the same item is still running (the session itself included)
            let item_running = all
                .iter()
                .any(|o| !o.released && o.lifecycle().live() && scope::same_item(&reg, o, r));
            // a stopped session that holds the current attempt and has not handed it over may
            // be continued, so it is not "ended and stopped" for the sweep
            let may_continue = item.as_ref().is_some_and(|st| {
                st.rec.current().is_some() && r.attempt == Some(st.rec.attempt())
            }) && !handed_over;
            let run_ended_stopped =
                r.lifecycle() == Lifecycle::Ended(EndedAs::Stopped) && !may_continue;
            // the ignore fact is read only for a copy that can still be a candidate (da
            // watch); a pre-filter that excludes more than the pure rule never changes the
            // answer, since `freed_candidates` requires every fact
            let maybe = (handed_over || run_ended_stopped) && lease_free && !item_running;
            facts.push(anvil_agents::room::FreedFacts {
                copy: r.copy.clone(),
                handed_over,
                run_ended_stopped,
                lease_free,
                item_running,
                target_ignored: maybe && target_ignored(&r.copy),
                // the loop's filter keeps only the copies whose build folder exists
                target_exists: true,
            });
        }
        let mut rows = Vec::new();
        for copy in anvil_agents::room::freed_candidates(&facts) {
            let target = Path::new(&copy).join("target");
            let bytes = dir_bytes(&target);
            if std::fs::remove_dir_all(&target).is_ok() {
                rows.push(object([
                    ("copy", text(&copy)),
                    ("bytes", Value::Int(bytes as i64)),
                ]));
            }
        }
        Ok(rows)
    }
}

/// The pids of the process group `pgid`, from `pgrep -g <pgid>`.
fn list_group_processes(pgid: i64) -> Vec<i64> {
    let out = Command::new("pgrep")
        .args(["-g", &pgid.to_string()])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output();
    let Ok(out) = out else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| line.trim().parse::<i64>().ok())
        .collect()
}

/// The live process `pid`, read now: its group and command line from one `ps -ww` call and
/// its working folder; `None` when `ps` prints nothing (the process is gone).
fn live_of(pid: i64) -> Option<orphan::Live> {
    let out = Command::new("ps")
        .args(["-ww", "-p", &pid.to_string(), "-o", "pgid=,command="])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let (pgid, command) = text.trim().split_once(char::is_whitespace)?;
    Some(orphan::Live {
        pgid: pgid.parse().ok()?,
        command: command.trim().to_string(),
        cwd: process_cwd(pid),
    })
}

/// The working folder of `pid`, read through `lsof -Fn -p <pid> -a -d cwd`: the `-F` option
/// prints each field on its own line with a prefix (`n` for the path), so a path holding
/// spaces is read whole. `None` when the read fails or the process is gone.
fn process_cwd(pid: i64) -> Option<PathBuf> {
    let out = Command::new("lsof")
        .args(["-Fn", "-p", &pid.to_string(), "-a", "-d", "cwd"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output();
    let Ok(out) = out else {
        return None;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let path = text.lines().find_map(|line| line.strip_prefix('n'))?;
    if path.is_empty() {
        return None;
    }
    let path = PathBuf::from(path);
    Some(std::fs::canonicalize(&path).unwrap_or(path))
}

/// The orphan sweep of one run (ST-254 RG-254-4/5): for each session record that has ended
/// with a free run lease (da A2: the recorded group in the adapter's `state.json` under
/// `<data>/sessions/<id>/vibe/`, the lease of its `run.log`), the live processes of its
/// recorded group are listed (da A9: `ps` and `lsof`, parsed in this wiring) and classified
/// with `anvil_agents::orphan`. An orphan is stopped one pid at a time (`orphan::stop_pid`,
/// da A1: never the group, re-verified before each signal), a process meeting one condition
/// only is reported and never signalled, and a process whose group matches no record is never
/// touched. Each classification is a row `{"session", "pid", "verdict"}` with verdict
/// `orphan` or `report_only`; an orphan row adds `outcome` (`PidStop`). The rows are the
/// `orphans` field of the report.
pub(super) fn sweep_orphans(data: &Path, all: &[Rec]) -> Vec<Value> {
    let mut rows = Vec::new();
    for rec in all {
        if !matches!(rec.lifecycle(), Lifecycle::Ended(_)) {
            continue;
        }
        // da A2: the recorded group and copy live in the adapter's state.json
        let vibe = data.join("sessions").join(&rec.id).join("vibe");
        let state_path = vibe.join("state.json");
        let Ok(state_text) = std::fs::read_to_string(&state_path) else {
            continue;
        };
        let Ok(state) = serde_json::from_str::<serde_json::Value>(&state_text) else {
            continue;
        };
        let Some(pgid) = state.get("group").and_then(|v| v.as_i64()) else {
            continue; // the adapter recorded no group: never swept
        };
        let copy = state
            .get("copy")
            .and_then(|v| v.as_str())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(&rec.copy));
        // the working copy is canonicalized by the wiring (the Record contract): lsof
        // returns the canonical path, the stored one may carry a symlinked prefix
        let copy = std::fs::canonicalize(&copy).unwrap_or(copy);
        // the run lease of run.log must be free (the run is over)
        let run_log = vibe.join("run.log");
        if lease::probe(&run_log) == Probe::Held {
            continue;
        }
        let record = orphan::Record {
            pgid: Some(pgid),
            copy: copy.clone(),
            ended: true,
            lease_free: true,
        };
        for pid in list_group_processes(pgid) {
            // a process gone since the listing has no row
            let Some(live) = live_of(pid) else {
                continue;
            };
            let verdict = orphan::classify(&live, &record);
            match verdict {
                orphan::Verdict::Orphan => {
                    // da A1: re-verify before each signal; a recycled pid is never signalled
                    let still = || {
                        live_of(pid).is_some_and(|l| {
                            orphan::classify(&l, &record) == orphan::Verdict::Orphan
                        })
                    };
                    let outcome = orphan::stop_pid(pid, &still);
                    rows.push(object([
                        ("session", text(&rec.id)),
                        ("pid", Value::Int(pid)),
                        ("verdict", text("orphan")),
                        ("outcome", text(outcome.as_str())),
                    ]));
                }
                orphan::Verdict::ReportOnly => {
                    rows.push(object([
                        ("session", text(&rec.id)),
                        ("pid", Value::Int(pid)),
                        ("verdict", text("report_only")),
                    ]));
                }
                orphan::Verdict::NotMine => {}
            }
        }
    }
    rows
}

/// Git ignores `target` at the root of the copy (RG-254-24): `git check-ignore` answers it. A
/// copy that is not a git repository, or git unreadable, reads not ignored — the safe side:
/// nothing is deleted.
fn target_ignored(copy: &str) -> bool {
    Command::new("git")
        .args(["-C", copy, "check-ignore", "-q", "target"])
        .status()
        .is_ok_and(|s| s.success())
}

/// The bytes of a folder, recursively; an unreadable entry counts nothing. Symlinks are not
/// followed.
fn dir_bytes(p: &Path) -> u64 {
    let mut total = 0;
    if let Ok(rd) = std::fs::read_dir(p) {
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else {
                continue;
            };
            if ft.is_dir() {
                total += dir_bytes(&e.path());
            } else if ft.is_file() {
                total += e.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    total
}
