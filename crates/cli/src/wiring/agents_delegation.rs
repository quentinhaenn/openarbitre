//! `agents.chantier.delegate` and `agents.chantier.open` (ST-252 RG-252-1, 10): the pilot's
//! delegation of a work item and the opening of an item with his intention. The rules live in
//! `anvil_agents::chantier` and `anvil_agents::delegation`; this file reads, sequences and
//! writes. Specs: `.ctdd/stories/ST-252/01_sheet.md`.

use anvil_agents::chantier::{Chantier, PilotEvent, State};
use anvil_agents::delegation::{
    After, Class, Continued, after_run, classify, continue_key, continue_run,
};
use anvil_agents::key;
use anvil_agents::launcher::Read;
use anvil_agents::pilot::Facts as GestureFacts;
use anvil_agents::provider::{RunEnd, RunReport};
use anvil_agents::refusal::{INPUT_INVALID, LAUNCH_EXISTS, NOT_PILOT_ACTION, Refusal};
use anvil_agents::reply::{State as Answer, reading};
use anvil_agents::wake::{PushKind, push_text};
use anvil_core::Repo;

use super::chantier::{Moved, Stored, cycle_for, load, mine_of, moved, rev_of, story_of, writes};
use super::session::{Rec, lock, recs};
use super::wake::{new_push, pushes};
use super::*;

pub const DELEGATE: &str = "agents.chantier.delegate";
pub const OPEN: &str = "agents.chantier.open";
pub const NAMES: [&str; 2] = [DELEGATE, OPEN];

fn pilot(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    }
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let name = || named("chantier", "Work item name, [a-z0-9-]+.");
    vec![
        pilot(action(
            DELEGATE,
            "Grants or withdraws the delegation of a work item: under it the system decides the phases (RG-252-1).",
            vec![
                name(),
                super::chantier::rev_input(),
                prop(
                    "on",
                    "True grants the delegation; false, also when absent, withdraws it.",
                    true,
                    Schema::Boolean,
                ),
                super::scope::project_input(),
            ],
            vec![
                word("chantier", "Work item.", true),
                word("current", "Current phase.", true),
                prop("rev", "Number of history entries.", false, int()),
                prop(
                    "already",
                    "True when the same event was already recorded.",
                    false,
                    Schema::Boolean,
                ),
            ],
        )),
        mutating(action(
            OPEN,
            "Opens a work item that carries the pilot's intention; the first session is the owed launch (RG-252-10).",
            vec![
                name(),
                word(
                    "intention",
                    "The pilot's intention, 1 to 4000 characters, control characters stripped but line breaks.",
                    true,
                ),
                word("repo", "Repository path of the work item.", true),
            ],
            vec![
                word("chantier", "Work item.", true),
                word("project", "Project of the work item.", true),
                word("state", "opened.", true),
            ],
        )),
    ]
}

/// What follows the run of the session that holds a work item's attempt (RG-252-8).
pub(super) struct Ended {
    pub(super) session: String,
    pub(super) tool_ref: String,
    pub(super) run: RunReport,
    pub(super) after: After,
    /// The decision item the ended session waits for, when it waits (RG-253-13).
    pub(super) question: Option<String>,
    /// The class of the ended run, kept on its record (RG-253-12).
    pub(super) class: Class,
}

impl<R: Repo> Agents<R> {
    /// The dispatch of the delegation actions, from the same place as the other chantier ones.
    pub(super) async fn delegation_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        match name {
            DELEGATE => self.delegate(&s(input, "chantier"), input, ctx).await,
            OPEN => self.open(&s(input, "chantier"), input, ctx).await,
            _ => unreachable!("the dispatch calls delegation_action with DELEGATE or OPEN"),
        }
    }

    /// `agents.chantier.delegate {chantier, rev, on, project?}` (RG-252-1): the pilot event
    /// `Delegate`, under the one write path of the pilot events.
    async fn delegate<S: Store>(
        &self,
        chant: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        // The descriptor checks the type: `on` is a boolean.
        let on = matches!(input, Value::Object(o) if o.get("on") == Some(&Value::Bool(true)));
        let project = s(input, "project");
        let ev = PilotEvent::Delegate { on };
        match self
            .pilot_event(ctx, chant, &project, rev_of(ctx, input)?, &ev)
            .await?
        {
            Moved::Replay(out) => Ok(out),
            Moved::Done(next, _) => Ok(moved(chant, &next)),
        }
    }

    /// `agents.chantier.open {chantier, intention, repo}` (RG-252-10): a work item with the
    /// pilot's intention and no session; the first session is the owed launch of the
    /// reconciliation. The record is written, never a session started.
    async fn open<S: Store>(
        &self,
        chant: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        if ctx.principal.session().is_some() {
            let why = "only the pilot opens a work item with an intention";
            return Err(Refusal::new(NOT_PILOT_ACTION, "caller", why).to_action_error());
        }
        if story_of(chant).is_none() {
            let why = "a story name, st-<n>";
            return Err(Refusal::new(INPUT_INVALID, "chantier", why).to_action_error());
        }
        // 1 to 4000 characters, control characters stripped except line breaks (RG-252-10).
        let raw = s(input, "intention");
        let intention: String = raw
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .collect();
        let n = intention.chars().count();
        if intention.trim().is_empty() || !(1..=4000).contains(&n) {
            let why = "1 to 4000 characters, not only blank characters";
            return Err(Refusal::new(INPUT_INVALID, "intention", why).to_action_error());
        }
        let repo = s(input, "repo");
        let reg = scope::Registry(ctx.projects);
        let project = scope::project_of_repo(&reg, &repo)?;
        // One lock from the read of the item to the write of the record (as `pilot_event`).
        let data = self.data()?;
        let _lock = lock(&data)?;
        scope::adopt_now(ctx).await?;
        let key = key::scoped(&project, chant);
        if load(&ctx.store, &key).await?.is_some() || load(&ctx.store, chant).await?.is_some() {
            let why = format!("{chant} already exists");
            return Err(ActionError::refusal(LAUNCH_EXISTS, why));
        }
        let (specs, source) = cycle_for(&ctx.store, &repo).await?;
        let now = ctx.clock.now();
        let mut rec = Chantier::create(&specs, "system", now);
        rec.intent = intention;
        let extra = vec![
            ("repo", repo.to_string()),
            ("cycle_source", source.to_string()),
            ("decision", String::new()),
            ("created_at", now.to_string()),
            ("project", project.clone()),
        ];
        let w = writes(&key, &rec, extra);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([
            ("chantier", Value::Str(chant.into())),
            ("project", Value::Str(project)),
            ("state", Value::Str("opened".into())),
        ]))
    }

    /// The fact of one work item for RG-252-8: the session holding its attempt, the tool's
    /// report of its run and what follows. `None` unless the item is delegated, its current
    /// phase runs, a session of the current attempt holds it and the tool reports the run.
    pub(super) async fn ended_of<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        st: &Stored,
        all: &[Rec],
        items: &[Item],
    ) -> Result<Option<Ended>, ActionError> {
        if !st.rec.delegated()
            || !st
                .rec
                .current()
                .is_some_and(|i| st.rec.phases[i].state == State::InProgress)
        {
            return Ok(None);
        }
        let reg = scope::Registry(ctx.projects);
        let Some(holder) = mine_of(all, &reg, st)
            .into_iter()
            .find(|r| r.attempt == Some(st.rec.attempt()) && !r.released && r.tool_ref.is_some())
        else {
            return Ok(None);
        };
        let tool_ref = holder.tool_ref.clone().unwrap_or_default();
        let Read::Seen(run) = self.launcher.report(&tool_ref) else {
            return Ok(None);
        };
        let session = holder.id.clone();
        // RG-253-11: the class of the ended run, from the report and the refusal its
        // hand-over got (kept on the session record at the refusal site).
        let refused =
            (!holder.hand_over_refused.is_empty()).then_some(holder.hand_over_refused.as_str());
        let class = classify(run.end, &run.denied, refused);
        let stored = pushes(&ctx.store).await?;
        let mine: Vec<_> = stored.iter().filter(|p| p.session == session).collect();
        // a continuation queued for this run is already on its way
        if mine
            .iter()
            .any(|p| p.id == continue_key(&session, run.runs) && p.state == "pending")
        {
            return Ok(Some(Ended {
                session,
                tool_ref,
                run,
                after: After::Continue,
                question: None,
                class,
            }));
        }
        let queued: Vec<_> = mine
            .iter()
            .filter(|p| continue_run(&p.id).is_some())
            .collect();
        let continued = Continued {
            sent: queued.len() as u32,
            last_lost: queued
                .last()
                .is_some_and(|p| p.state == "failed" || p.state == "unconfirmed"),
        };
        // RG-253-13: the wait splits in two: a push already pending to the session (a
        // continuation is on its way), and a decision request of the session waiting for
        // the pilot's answer.
        let push_pending = mine.iter().any(|p| p.state == "pending");
        let mut question = None;
        if !push_pending {
            for (gid, gst) in ctx.store.records("gesture").await.map_err(map_store)? {
                let ext = Extension::read(|k| gst.text(k));
                if !ext.verified || ext.session != session {
                    continue;
                }
                let Some(item) = items.iter().find(|i| i.id == gid) else {
                    continue;
                };
                let facts = GestureFacts {
                    item,
                    ext: &ext,
                    playable: true,
                    blockers: Vec::new(),
                };
                if reading(&facts, &CopyCheck::Skipped).state == Answer::Waiting {
                    question = Some(gid.clone());
                    break;
                }
            }
        }
        // RG-253-5: the item's budget fact, read from its record and the kept figures of
        // its sessions.
        let budget_spent =
            super::chantier::budget_spent(st.rec.budget, &st.key, &st.repo, all, &reg);
        // RG-254-22: the machine row of after_run, the verdict passed in as a fact the way
        // budget_spent is; while it holds, no continuation is queued.
        let machine = if run.end == RunEnd::Working {
            None
        } else {
            self.room_verdict(ctx, all, true).await?
        };
        let after = after_run(
            run.end,
            continued,
            holder.stopped_by == "pilot",
            push_pending,
            budget_spent,
            question.is_some(),
            class,
            machine,
        );
        Ok(Some(Ended {
            session,
            tool_ref,
            run,
            after,
            question,
            class,
        }))
    }

    /// What the reconciliation does for the runs that ended without handing the phase over
    /// (RG-252-8): queue the `continue` push each session is owed, one push per run. An error
    /// on one item is printed and the loop goes on; no lock is held while the tool is called.
    pub(super) async fn continue_ended<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<(), ActionError> {
        let all = recs(&ctx.store).await?;
        let (items, _) = ctx.store.items().await.map_err(map_store)?;
        let reg = scope::Registry(ctx.projects);
        let who = scope::caller_project(ctx).await?;
        for row in scope::rows(&ctx.store, &reg, scope::Scope::of(&who), "chantier").await? {
            let r: Result<(), ActionError> = async {
                let Some(st) = load(&ctx.store, &row.key).await? else {
                    return Ok(());
                };
                let Some(ended) = self.ended_of(ctx, &st, &all, &items).await? else {
                    return Ok(());
                };
                // RG-253-12: the class of the ended run is kept in its record beside the
                // figures; RG-253-13: the pilot's notice fires once per entry into the
                // question wait, re-armed when the wait leaves. Written here, never from a
                // read, through the reconciliation's ended-run pass.
                let holder = all.iter().find(|r| r.id == ended.session);
                let mut keep: Vec<(&str, String)> = Vec::new();
                let done = ended.run.end != RunEnd::Working;
                if done && holder.is_some_and(|r| r.class != ended.class) {
                    keep.push(("class", ended.class.as_str().to_string()));
                }
                let waiting = done && ended.question.is_some();
                let stored_wait = holder.is_some_and(|r| r.question_wait);
                let (flag, alert) = anvil_agents::session::question_wait(stored_wait, waiting);
                if flag != stored_wait {
                    keep.push((
                        "question_wait",
                        if flag { "1".into() } else { String::new() },
                    ));
                }
                if let Some(a) = alert {
                    let mut alerts = holder.map(|r| r.alerts.clone()).unwrap_or_default();
                    alerts.push((a.as_str().to_string(), ctx.clock.now() as i64));
                    let skip = alerts.len().saturating_sub(super::session::KEEP_ALERTS);
                    keep.push(("alerts", super::session::alerts_text(&alerts[skip..])));
                }
                if !keep.is_empty() {
                    ctx.store
                        .apply(&record(super::session::CAT, &ended.session, keep))
                        .await
                        .map_err(map_apply)?;
                }
                if ended.after != After::Continue {
                    return Ok(());
                }
                let (session, runs) = (ended.session.clone(), ended.run.runs);
                let key = continue_key(&session, runs);
                if pushes(&ctx.store).await?.iter().any(|p| p.id == key) {
                    return Ok(());
                }
                // an undetermined run is marked stopped first; the launcher never signals on a free lease
                if ended.run.end == RunEnd::Undetermined {
                    self.launcher
                        .stop(&ended.tool_ref)
                        .map_err(|why| ActionError::tool_error("continuation_stop_failed", why))?;
                }
                let data = self.data()?;
                let _lock = lock(&data)?;
                // the item may have moved while the tool was called: read the records and the
                // items again and ask `ended_of` anew, instead of hand-written checks
                let Some(st) = load(&ctx.store, &row.key).await? else {
                    return Ok(());
                };
                let all = recs(&ctx.store).await?;
                let (items, _) = ctx.store.items().await.map_err(map_store)?;
                let Some(ended) = self.ended_of(ctx, &st, &all, &items).await? else {
                    return Ok(());
                };
                if ended.after != After::Continue
                    || ended.session != session
                    || ended.run.runs != runs
                {
                    return Ok(());
                }
                if pushes(&ctx.store).await?.iter().any(|p| p.id == key) {
                    return Ok(());
                }
                // RG-253-8: no continuation is queued towards a provider the project does
                // not allow; the reconciliation retries the queueing on each pass, so the
                // continuation fires once the provider is allowed again (da A6). A push
                // already pending stays pending and delivers through `reserve_resume`.
                let holder = all.iter().find(|r| r.id == ended.session);
                if let Some(r) = holder
                    && super::session::refused_provider(&ctx.store, &reg, r)
                        .await?
                        .is_some()
                {
                    return Ok(());
                }
                let now = ctx.clock.now();
                let text = push_text(
                    &PushKind::Continue {
                        end: ended.run.end.as_str(),
                    },
                    &key,
                );
                let mut w = new_push(
                    &key,
                    &ended.session,
                    "system",
                    "continue",
                    &text,
                    "pending",
                    now,
                );
                // RG-253-2: keep the ended run's figures in its record.
                w.extend(super::session::keep_write(
                    &ended.session,
                    &Read::Seen(ended.run.clone()),
                ));
                ctx.store.apply(&w).await.map_err(map_apply)?;
                Ok(())
            }
            .await;
            if let Err(e) = r {
                eprintln!("anvil: continuation of {}: {}", row.name, e.message());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "agents_delegation_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "agents_delegation_cycle_tests.rs"]
mod cycle_tests;

#[cfg(test)]
#[path = "agents_budget_tests.rs"]
mod budget_tests;
