//! Foundation `arbitre.item.*` actions: read the piles, retire and restore edges
//! (ST-A1 specs RG-STA1-1.3, 1.6, 5.1, 5.2).

use std::collections::BTreeSet;

use arbitre_core::{
    ActionDescriptor, ActionError, Actor, BadRecord, Edge, Item, ItemOp, Property, Schema, Value,
    apply_items, playable, read_edges, read_items, status, unblocks, unblocks_direct,
};

use super::{Env, action, list, mutating, object, prop, string, text};
use crate::store::{map_item, wait};

fn flag(name: &str, description: &str) -> Property {
    prop(name, description, true, Schema::Boolean)
}

fn word(name: &str, description: &str, required: bool) -> Property {
    prop(name, description, required, string(None))
}

fn count(name: &str, description: &str) -> Property {
    let schema = Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    prop(name, description, true, schema)
}

fn item_props() -> Vec<Property> {
    vec![
        word("id", "Item id.", true),
        word("title", "Title.", true),
        word(
            "type",
            "gesture, pending_decision, dated_commitment or knowledge.",
            true,
        ),
        word("stored_status", "active, done or deleted.", true),
        word(
            "status",
            "Stored status, or unknown for a source not read in time.",
            true,
        ),
        word("creator", "Module id, user, arbitre or source:<id>.", true),
        word("origin_object", "Object it comes from.", false),
        word("recipient", "pilot or agent.", true),
        word("parent", "Parent item id.", false),
        word("due", "Due date.", false),
        flag(
            "playable",
            "Active work item with no active blocker, in no loop.",
        ),
        count("unblocks", "Active items it unblocks, transitively."),
        count("unblocks_direct", "Active items it blocks directly."),
    ]
}

fn bad_props() -> Property {
    let one = Schema::Object(vec![
        word("record", "Record id.", true),
        word("reason", "Why it does not decode.", true),
    ]);
    prop(
        "bad_records",
        "Stored records that do not decode.",
        true,
        list(one),
    )
}

fn edge_props() -> Vec<Property> {
    vec![
        word("id", "Edge id.", true),
        word("from", "Blocking item id.", true),
        word("to", "Blocked item id.", true),
        flag("retired", "Retired by a user or a module."),
    ]
}

fn edge_op(name: &str, summary: &str) -> ActionDescriptor {
    let out = vec![
        word("id", "Edge id.", true),
        flag("retired", "State after the call."),
        flag("changed", "False if it was already so."),
    ];
    mutating(action(
        name,
        summary,
        vec![word("id", "Edge id.", true)],
        out,
    ))
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let filters = vec![
        word("type", "Only this item type.", false),
        prop(
            "status",
            "Only this status.",
            false,
            Schema::Enum(
                ["active", "done", "deleted", "unknown"]
                    .map(String::from)
                    .into(),
            ),
        ),
        prop(
            "recipient",
            "Only this recipient.",
            false,
            Schema::Enum(["pilot", "agent"].map(String::from).into()),
        ),
    ];
    let mut show = item_props();
    show.push(prop(
        "edges",
        "Edges in and out.",
        true,
        list(Schema::Object(edge_props())),
    ));
    vec![
        action(
            "arbitre.item.list",
            "Lists the items, oldest first.",
            filters,
            vec![
                prop("items", "Items.", true, list(Schema::Object(item_props()))),
                bad_props(),
            ],
        ),
        action(
            "arbitre.item.show",
            "Shows one item and its edges.",
            vec![word("id", "Item id.", true)],
            show,
        ),
        edge_op(
            "arbitre.item.edge.retire",
            "Retires a blocking edge; sources cannot bring it back.",
        ),
        edge_op(
            "arbitre.item.edge.restore",
            "Restores a retired blocking edge.",
        ),
    ]
}

fn opt<'a>(pairs: &mut Vec<(&'a str, Value)>, key: &'a str, v: &Option<String>) {
    if let Some(v) = v {
        pairs.push((key, Value::Str(v.clone())));
    }
}

fn row(
    i: &Item,
    items: &[Item],
    edges: &[Edge],
    ok: &BTreeSet<String>,
    now: u64,
) -> Vec<(&'static str, Value)> {
    let s = |x: &str| Value::Str(x.into());
    let shown = match status(i, None, now) {
        arbitre_core::ItemStatus::Stored(st) => st.as_str(),
        arbitre_core::ItemStatus::Unknown => "unknown",
    };
    let mut r = vec![
        ("id", s(&i.id)),
        ("title", s(&i.title)),
        ("type", s(i.kind.as_str())),
        ("stored_status", s(i.stored.as_str())),
        ("status", s(shown)),
        ("creator", s(&i.creator.as_text())),
        ("recipient", s(i.recipient.as_str())),
        ("playable", Value::Bool(ok.contains(&i.id))),
        ("unblocks", Value::Int(unblocks(items, edges, &i.id) as i64)),
        (
            "unblocks_direct",
            Value::Int(unblocks_direct(items, edges, &i.id) as i64),
        ),
    ];
    opt(&mut r, "origin_object", &i.origin_object);
    opt(&mut r, "parent", &i.parent);
    opt(&mut r, "due", &i.due);
    r
}

fn bad(bad: Vec<BadRecord>) -> Value {
    let one = |b: BadRecord| {
        object([
            ("record", Value::Str(b.record.id)),
            ("reason", Value::Str(b.reason)),
        ])
    };
    Value::List(bad.into_iter().map(one).collect())
}

/// Items, edges, and the records that do not decode.
type Piles = (Vec<Item>, Vec<Edge>, Vec<BadRecord>);

fn piles(env: &Env<'_>) -> Result<Piles, ActionError> {
    let (items, mut broken) = wait(read_items(env.store))?;
    let (edges, bad_edges) = wait(read_edges(env.store))?;
    broken.extend(bad_edges);
    Ok((items, edges, broken))
}

fn list_items(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let (items, edges, broken) = piles(env)?;
    let kind = text(input, "type");
    if let Some(k) = kind.filter(|k| arbitre_core::ItemType::parse(k).is_none()) {
        return Err(ActionError::refusal(
            "item_invalid",
            format!("unknown type {k:?}"),
        ));
    }
    let now = env.clock.now();
    let ok = playable(&items, &edges);
    let rows = items
        .iter()
        .map(|i| row(i, &items, &edges, &ok, now))
        .filter(|r| {
            let is = |key: &str, want: Option<&str>| {
                want.is_none_or(|w| {
                    r.iter()
                        .any(|(k, v)| *k == key && *v == Value::Str(w.into()))
                })
            };
            is("type", kind)
                && is("status", text(input, "status"))
                && is("recipient", text(input, "recipient"))
        })
        .map(object)
        .collect();
    Ok(object([
        ("items", Value::List(rows)),
        ("bad_records", bad(broken)),
    ]))
}

fn show(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let id = text(input, "id").expect("id is required");
    let (items, edges, _) = piles(env)?;
    let item = items
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| ActionError::refusal("item_not_found", format!("no item {id}")))?;
    let mut r = row(
        item,
        &items,
        &edges,
        &playable(&items, &edges),
        env.clock.now(),
    );
    let touching = edges
        .iter()
        .filter(|e| e.from == id || e.to == id)
        .map(|e| {
            object([
                ("id", Value::Str(e.id.clone())),
                ("from", Value::Str(e.from.clone())),
                ("to", Value::Str(e.to.clone())),
                ("retired", Value::Bool(e.retired)),
            ])
        });
    r.push(("edges", Value::List(touching.collect())));
    Ok(object(r))
}

fn edge_change(input: &Value, env: &Env<'_>, retire: bool) -> Result<Value, ActionError> {
    let id = text(input, "id").expect("id is required").to_string();
    let op = if retire {
        ItemOp::RetireEdge { id: id.clone() }
    } else {
        ItemOp::RestoreEdge { id: id.clone() }
    };
    let writes = wait_apply(env, op)?;
    Ok(object([
        ("id", Value::Str(id)),
        ("retired", Value::Bool(retire)),
        ("changed", Value::Bool(!writes.is_empty())),
    ]))
}

fn wait_apply(env: &Env<'_>, op: ItemOp) -> Result<Vec<arbitre_core::Write>, ActionError> {
    let ops = [op];
    let fut = apply_items(
        env.store,
        env.clock,
        env.author,
        Actor::Foundation,
        vec![],
        &ops,
        &[],
    );
    crate::store::block_on(fut)?.map_err(map_item)
}

pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    match name {
        "arbitre.item.list" => list_items(&input, env),
        "arbitre.item.show" => show(&input, env),
        "arbitre.item.edge.retire" => edge_change(&input, env, true),
        _ => edge_change(&input, env, false),
    }
}
