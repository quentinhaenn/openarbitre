//! Foundation `arbitre.item.*` actions: read the piles, retire and restore edges
//! (ST-A1 specs RG-STA1-1.3, 1.6, 5.1, 5.2).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use arbitre_core::{
    ActionDescriptor, ActionError, Actor, BadRecord, Edge, Item, ItemOp, ItemStatus, ModuleStore,
    Property, Recipient, Schema, StoredStatus, Value, apply_items, playable, read_edges,
    read_items, status, unblocks, unblocks_direct,
};

use arbitre_memory::membership::Request;
use arbitre_memory::ops;

use super::item_project::{Fact, resolve};
use super::memory::same_dir;
use super::{Env, action, enabled, ids, list, mutating, object, prop, string, text};
use crate::modules::agents::session_facts;
use crate::store::{block_on, map_item, wait};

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

fn where_props() -> Vec<Property> {
    let mut props = item_props();
    props.push(flag("waiting_pilot", "Active and addressed to the pilot."));
    props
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
        action(
            "arbitre.item.where",
            "Where were we: the active and the unknown items, the pilot's first, then oldest first.",
            vec![],
            vec![
                prop("items", "Items.", true, list(Schema::Object(where_props()))),
                prop(
                    "counts",
                    "How many of each.",
                    true,
                    Schema::Object(vec![
                        count("waiting_pilot", "Active items waiting for the pilot."),
                        count("active", "Active items."),
                        count("unknown", "Items whose source was not read in time."),
                    ]),
                ),
            ],
        ),
        action(
            "arbitre.item.project",
            "Project and environment of each item: the stored project, else the one of its agent's repository; the environment is read from the project.",
            vec![],
            vec![prop(
                "items",
                "Items not deleted, by id.",
                true,
                list(Schema::Object(vec![
                    word("id", "Item id.", true),
                    word("project", "Project name, empty for none.", true),
                    word(
                        "environment",
                        "Environment of the project, empty for none.",
                        true,
                    ),
                    word("basis", "set, proven, declared or none.", true),
                    flag("project_unknown", "The stored project no longer exists."),
                ])),
            )],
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

/// RG-ST38b-5.1: the same reading as `list`, only what is not finished (INV-ST38b-10): active or
/// unknown, never done or deleted; the pilot's first, the order of the pile kept.
fn where_of(items: &[Item], edges: &[Edge], now: u64) -> Value {
    let ok = playable(items, edges);
    let mut rows = Vec::new();
    let (mut waiting, mut active, mut unknown) = (0, 0, 0);
    for i in items {
        let live = match status(i, None, now) {
            ItemStatus::Stored(StoredStatus::Active) => true,
            ItemStatus::Unknown => false,
            ItemStatus::Stored(_) => continue,
        };
        let mine = live && i.recipient == Recipient::Pilot;
        let (a, u, w) = (live as i64, !live as i64, mine as i64);
        (active, unknown, waiting) = (active + a, unknown + u, waiting + w);
        let mut r = row(i, items, edges, &ok, now);
        r.push(("waiting_pilot", Value::Bool(mine)));
        rows.push((mine, r));
    }
    rows.sort_by_key(|(mine, _)| !mine);
    let rows = rows.into_iter().map(|(_, r)| object(r)).collect();
    let counts = object([
        ("waiting_pilot", Value::Int(waiting)),
        ("active", Value::Int(active)),
        ("unknown", Value::Int(unknown)),
    ]);
    object([("items", Value::List(rows)), ("counts", counts)])
}

fn where_were_we(env: &Env<'_>) -> Result<Value, ActionError> {
    let (items, edges, _) = piles(env)?;
    Ok(where_of(&items, &edges, env.clock.now()))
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

/// The facts of every item that is not deleted: stored project, gesture and its session's repo.
fn project_facts(env: &Env<'_>) -> Result<Vec<Fact>, ActionError> {
    let (items, _) = wait(read_items(env.store))?;
    let plan = ModuleStore::new(env.store, "plan", env.author, env.clock);
    let stored: BTreeMap<String, String> = wait(plan.records("item"))?
        .into_iter()
        .filter_map(|(id, st)| Some((id, arbitre_plan::project_of(&st)?)))
        .collect();
    let mut gestures = BTreeMap::new();
    if ids(env.modules).contains(&"agents") && enabled(env.store, env.modules)?.contains("agents") {
        let view = ModuleStore::new(env.store, "agents", env.author, env.clock);
        let sessions = block_on(session_facts(&view, env.clock.now()))??;
        for (id, st) in wait(view.records("gesture"))? {
            let t = |k: &str| st.text(k).unwrap_or_default();
            let named = sessions.iter().find(|s| s.id == t("session"));
            let request = Request {
                id: id.clone(),
                verified: t("verified") == "1",
                session_repo: named.map(|s| s.repo.clone()),
                declared_repo: t("repo"),
            };
            gestures.insert(id, request);
        }
    }
    Ok(items
        .into_iter()
        .filter(|i| i.stored != StoredStatus::Deleted)
        .map(|i| Fact {
            stored: stored.get(&i.id).cloned(),
            gesture: gestures.remove(&i.id),
            id: i.id,
        })
        .collect())
}

fn item_project(env: &Env<'_>) -> Result<Value, ActionError> {
    let facts = project_facts(env)?;
    let projects = wait(ops::projects(env.store))?;
    // One canonical-path check per distinct pair of texts.
    let seen = RefCell::new(BTreeMap::new());
    let same = |a: &str, b: &str| {
        *seen
            .borrow_mut()
            .entry((a.to_string(), b.to_string()))
            .or_insert_with(|| same_dir(a, b))
    };
    let rows = resolve(&facts, &projects, &same).into_iter().map(|r| {
        object([
            ("id", Value::Str(r.id)),
            ("project", Value::Str(r.project)),
            ("environment", Value::Str(r.environment)),
            ("basis", Value::Str(r.basis.into())),
            ("project_unknown", Value::Bool(r.unknown)),
        ])
    });
    Ok(object([("items", Value::List(rows.collect()))]))
}

/// The environment of each item whose project is known (ST-15b); `None` when the store cannot
/// be read. Opens the store itself: the plan module holds no handle on it.
pub fn item_environments(_ids: &[String]) -> Option<BTreeMap<String, String>> {
    let path = crate::modules::agents::store_path().ok()?;
    let store = crate::store::open_existing(&path).ok()??;
    let modules = crate::modules::all();
    let clock = crate::clock::SystemClock;
    let env = Env {
        store: &store,
        clock: &clock,
        author: arbitre_core::Author::CliUser,
        modules: &modules,
        #[cfg(feature = "test-actions")]
        caller: None,
        principal: arbitre_core::Principal::LocalCli,
    };
    let facts = project_facts(&env).ok()?;
    let projects = wait(ops::projects(&store)).ok()?;
    let seen = RefCell::new(BTreeMap::new());
    let same = |a: &str, b: &str| {
        *seen
            .borrow_mut()
            .entry((a.to_string(), b.to_string()))
            .or_insert_with(|| same_dir(a, b))
    };
    let rows = resolve(&facts, &projects, &same);
    Some(
        (rows.into_iter())
            .filter(|r| !r.environment.is_empty())
            .map(|r| (r.id, r.environment))
            .collect(),
    )
}

pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    match name {
        "arbitre.item.project" => item_project(env),
        "arbitre.item.list" => list_items(&input, env),
        "arbitre.item.show" => show(&input, env),
        "arbitre.item.where" => where_were_we(env),
        "arbitre.item.edge.retire" => edge_change(&input, env, true),
        _ => edge_change(&input, env, false),
    }
}

#[cfg(test)]
mod tests {
    use arbitre_core::{Creator, DeviceId, Stamp};
    use proptest::prelude::*;

    use super::*;

    fn item(n: u64, stored: StoredStatus, to: Recipient, creator: Creator) -> Item {
        Item {
            id: format!("i-{n}"),
            created: Stamp {
                l: n,
                c: 0,
                a: DeviceId::from_u128(1),
            },
            via: None,
            title: format!("t{n}"),
            kind: arbitre_core::ItemType::Gesture,
            stored,
            creator,
            origin_object: None,
            recipient: to,
            parent: None,
            due: None,
            options: vec![],
            chosen: None,
        }
    }

    fn ids(v: &Value) -> Vec<String> {
        let Value::Object(o) = v else {
            panic!("object")
        };
        let Some(Value::List(rows)) = o.get("items") else {
            panic!("items")
        };
        rows.iter()
            .map(|r| text(r, "id").expect("id").to_string())
            .collect()
    }

    fn counts(v: &Value) -> [i64; 3] {
        let Value::Object(o) = v else {
            panic!("object")
        };
        let Some(Value::Object(c)) = o.get("counts") else {
            panic!("counts")
        };
        ["waiting_pilot", "active", "unknown"].map(|k| match c.get(k) {
            Some(Value::Int(n)) => *n,
            other => panic!("{k}: {other:?}"),
        })
    }

    #[test]
    fn mixed_piles_give_the_unfinished_ones_the_pilots_first_rows_68_69() {
        use StoredStatus::{Active, Deleted, Done};
        let m = || Creator::Module("m".into());
        let source = || Creator::Source("s".into());
        let items = [
            item(1, Done, Recipient::Pilot, m()),
            item(2, Active, Recipient::Agent, m()),
            item(3, Active, Recipient::Pilot, m()),
            item(4, Deleted, Recipient::Pilot, m()),
            item(5, Active, Recipient::Pilot, source()),
            item(6, Active, Recipient::Pilot, m()),
            item(7, Done, Recipient::Agent, m()),
        ];
        let out = where_of(&items, &[], 1_000);
        // the pilot's active ones first (3, 6), then the others oldest first (2, 5 unknown)
        assert_eq!(ids(&out), ["i-3", "i-6", "i-2", "i-5"]);
        assert_eq!(counts(&out), [2, 3, 1]);
        let empty = where_of(&items[..1], &[], 1_000);
        assert_eq!((ids(&empty), counts(&empty)), (vec![], [0, 0, 0]));
        assert_eq!(counts(&where_of(&[], &[], 1)), [0, 0, 0]);
    }

    proptest! {
        #[test]
        fn never_a_done_or_deleted_item_and_always_every_unfinished_one(
            piles in proptest::collection::vec((0u8..3, any::<bool>(), 0u8..2), 0..30),
        ) {
            let items: Vec<Item> = piles
                .iter()
                .enumerate()
                .map(|(n, (st, pilot, who))| {
                    let stored = [StoredStatus::Active, StoredStatus::Done, StoredStatus::Deleted][*st as usize];
                    let to = if *pilot { Recipient::Pilot } else { Recipient::Agent };
                    let by = if *who == 0 { Creator::Module("m".into()) } else { Creator::Source("s".into()) };
                    item(n as u64, stored, to, by)
                })
                .collect();
            let out = where_of(&items, &[], 5);
            let want: BTreeSet<String> = items
                .iter()
                .filter(|i| i.stored == StoredStatus::Active)
                .map(|i| i.id.clone())
                .collect();
            let got = ids(&out);
            prop_assert_eq!(got.iter().cloned().collect::<BTreeSet<_>>(), want);
            prop_assert_eq!(got.len(), items.iter().filter(|i| i.stored == StoredStatus::Active).count());
            let [w, a, u] = counts(&out);
            prop_assert_eq!(a + u, got.len() as i64);
            prop_assert!(w <= a);
        }
    }
}
