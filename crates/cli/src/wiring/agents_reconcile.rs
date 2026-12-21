//! `agents.reconcile` (ST-216 RG-216-7 to 13): gathers the facts, plans with
//! `anvil_agents::reconcile::plan_reconcile`, executes each action under the launch lock.
//! Specs: `.ctdd/stories/ST-216/`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use anvil_agents::adapters::claude_code::tool_name;
use anvil_agents::lease;
use anvil_agents::machine::{Launch, owed_launch};
use anvil_agents::reconcile::{
    Action, Caller, Class, Facts, ItemFacts, MAX_TRIES, SessionRow, class_of, decision_check, owed,
    plan_reconcile,
};
use anvil_agents::refusal::{LAUNCH_EXISTS, NOT_PILOT_ACTION, PHASE_CHANGED, SESSION_LOST};
use anvil_agents::session::{Lifecycle, State, T_READ_SECS};
use anvil_core::ActionDescriptor;

use super::chantier::{HAS_SESSION, close_item, load, story_of};
use super::session::{CAT as SESSION, Rec, lock, recs};
use super::*;

pub const RECONCILE: &str = "agents.reconcile";
pub const DECLARE_ENDED: &str = "agents.session.declare-ended";

fn rows(fields: &[&str]) -> Schema {
    Schema::Object(
        fields
            .iter()
            .map(|n| word(n, "Report row field.", true))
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
    vec![
        declare,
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
                    "Owed launches not tried: backoff, terminal, tries_exhausted or blocked_by_session.",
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
    /// The list read was attempted and answered (D-1: attempted only when a record needs it).
    observed: bool,
}

#[derive(Default)]
struct Report {
    launched: Vec<Value>,
    refused: Vec<Value>,
    skipped: Vec<Value>,
    lost: Vec<String>,
    adopted: Vec<String>,
    warnings: Vec<Value>,
}

fn strs(v: &[String]) -> Value {
    Value::List(v.iter().cloned().map(Value::Str).collect())
}

fn text(v: &str) -> Value {
    Value::Str(v.into())
}

fn warning_message(id: &str) -> &'static str {
    match id {
        "decision_missing" => "the phase waits for the pilot and no decision item is open",
        _ => "a decision item is open while the phase does not wait for the pilot",
    }
}

impl<R: anvil_core::Repo> Agents<R> {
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
                    slot = !self.launch_owed(ctx, name, repo, l, &mut rep).await?;
                }
                Action::Warn { chantier, id } => rep.warnings.push(object([
                    ("chantier", text(&g.items[chantier].0)),
                    ("id", text(id)),
                    ("message", text(warning_message(id))),
                ])),
                // StopFenced: T-11; MergedOutside: T-17; a second Launch: the slot is spent
                _ => {}
            }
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
        // ponytail: `available` is true when no read was needed; `since` arrives with T-15
        let seen = Value::Bool(g.observed || g.facts.read_ok);
        Ok(object([
            ("launched", Value::List(rep.launched)),
            ("refused", Value::List(rep.refused)),
            ("skipped", Value::List(rep.skipped)),
            ("lost", strs(&rep.lost)),
            ("adopted", strs(&rep.adopted)),
            ("stopped", Value::List(Vec::new())),
            ("warnings", Value::List(rep.warnings)),
            ("merged_outside", Value::List(Vec::new())),
            ("observation", object([("available", seen)])),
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
        let reg = scope::Registry(ctx.projects);
        let who = scope::caller_project(ctx).await?;
        let all = recs(&ctx.store).await?;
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
        let mut sessions = Vec::new();
        for r in all.iter().filter(|r| only.is_empty() || r.chantier == only) {
            let lifecycle = r.lifecycle();
            if lifecycle == Lifecycle::Released {
                continue;
            }
            let lease_free = (lifecycle == Lifecycle::Reserved)
                .then(|| lease::session_lease_path(data, &r.id).map(|p| lease::take(&p)))
                .flatten()
                .map(|t| t.map(|g| guards.push(g)).is_ok());
            let name = tool_name(&r.id);
            sessions.push(SessionRow {
                id: r.id.clone(),
                chantier_key: r.chantier.clone(),
                lifecycle,
                lease_free,
                launching: r.launching,
                has_tool_ref: r.tool_ref.is_some(),
                found_by_name: seen
                    .and_then(|o| o.iter().find(|x| x.name == name))
                    .map(|x| x.tool_ref.clone()),
                observation: State::Unknown,
                fenced: false,
                copy_in_use: false,
            });
        }
        let (mut items, mut info) = (Vec::new(), BTreeMap::new());
        for row in scope::rows(&ctx.store, &reg, scope::Scope::of(&who), "chantier").await? {
            if !only.is_empty() && row.name != only {
                continue;
            }
            let Some(st) = load(&ctx.store, &row.key).await? else {
                continue;
            };
            let mine: Vec<&Rec> = all
                .iter()
                .filter(|r| r.chantier == row.name && scope::is_of(&reg, &r.repo, &row.project))
                .collect();
            let holders: Vec<Option<u32>> = mine.iter().map(|r| r.attempt).collect();
            let any_lost = mine.iter().any(|r| r.lifecycle() == Lifecycle::Lost);
            let story = story_of(&row.name).map(|(id, _)| id);
            let owed = owed(&st.rec, &holders);
            let launch = owed.and(owed_launch(&st.rec, &row.name, story.as_deref()));
            let open = !close_item(&stored_items, &st.decision).is_empty();
            items.push(ItemFacts {
                key: row.key.clone(),
                name: row.name.clone(),
                owed,
                refused: (st.launch_refused.clone())
                    .filter(|r| r.valid_for(st.rec.attempt(), &holders, any_lost)),
                decision_ok: decision_check(&st.rec, &st.decision, open),
                merged: None,
            });
            info.insert(row.key, (row.name, st.repo, launch));
        }
        items.sort_by(|a, b| a.key.cmp(&b.key));
        let caller = match ctx.author {
            anvil_core::Author::System => Caller::System,
            _ => Caller::Pilot,
        };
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
            observed: read.is_none(),
        })
    }

    /// RG-216-19: the pilot declares a lost (or ref-less adopted) session ended.
    pub(super) async fn declare_ended<S: Store>(
        &self,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("ST-216 T-12")
    }

    /// `StopFenced` (RG-216-21): `true` when the tool was told to stop; `copy_in_use` skips.
    #[allow(dead_code)] // skeleton: executor of `StopFenced` (ST-216 T-11)
    async fn stop_fenced<S: Store>(
        &self,
        _ctx: &Context<'_, S>,
        _data: &Path,
        _id: &str,
    ) -> Result<bool, ActionError> {
        todo!("ST-216 T-11")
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
        let fields = vec![("tool_ref", tool_ref.to_string()), ("lost", String::new())];
        ctx.store
            .apply(&record(SESSION, id, fields))
            .await
            .map_err(map_apply)?;
        Ok(true)
    }

    /// The owed launch through the hand-launch path; `true` when it reached the tool (the slot).
    async fn launch_owed<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        repo: &str,
        l: &Launch,
        rep: &mut Report,
    ) -> Result<bool, ActionError> {
        let run = self.launch_machine(
            name,
            repo,
            &l.role,
            &l.base,
            &l.message,
            Some(l.attempt),
            ctx,
        );
        let e = match run.await {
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
                let held = |r: &Rec| {
                    r.chantier == name
                        && r.attempt == Some(l.attempt)
                        && r.lifecycle() == Lifecycle::Lost
                };
                if let (SESSION_LOST, Some(r)) =
                    (id, recs(&ctx.store).await?.into_iter().find(held))
                {
                    rep.lost.push(r.id);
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
}
