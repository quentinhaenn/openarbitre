//! Test planting of the `story_task` and `story_plan` records (ST-197 RG-197-1, RG-197-23).

use anvil_agents::key;
use anvil_core::{Author, Change, ModuleStore, SimClock};
use anvil_sqlite::SqliteStore;
use sha2::{Digest, Sha256};

use crate::store::block_on;

fn apply(store: &SqliteStore, category: &str, project: &str, id: &str, fields: &[(&str, &str)]) {
    let clock = SimClock::new(1);
    let view = ModuleStore::new(store, "agents", Author::UiUser, &clock);
    let id = key::scoped(project, id);
    let w: Vec<(String, String, Change)> = fields
        .iter()
        .chain([&("project", project)])
        .map(|(k, v)| {
            let change = Change::field(k, v.as_bytes());
            (category.to_string(), id.clone(), change)
        })
        .collect();
    block_on(view.apply(&w)).unwrap().unwrap();
}

/// Task `task` of work item `story`, in position `order`; `set` overrides the fields of a new
/// `todo` task (`status`, `note`, `at` and `started` in ms, `pr`).
pub(crate) fn task(
    store: &SqliteStore,
    project: &str,
    story: &str,
    task: &str,
    order: u32,
    set: &[(&str, &str)],
) {
    let order = order.to_string();
    let mut fields = vec![
        ("story", story),
        ("task", task),
        ("order", order.as_str()),
        ("status", "todo"),
        ("note", ""),
        ("at", "0"),
        ("started", "0"),
        ("pr", "0"),
    ];
    for (k, v) in set {
        fields.retain(|(name, _)| name != k);
        fields.push((k, v));
    }
    apply(
        store,
        "story_task",
        project,
        &format!("{story}.{task}"),
        &fields,
    );
}

/// The plan record of `story`; `set` names `effort`, `delivery`, `watch`, `zone`.
pub(crate) fn plan(store: &SqliteStore, project: &str, story: &str, set: &[(&str, &str)]) {
    let fields = [&[("story", story)], set].concat();
    apply(store, "story_plan", project, story, &fields);
}

/// The task `task` of `story` dropped by a replan.
pub(crate) fn drop_task(store: &SqliteStore, project: &str, story: &str, task: &str) {
    let clock = SimClock::new(1);
    let view = ModuleStore::new(store, "agents", Author::UiUser, &clock);
    let id = key::scoped(project, &format!("{story}.{task}"));
    block_on(view.apply(&[("story_task".into(), id, Change::Delete)]))
        .unwrap()
        .unwrap();
}

/// Revision `n` of the `kind` document of `story`, written at `at` ms.
pub(crate) fn story_doc(
    store: &SqliteStore,
    project: &str,
    story: &str,
    kind: &str,
    n: u32,
    text: &str,
    at: u64,
) {
    let digest: String = Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let (n, at) = (n.to_string(), at.to_string());
    let fields = [
        ("story", story),
        ("kind", kind),
        ("n", n.as_str()),
        ("author", "s-1"),
        ("role", "planner"),
        ("at", at.as_str()),
        ("digest", digest.as_str()),
        ("text", text),
    ];
    apply(
        store,
        "story_doc",
        project,
        &format!("{story}.{kind}.{n}"),
        &fields,
    );
}
