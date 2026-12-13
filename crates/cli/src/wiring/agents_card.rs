//! Role cards: `agents.card.list` and `agents.card.accept` (ST-192 RG-192-9, 11). The rules live in
//! `anvil_agents::card`. SKELETON: both handlers are stubs (T-5).

use anvil_core::ActionDescriptor;

use super::*;

pub const LIST: &str = "agents.card.list";
pub const ACCEPT: &str = "agents.card.accept";
pub const NAMES: [&str; 2] = [LIST, ACCEPT];
/// The record `agents/card/<key::scoped(project, role)>`.
#[allow(dead_code)]
pub(super) const CAT: &str = "card";

pub fn descriptors() -> Vec<ActionDescriptor> {
    let card = Schema::Object(vec![
        word("role", "Card name.", true),
        word("mode", "auto or dontAsk.", true),
        word("tools", "all, or the built-in tools (empty: none).", true),
        prop("actions", "Visible actions.", true, list(string(None))),
        word("output", "Output action.", true),
        word("question", "Question action.", true),
        word("digest", "Card digest.", true),
        prop(
            "accepted",
            "Accepted for the project.",
            true,
            Schema::Boolean,
        ),
    ]);
    vec![
        action(
            LIST,
            "Lists the role cards and whether a project accepted each.",
            vec![word("project", "Project name or unassigned.", true)],
            vec![
                word("project", "Project name.", true),
                prop("cards", "Cards, in table order.", true, list(card)),
            ],
        ),
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                ACCEPT,
                "Accepts the current role cards for a project.",
                vec![word("project", "Project name or unassigned.", true)],
                vec![
                    word("project", "Project name.", true),
                    prop("accepted", "Roles accepted.", true, list(string(None))),
                ],
            ))
        },
    ]
}

impl<R: anvil_core::Repo> Agents<R> {
    pub(super) async fn card_call<S: Store>(
        &self,
        name: &str,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        // skeleton (ST-192 T-5): an empty answer, nothing written
        let key = if name == ACCEPT { "accepted" } else { "cards" };
        Ok(object([
            ("project", Value::Str(String::new())),
            (key, Value::List(Vec::new())),
        ]))
    }
}
