//! `agents.reconcile` (ST-216 RG-216-7 to 13): gathers the facts, plans with
//! `anvil_agents::reconcile::plan_reconcile`, executes each action under the launch lock.
//! Specs: `.ctdd/stories/ST-216/`.

use anvil_core::ActionDescriptor;

use super::*;

pub const RECONCILE: &str = "agents.reconcile";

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
    vec![mutating(action(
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
    ))]
}

impl<R: anvil_core::Repo> Agents<R> {
    /// One run: a session caller is refused `not_pilot_action`; `Author::System` is the system
    /// caller, any other the pilot (SD-4). Test seam `planned`: after the plan, before the first
    /// action. At most one `Launch` that reaches the tool per run (RG-216-8, D-2).
    pub(super) async fn reconcile<S: Store>(
        &self,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("ST-216 T-10a, T-10b: facts, plan_reconcile, executor")
    }
}
