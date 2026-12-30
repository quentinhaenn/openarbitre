//! `agents.chantier.delegate` and `agents.chantier.open` (ST-252 RG-252-1, 10): the pilot's
//! delegation of a work item and the opening of an item with his intention. The rules live in
//! `anvil_agents::chantier` and `anvil_agents::delegation`; this file reads, sequences and
//! writes. Skeleton: the handlers refuse `not_built` until the coder writes them. Specs:
//! `.ctdd/stories/ST-252/01_sheet.md`.

use anvil_agents::delegation::After;
use anvil_core::Repo;

use super::chantier::Stored;
use super::*;

pub const DELEGATE: &str = "agents.chantier.delegate";
pub const OPEN: &str = "agents.chantier.open";
pub const NAMES: [&str; 2] = [DELEGATE, OPEN];

/// The refusal of the skeleton handlers, until the coder writes the rules (ST-252 T-5).
const NOT_BUILT: &str = "not_built";

fn not_built(what: &str) -> ActionError {
    ActionError::refusal(NOT_BUILT, format!("{what} is not built yet (ST-252)"))
}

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
            _ => Err(not_built(name)),
        }
    }

    /// `agents.chantier.delegate {chantier, rev, on, project?}` (RG-252-1). Skeleton: refused.
    async fn delegate<S: Store>(
        &self,
        chant: &str,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let _ = chant;
        Err(not_built(DELEGATE))
    }

    /// `agents.chantier.open {chantier, intention, repo}` (RG-252-10). Skeleton: refused.
    async fn open<S: Store>(
        &self,
        chant: &str,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let _ = chant;
        Err(not_built(OPEN))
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
