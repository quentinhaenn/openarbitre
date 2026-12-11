//! Role declarations: `role set` (pilot only), `role list`, and the reader launch uses (ST-38b
//! RG-ST38b-1.1). The rules live in `arbitre_agents::role`. Why: `docs/decisions/ST-38b-resume-push.md`.

use arbitre_agents::role::{Declaration, validate_effort, validate_model, validate_role};
use arbitre_core::{ActionDescriptor, Status};

use super::*;

pub const SET: &str = "agents.role.set";
pub const LIST: &str = "agents.role.list";
pub const UNSET: &str = "agents.role.unset";
const CAT: &str = "role";

pub fn descriptors() -> Vec<ActionDescriptor> {
    let row = |required| {
        vec![
            word("role", "Role word.", true),
            word("model", "Alias or full model name.", true),
            word(
                "effort",
                "low, medium, high, xhigh or max; empty for none.",
                required,
            ),
        ]
    };
    let mut rows = row(true);
    rows.push(word("set_at", "Time of the declaration (ms).", true));
    rows.push(word(
        "problem",
        "`invalid` when the stored record is unreadable.",
        false,
    ));
    vec![
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                SET,
                "Declares the model and the default effort of a role.",
                row(false),
                row(true),
            ))
        },
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                UNSET,
                "Deletes the declaration of a role; the role returns to the difficulty router.",
                vec![named("role", "Role word.")],
                vec![word("role", "Role word.", true)],
            ))
        },
        action(
            LIST,
            "Lists the role declarations, oldest first.",
            vec![],
            vec![prop(
                "roles",
                "Declarations.",
                true,
                list(Schema::Object(rows)),
            )],
        ),
    ]
}

/// The declaration of `role`; a stored one that no longer satisfies the rules reads as absent.
pub(super) async fn declaration<S: Store>(
    view: &ModuleStore<'_, S>,
    role: &str,
) -> Result<Option<Declaration>, ActionError> {
    let st = view.state(CAT, role).await.map_err(map_store)?;
    Ok(st
        .filter(|s| s.status == Status::Present)
        .and_then(|s| decode(&s).ok()))
}

fn decode(st: &arbitre_core::RecordState) -> Result<Declaration, ()> {
    let model = st.text("model").unwrap_or_default();
    let effort = st.text("effort").filter(|e| !e.is_empty());
    validate_model(&model).map_err(drop)?;
    if let Some(e) = &effort {
        validate_effort(e).map_err(drop)?;
    }
    Ok(Declaration { model, effort })
}

fn refused(r: arbitre_agents::session::Refused) -> ActionError {
    ActionError::refusal(r.id, r.message)
}

impl<R: arbitre_core::Repo> Agents<R> {
    pub(super) async fn role_set<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (role, model, effort) = (s(input, "role"), s(input, "model"), s(input, "effort"));
        validate_role(&role).map_err(refused)?;
        validate_model(&model).map_err(refused)?;
        if !effort.is_empty() {
            validate_effort(&effort).map_err(refused)?;
        }
        let now = ctx.clock.now();
        let fields = vec![
            ("model", model.clone()),
            ("effort", effort.clone()),
            ("set_at", now.to_string()),
        ];
        let w = record(CAT, &role, fields);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([
            ("role", Value::Str(role)),
            ("model", Value::Str(model)),
            ("effort", Value::Str(effort)),
        ]))
    }

    pub(super) async fn role_unset<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let role = s(input, "role");
        validate_role(&role).map_err(refused)?;
        if declaration(&ctx.store, &role).await?.is_some() {
            let gone = vec![(CAT.to_string(), role.clone(), Change::Delete)];
            ctx.store.apply(&gone).await.map_err(map_apply)?;
        }
        Ok(object([("role", Value::Str(role))]))
    }

    pub(super) async fn role_list<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let mut rows = Vec::new();
        for (id, st) in ctx.store.records(CAT).await.map_err(map_store)? {
            if st.status != Status::Present {
                continue;
            }
            let t = |k: &str| st.text(k).unwrap_or_default();
            let at = t("set_at").parse::<u64>().unwrap_or(0);
            let mut row = vec![
                ("role", Value::Str(id.clone())),
                ("model", Value::Str(t("model"))),
                ("effort", Value::Str(t("effort"))),
                ("set_at", Value::Str(t("set_at"))),
            ];
            if decode(&st).is_err() {
                row.push(("problem", Value::Str("invalid".into())));
            }
            rows.push((at, id, object(row)));
        }
        rows.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        let rows = rows.into_iter().map(|(_, _, r)| r).collect();
        Ok(object([("roles", Value::List(rows))]))
    }
}

#[cfg(test)]
#[path = "agents_role_tests.rs"]
mod tests;
