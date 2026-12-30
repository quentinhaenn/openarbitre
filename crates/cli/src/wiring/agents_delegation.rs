//! `agents.chantier.delegate` and `agents.chantier.open` (ST-252 RG-252-1, 10): the pilot's
//! delegation of a work item and the opening of an item with his intention. The rules live in
//! `anvil_agents::chantier` and `anvil_agents::delegation`; this file reads, sequences and
//! writes. Specs: `.ctdd/stories/ST-252/01_sheet.md`.

use anvil_agents::chantier::{Chantier, PilotEvent};
use anvil_agents::delegation::After;
use anvil_agents::key;
use anvil_agents::refusal::{INPUT_INVALID, LAUNCH_EXISTS, NOT_PILOT_ACTION, Refusal};
use anvil_core::Repo;

use super::chantier::{Moved, Stored, cycle_for, load, moved, rev_of, story_of, writes};
use super::session::lock;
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
                    "True grants the delegation, false withdraws it.",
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
        if !(1..=4000).contains(&n) {
            let why = "1 to 4000 characters";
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

    /// The fact of one work item for RG-252-8: its holder's report, its `continue` pushes, its
    /// open questions and whether the pilot stopped it. `None` until the coder reads them.
    #[allow(dead_code)] // read by `continue_ended` and the views once RG-252-8, 9 are written
    pub(super) async fn after_of<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        st: &Stored,
    ) -> Result<Option<After>, ActionError> {
        let _ = (ctx, st);
        Ok(None)
    }

    /// What the reconciliation does for the runs that ended without handing the phase over
    /// (RG-252-8): queue the `continue` pushes the facts call for. Empty until the coder writes
    /// it; called by `reconcile` after the plan and before the report, outside any lock it holds.
    pub(super) async fn continue_ended<S: Store>(
        &self,
        _ctx: &Context<'_, S>,
    ) -> Result<(), ActionError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "agents_delegation_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "agents_delegation_cycle_tests.rs"]
mod cycle_tests;
