//! `agents.chantier.delegate` and `agents.chantier.open` (ST-252 RG-252-1, 10): the pilot's
//! delegation of a work item and the opening of an item with his intention. The rules live in
//! `anvil_agents::chantier` and `anvil_agents::delegation`; this file reads, sequences and
//! writes. Specs: `.ctdd/stories/ST-252/01_sheet.md`.

use anvil_agents::chantier::{Chantier, PilotEvent, State};
use anvil_agents::delegation::{After, Continued, after_run, continue_key, continue_run};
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
        // a question of this session waits for the pilot, or another push to it is pending
        let mut waiting = mine.iter().any(|p| p.state == "pending");
        if !waiting {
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
                    waiting = true;
                    break;
                }
            }
        }
        // RG-253-5: the item's budget fact, read from its record and the kept figures of
        // its sessions.
        let budget_spent = {
            use anvil_agents::cost::{Row as CostRow, budget_hold, spent_of};
            let mine = mine_of(all, &reg, st);
            let rows: Vec<CostRow> = mine
                .iter()
                .map(|r| CostRow {
                    id: r.id.clone(),
                    role: r.role.clone(),
                    figures: r.figures,
                })
                .collect();
            budget_hold(st.rec.budget, spent_of(&rows))
        };
        let after = after_run(
            run.end,
            continued,
            holder.stopped_by == "pilot",
            waiting,
            budget_spent,
        );
        Ok(Some(Ended {
            session,
            tool_ref,
            run,
            after,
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
