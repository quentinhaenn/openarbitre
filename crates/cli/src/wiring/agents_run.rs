//! The result of a session's run: `agents.session.result` (ST-251 RG-11). Read-only: it reads
//! the session record, the launcher's report and the copy, and writes nothing. The rules live in
//! `anvil_agents::provider`; this file reads, sequences and writes. Specs:
//! `.ctdd/stories/ST-251/01_sheet.md`.

use anvil_agents::launcher::Read;
use anvil_core::Repo;

use super::session::{recs_now, refuse, returned_ids};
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
            word(
                "why",
                "The one line of facts why the session has its model (RG-253-9), absent when none.",
                false,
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
    pub(super) async fn session_result<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "id");
        let data = self.data()?;
        let listed = recs_now(&ctx.store, &data, ctx.clock.now()).await?;
        let rec = listed
            .iter()
            .find_map(|(r, _)| (r.id == id).then_some(r))
            .ok_or_else(|| refuse("session_unknown", format!("{id} is not a started session")))?;
        let reg = scope::Registry(ctx.projects);
        let returned = returned_ids(&ctx.store, &reg, &listed).await?;
        // RG-8: the launcher's report of the session; a tool without reports reads `unread`.
        let report = rec.tool_ref.as_deref().map(|t| self.launcher.report(t));
        let mut row = vec![
            ("id", Value::Str(rec.id.clone())),
            ("tool", Value::Str(rec.tool.clone())),
            ("copy", Value::Str(rec.copy.clone())),
            ("branch", Value::Str(rec.branch.clone())),
            ("base", Value::Str(rec.base.clone())),
            ("handed_over", Value::Bool(returned.contains(&rec.id))),
        ];
        // The optional rows in one list, absent when the fact is absent, never 0 (RG-11).
        let head = self.repo.head(&rec.copy).await.ok().map(Value::Str);
        let clean = self
            .repo
            .tracked_clean(&rec.copy)
            .await
            .ok()
            .map(Value::Bool);
        let mut optional: Vec<(&str, Option<Value>)> = match report {
            Some(Read::Seen(r)) => vec![
                ("end", Some(Value::Str(r.end.as_str().into()))),
                (
                    "detail",
                    (!r.detail.is_empty()).then_some(Value::Str(r.detail)),
                ),
                (
                    "answer",
                    (!r.answer.is_empty()).then_some(Value::Str(r.answer)),
                ),
                (
                    "model",
                    (!r.model.is_empty()).then_some(Value::Str(r.model)),
                ),
                ("runs", Some(Value::Int(r.runs as i64))),
                ("tokens_in", r.tokens.map(|t| Value::Int(t.input as i64))),
                ("tokens_out", r.tokens.map(|t| Value::Int(t.output as i64))),
                (
                    "tokens_cached",
                    r.tokens.map(|t| Value::Int(t.cached as i64)),
                ),
                ("cost_usd", r.cost_usd.map(|c| Value::Str(format!("{c}")))),
                ("ran_ms", r.ran_ms.map(|ms| Value::Int(ms as i64))),
                (
                    "denied",
                    (!r.denied.is_empty())
                        .then(|| Value::List(r.denied.into_iter().map(Value::Str).collect())),
                ),
            ],
            _ => vec![("end", Some(Value::Str("unread".into())))],
        };
        optional.push(("head", head));
        optional.push(("clean", clean));
        // RG-253-9: the why line of the choice, kept on the record at the reserve.
        optional.push((
            "why",
            (!rec.why.is_empty()).then_some(Value::Str(rec.why.clone())),
        ));
        row.extend(optional.into_iter().filter_map(|(k, v)| v.map(|v| (k, v))));
        Ok(object(row))
    }
}

#[cfg(test)]
#[path = "agents_run_tests.rs"]
mod tests;
