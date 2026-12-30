//! The result of a session's run: `agents.session.result` (ST-251 RG-11). Read-only: it reads
//! the session record, the launcher's report and the copy, and writes nothing. The rules live in
//! `anvil_agents::provider`; this file reads, sequences and writes. Specs:
//! `.ctdd/stories/ST-251/01_sheet.md`.

use anvil_core::Repo;

use super::*;

pub const RESULT: &str = "agents.session.result";

pub fn descriptors() -> Vec<ActionDescriptor> {
    vec![action(
        RESULT,
        "Gives the result of a session's run: its end, its answer and its consumption.",
        vec![named("id", "Session id.")],
        vec![
            word("id", "Session id.", true),
            word("tool", "vibe or claude.", true),
            word(
                "end",
                "working, finished, interrupted, budget, quota, failed or undetermined; unread when the tool gives no report.",
                true,
            ),
            word(
                "detail",
                "The export's error message or stop reason.",
                false,
            ),
            word(
                "answer",
                "The last assistant message of the last run.",
                false,
            ),
            word("model", "The model the run used.", false),
            prop("runs", "Runs of the session.", false, int()),
            prop(
                "tokens_in",
                "Input tokens, summed over the runs.",
                false,
                int(),
            ),
            prop(
                "tokens_out",
                "Output tokens, summed over the runs.",
                false,
                int(),
            ),
            prop(
                "tokens_cached",
                "Cached tokens, summed over the runs.",
                false,
                int(),
            ),
            word("cost_usd", "Cost in dollars, as text.", false),
            prop(
                "ran_ms",
                "Run time in ms, summed over the runs.",
                false,
                int(),
            ),
            prop(
                "denied",
                "The tool calls denied, in run order.",
                false,
                list(string(None)),
            ),
            prop(
                "handed_over",
                "True when the session handed something back since launch.",
                true,
                Schema::Boolean,
            ),
            word("copy", "Working copy.", true),
            word("branch", "Branch of the copy.", true),
            word("base", "Commit the copy started from.", true),
            word("head", "Head of the copy, absent when unreadable.", false),
            prop(
                "clean",
                "True when the copy has no tracked change, absent when unreadable.",
                false,
                Schema::Boolean,
            ),
        ],
    )]
}

impl<R: Repo> Agents<R> {
    /// `agents.session.result {id}` (ST-251 RG-11): the record, the launcher's report of the
    /// session and the state of its copy. Absent facts are absent, never 0.
    #[allow(unused_variables)] // ST-251 skeleton: the body is todo!()
    pub(super) async fn session_result<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("ST-251")
    }
}

#[cfg(test)]
#[path = "agents_run_tests.rs"]
mod tests;
