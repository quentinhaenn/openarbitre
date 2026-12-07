//! Sub-steps of a request: the pilot ticks and adds (ST-56). Only `subs` and `subs_done` are
//! written: never the go, the fingerprint nor `modified_at` (`.ctdd/stories/ST-60/01_story.md`).

use arbitre_agents::note;
use arbitre_agents::refusal::{NOT_AUTHORIZABLE, Refusal};
use arbitre_core::{
    ActionDescriptor, ActionError, Context, Output, Repo, Store, StoredStatus, Value,
};

use super::pilot::{fields, pilot_load, refused};
use super::*;

pub const TICK: &str = "agents.gesture.tick";
pub const SUB_ADD: &str = "agents.gesture.sub-add";
pub const NAMES: [&str; 2] = [TICK, SUB_ADD];

fn pilot(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    }
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let int = |max| Schema::Integer {
        minimum: Some(0),
        maximum: max,
    };
    let out = vec![
        word("id", "Item id.", true),
        prop("ticked", "Sub-steps ticked.", true, int(None)),
        prop("total", "Sub-steps.", true, int(None)),
    ];
    vec![
        pilot(action(
            TICK,
            "Ticks (or unticks) one sub-step of a request; the go is not touched.",
            vec![
                named("id", "Gesture item id."),
                prop(
                    "index",
                    "Sub-step, counted from 0.",
                    true,
                    int(Some(note::SUBS_MAX as i64 - 1)),
                ),
                prop(
                    "untick",
                    "True unticks (a flag, false by default).",
                    true,
                    Schema::Boolean,
                ),
            ],
            out.clone(),
        )),
        pilot(action(
            SUB_ADD,
            "Adds a sub-step to a request; the go is not touched.",
            vec![
                named("id", "Gesture item id."),
                prop(
                    "text",
                    "The sub-step, 200 characters at most.",
                    true,
                    Schema::String {
                        min_length: Some(1),
                        max_length: None,
                    },
                ),
            ],
            out,
        )),
    ]
}

/// The `subs` rows of a gesture record; empty when it has none.
pub(super) fn rows(st: &arbitre_core::RecordState) -> Vec<Value> {
    let done = note::decode_done(&st.text("subs_done").unwrap_or_default());
    let all = note::decode_list(&st.text("subs").unwrap_or_default());
    all.into_iter()
        .enumerate()
        .map(|(i, text)| {
            object([
                ("text", Value::Str(text)),
                ("done", Value::Bool(done.contains(&i))),
            ])
        })
        .collect()
}

/// Adds `subs` to a `show` output when the record has some.
pub(super) fn push_rows(o: &mut Vec<(&'static str, Value)>, st: &arbitre_core::RecordState) {
    let subs = rows(st);
    if !subs.is_empty() {
        o.push(("subs", Value::List(subs)));
    }
}

pub(super) fn rows_prop() -> Property {
    prop(
        "subs",
        "Sub-steps with their ticks; absent when none.",
        false,
        list(Schema::Object(vec![
            word("text", "The sub-step.", true),
            prop("done", "Ticked by the pilot.", true, Schema::Boolean),
        ])),
    )
}

impl<R: Repo> Agents<R> {
    pub(super) async fn subs_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "id");
        let l = pilot_load(&ctx.store, &id).await?;
        if l.item.stored != StoredStatus::Active {
            let r = Refusal::new(NOT_AUTHORIZABLE, "gesture", "not active");
            return Err(refused(r));
        }
        let st = ctx.store.state("gesture", &id).await.map_err(map_store)?;
        let raw = |k: &str| st.as_ref().and_then(|s| s.text(k)).unwrap_or_default();
        let (mut all, mut done) = (
            note::decode_list(&raw("subs")),
            note::decode_done(&raw("subs_done")),
        );
        let write = if name == TICK {
            let on = !matches!(
                input,
                Value::Object(o) if o.get("untick") == Some(&Value::Bool(true))
            );
            let index = match input {
                Value::Object(o) => match o.get("index") {
                    Some(Value::Int(i)) => usize::try_from(*i).unwrap_or(usize::MAX),
                    _ => unreachable!("index is required"),
                },
                _ => unreachable!("input conforms to an object schema"),
            };
            done = note::tick(&done, all.len(), index, on).map_err(refused)?;
            ("subs_done", note::encode_done(&done))
        } else {
            all = note::add(&all, &s(input, "text")).map_err(refused)?;
            ("subs", note::encode_list(&all))
        };
        ctx.store
            .apply(&fields(&id, vec![write]))
            .await
            .map_err(map_apply)?;
        Ok(object([
            ("id", Value::Str(id)),
            ("ticked", Value::Int(done.len() as i64)),
            ("total", Value::Int(all.len() as i64)),
        ]))
    }
}

#[cfg(test)]
#[path = "agents_subs_tests.rs"]
mod tests;
