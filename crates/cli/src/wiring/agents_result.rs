//! Results the pilot asked for: `agents.result.*` (ST-224 RG-224-3, 4, 7, 9). The rules are in
//! `anvil_agents::result`; this file reads the caller and the project, and stores.

use super::session::{Rec, caller};
use super::*;

pub const AWAIT: &str = "agents.result.await";
pub const DELIVER: &str = "agents.result.deliver";
pub const CLOSE: &str = "agents.result.close";
pub const LIST: &str = "agents.result.list";
pub const NAMES: [&str; 4] = [AWAIT, DELIVER, CLOSE, LIST];

const CAT: &str = "result";

pub fn descriptors() -> Vec<ActionDescriptor> {
    let key = || {
        named(
            "key",
            "Name of the result in its project: [a-z0-9-], 64 characters at most.",
        )
    };
    let project = || {
        word(
            "project",
            "Project of the result; a started session may leave it out.",
            false,
        )
    };
    let state = || {
        prop(
            "state",
            "awaited, ready or closed.",
            true,
            Schema::Enum(["awaited", "ready", "closed"].map(String::from).into()),
        )
    };
    let rev = |d: &str| prop("rev", d, true, int());
    let out = || {
        vec![
            word("project", "Project.", true),
            word("key", "Result.", true),
            state(),
            rev("Grows with each result delivered."),
            prop(
                "changed",
                "False when this call changed nothing.",
                true,
                Schema::Boolean,
            ),
        ]
    };
    let row = vec![
        word("project", "Project.", true),
        word("key", "Result.", true),
        word("what", "What was asked for.", true),
        word("chantier", "Work item, may be empty.", true),
        state(),
        rev("Grows with each result delivered."),
        word(
            "asked_by",
            "pilot, session:<id> or local (not verified).",
            true,
        ),
        prop("asked_at", "When it was asked for, ms.", true, int()),
        word("result", "The result, empty until ready.", true),
        word(
            "where",
            "<kind>:<locator>, kind review, chantier or file; empty until ready.",
            true,
        ),
        word("decision", "Decision expected, may be empty.", true),
        prop("ready_at", "When it was last delivered, ms.", false, int()),
        word("ready_by", "Who delivered it, empty until ready.", true),
    ];
    vec![
        mutating(action(
            AWAIT,
            "Records a result the pilot asked for, so that he is told when it is ready.",
            vec![
                key(),
                named(
                    "what",
                    "What he asked for, one line, 200 characters at most.",
                ),
                word("chantier", "Work item it belongs to.", false),
                project(),
            ],
            out(),
        )),
        mutating(action(
            DELIVER,
            "Says that an awaited result is ready, or corrects it.",
            vec![
                key(),
                named(
                    "result",
                    "The result itself, three lines and 600 characters at most.",
                ),
                named(
                    "where",
                    "Where it is: review:<owner/repo#n>, chantier:<name> or file:</absolute/path>.",
                ),
                word(
                    "decision",
                    "The decision expected from the pilot, one line.",
                    false,
                ),
                project(),
            ],
            out(),
        )),
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                CLOSE,
                "The pilot has read a result, or no longer awaits it.",
                vec![key(), rev("The revision read."), project()],
                out(),
            ))
        },
        action(
            LIST,
            "Results ready, newest first, then those still awaited, oldest first.",
            vec![project()],
            vec![prop(
                "results",
                "Results not closed.",
                true,
                list(Schema::Object(row)),
            )],
        ),
    ]
}

impl<R: Repo> Agents<R> {
    pub(super) async fn result_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let who = caller(&ctx.store, ctx.principal.session()).await?;
        self.result_as(who.as_ref(), name, input, ctx).await
    }

    /// `who`: the started session proven by its token, else `None`.
    async fn result_as<S: Store>(
        &self,
        who: Option<&Rec>,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let _ = (who, name, input, ctx, CAT);
        todo!("ST-224 T-2")
    }
}

#[cfg(test)]
#[path = "agents_result_tests.rs"]
mod tests;
