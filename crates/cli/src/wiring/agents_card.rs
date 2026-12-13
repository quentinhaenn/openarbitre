//! Role cards: `agents.card.list` and `agents.card.accept` (ST-192 RG-192-9, 11). The rules live in
//! `anvil_agents::card`.

use anvil_agents::card::{self, CARDS, Mode};
use anvil_agents::key;
use anvil_agents::refusal::PROJECT_INVALID;
use anvil_core::ActionDescriptor;

use super::*;

pub const LIST: &str = "agents.card.list";
pub const ACCEPT: &str = "agents.card.accept";
pub const NAMES: [&str; 2] = [LIST, ACCEPT];
/// The record `agents/card/<key::scoped(project, role)>`.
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
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let project = s(input, "project");
        if name == ACCEPT {
            let known =
                project == session::UNASSIGNED || ctx.projects.iter().any(|p| p.name == project);
            if !known {
                return Err(session::refuse(
                    PROJECT_INVALID,
                    format!("{project:?} is not a project: a known name or unassigned"),
                ));
            }
            let at = ctx.clock.now().to_string();
            let mut writes = Vec::new();
            for c in &CARDS {
                let fields = vec![
                    ("project", project.clone()),
                    ("role", c.role.to_string()),
                    ("digest", card::digest(c)),
                    ("at", at.clone()),
                ];
                writes.extend(record(CAT, &key::scoped(&project, c.role), fields));
            }
            ctx.store.apply(&writes).await.map_err(map_apply)?;
            let roles = CARDS.iter().map(|c| Value::Str(c.role.into()));
            return Ok(object([
                ("project", Value::Str(project)),
                ("accepted", Value::List(roles.collect())),
            ]));
        }
        let mut rows = Vec::new();
        for c in &CARDS {
            let stored = ctx
                .store
                .state(CAT, &key::scoped(&project, c.role))
                .await
                .map_err(map_store)?
                .and_then(|st| st.text("digest"));
            let text = |v: &str| Value::Str(v.into());
            rows.push(object([
                ("role", text(c.role)),
                (
                    "mode",
                    text(if c.mode == Mode::Auto {
                        "auto"
                    } else {
                        "dontAsk"
                    }),
                ),
                ("tools", text(c.tools.unwrap_or("all"))),
                (
                    "actions",
                    Value::List(c.actions.iter().map(|a| text(a)).collect()),
                ),
                ("output", text(c.output)),
                ("question", text(c.question)),
                ("digest", Value::Str(card::digest(c))),
                (
                    "accepted",
                    Value::Bool(card::card_accepted(c, stored.as_deref())),
                ),
            ]));
        }
        Ok(object([
            ("project", Value::Str(project)),
            ("cards", Value::List(rows)),
        ]))
    }
}
