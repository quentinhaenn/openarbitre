//! Actions of the stack: first sight, move, apply, weights (ST-06, `.ctdd/stories/ST-06/`).
//! No rule lives here: the rules are in `stack`, `score` and `current`.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{ActionError, Change, Context, Item, Recipient, Schema, Store, Value};
use arbitre_core::{StoredStatus, is_work};

use crate::item::{self, object, resolve};
use crate::score::{self, FACTORS, Weights};
use crate::stack::{self, Ranked};
use crate::{Pile, own_changes, prop, str_of, today, write};

/// Rank writes as record changes; an item with no extension record gets its defaults with it.
fn rank_changes(pile: &Pile, writes: &[(String, String)]) -> Vec<(String, String, Change)> {
    let mut own = Vec::new();
    for (id, rank) in writes {
        if let (None, Some(item)) = (pile.record(id), pile.find(id)) {
            own.extend(own_changes(id, &pile.ext(item)));
        }
        own.push(("item".to_string(), id.clone(), item::rank_change(rank)));
    }
    own
}

/// Ranks every unranked member of the stack (RG-ST06-3.2) and returns what is stored after.
pub(crate) async fn first_sight<S: Store>(
    ctx: &Context<'_, S>,
    forget: Option<&str>,
) -> Result<Pile, ActionError> {
    let pile = Pile::load(&ctx.store, forget).await?;
    if pile.unranked.is_empty() {
        return Ok(pile);
    }
    let scores: BTreeMap<String, u32> = pile
        .scoring()
        .into_iter()
        .map(|(id, b)| (id, b.score))
        .collect();
    let unranked: Vec<(String, bool)> = pile
        .unranked
        .iter()
        .filter_map(|id| pile.find(id).map(|i| (id.clone(), pile.ext(i).urgent)))
        .collect();
    let writes = stack::first_sight(&pile.order, &unranked, &scores, &pile.eligible());
    write(&ctx.store, rank_changes(&pile, &writes), &[]).await?;
    Pile::load(&ctx.store, None).await
}

fn as_value(n: usize) -> Value {
    Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
}

/// The active stack as documents, in stack order or in proposed order (RG-ST06-1.2, 2.4).
pub(crate) fn stack_items(pile: &Pile, today: &str, scores: bool, proposed: bool) -> Vec<Value> {
    let breakdown = (scores || proposed).then(|| pile.scoring());
    let ids: Vec<String> = match (&breakdown, proposed) {
        (Some(b), true) => score::proposed_order(
            &pile
                .order
                .iter()
                .map(|r| (r.id.clone(), b[&r.id].score))
                .collect::<Vec<_>>(),
        ),
        _ => pile.order.iter().map(|r| r.id.clone()).collect(),
    };
    ids.iter()
        .enumerate()
        .filter_map(|(k, id)| {
            let mut doc = pile.doc(pile.find(id)?, today, false);
            let Value::Object(o) = &mut doc else {
                return Some(doc);
            };
            if proposed {
                let from = pile.position(id).unwrap_or(k + 1);
                o.insert("position".into(), as_value(k + 1));
                if from != k + 1 {
                    o.insert(
                        "moves".into(),
                        Value::Str(format!("from {from} to {}", k + 1)),
                    );
                }
            }
            if let (true, Some(b)) = (scores, breakdown.as_ref().and_then(|b| b.get(id))) {
                o.insert("score".into(), Value::Int(i64::from(b.score)));
            }
            Some(doc)
        })
        .collect()
}

/// Done items of the pilot: ranked ones in stack order, then the others by creation.
pub(crate) fn done_items(pile: &Pile, today: &str) -> Vec<Value> {
    let mut done: Vec<&Item> = pile
        .items
        .iter()
        .filter(|i| is_work(i) && i.recipient == Recipient::Pilot && i.stored == StoredStatus::Done)
        .collect();
    done.sort_by_cached_key(|i| {
        let rank = pile.rank(&i.id);
        (rank.is_none(), rank, i.created, i.id.clone())
    });
    done.into_iter()
        .map(|i| pile.doc(i, today, false))
        .collect()
}

/// `plan.move`: one item to a place, the others keep their order (RG-ST06-1.3).
pub(crate) async fn move_item<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let pile = first_sight(ctx, None).await?;
    let item = resolve(str_of(input, "id").unwrap_or_default(), &pile.items)?;
    let n = pile.order.len();
    if pile.position(&item.id).is_none() {
        return Err(ActionError::refusal(
            "item_not_in_stack",
            "this item is not in your stack: only active items of yours can be moved",
        ));
    }
    let to = match input {
        Value::Object(o) => match o.get("to") {
            Some(Value::Int(t)) => usize::try_from(*t).ok().filter(|t| (1..=n).contains(t)),
            _ => None,
        },
        _ => None,
    };
    let Some(to) = to else {
        return Err(ActionError::refusal(
            "position_out_of_range",
            format!("that position does not exist: the stack has {n} items (1 to {n})"),
        ));
    };
    let id = item.id.clone();
    let writes = stack::move_to(&pile.order, &id, to);
    write(&ctx.store, rank_changes(&pile, &writes), &[]).await?;
    let pile = Pile::load(&ctx.store, None).await?;
    let item = pile
        .find(&id)
        .ok_or_else(|| ActionError::tool_error("internal_error", "the moved item is missing"))?;
    Ok(pile.doc(item, &today(ctx.clock), false))
}

/// `plan.apply`: the stack takes the proposed order (RG-ST06-2.5).
pub(crate) async fn apply<S: Store>(ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    let pile = first_sight(ctx, None).await?;
    let scoring = pile.scoring();
    let scores: Vec<(String, u32)> = pile
        .order
        .iter()
        .map(|r: &Ranked| (r.id.clone(), scoring[&r.id].score))
        .collect();
    let (writes, moved) = stack::apply_order(&pile.order, &score::proposed_order(&scores));
    write(&ctx.store, rank_changes(&pile, &writes), &[]).await?;
    let note = if moved == 0 {
        "already in proposed order"
    } else {
        "the stack is now in proposed order"
    };
    Ok(object([
        ("moved", as_value(moved)),
        ("note", Value::Str(note.into())),
    ]))
}

/// Properties of the five weights: optional inputs or required outputs.
pub(crate) fn weight_props(output: bool) -> Vec<arbitre_core::Property> {
    FACTORS
        .iter()
        .map(|f| {
            prop(
                f,
                "Weight, a whole number 0 to 100.",
                output,
                Schema::Integer {
                    minimum: Some(0),
                    maximum: Some(100),
                },
            )
        })
        .collect()
}

fn weights_value(w: &Weights) -> Value {
    Value::Object(
        FACTORS
            .iter()
            .map(|f| (f.to_string(), Value::Int(i64::from(w.get(f)))))
            .collect(),
    )
}

async fn load_weights<S: Store>(ctx: &Context<'_, S>) -> Result<Weights, ActionError> {
    let st = ctx
        .store
        .state("settings", "weights")
        .await
        .map_err(crate::map_store)?;
    Ok(Weights::decode(st.as_ref()).0)
}

pub(crate) async fn weights_show<S: Store>(ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    Ok(weights_value(&load_weights(ctx).await?))
}

/// `plan.weights.set`: only the weights given change (RG-ST06-2.2).
pub(crate) async fn weights_set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let Value::Object(given) = input else {
        return Err(ActionError::tool_error(
            "internal_error",
            "input is not an object",
        ));
    };
    let mut w = load_weights(ctx).await?;
    let mut own = Vec::new();
    for f in FACTORS {
        if let Some(Value::Int(v)) = given.get(f) {
            w.set(f, u32::try_from(*v).unwrap_or(0));
            own.push((
                "settings".to_string(),
                "weights".to_string(),
                Change::field(&format!("w_{f}"), v.to_string().as_bytes()),
            ));
        }
    }
    if own.is_empty() {
        return Err(ActionError::refusal(
            "nothing_to_change",
            "nothing to change: give at least one of --fits, --priority, --short, --unblocks, --urgency",
        ));
    }
    write(&ctx.store, own, &[]).await?;
    Ok(weights_value(&w))
}
