//! The facet index behind `RecordIndex` (ST-62): lookups, rebuild equals upkeep, created at open.
#[path = "support/common.rs"]
mod common;

use arbitre_core::{
    Author, Change, FACETS, LocalChange, RecordId, RecordIndex, Store, Value, encode, ready,
};
use arbitre_sqlite::SqliteStore;
use common::{fresh_dir, open};
use proptest::prelude::*;
use rusqlite::Connection;

fn store(name: &str) -> SqliteStore {
    open(&fresh_dir(name).join("s.db"))
}

fn rec(category: &str, id: &str) -> RecordId {
    RecordId {
        module: "arbitre".into(),
        category: category.into(),
        id: id.into(),
    }
}

fn put(category: &str, id: &str, field: &str, v: &Value) -> LocalChange {
    LocalChange {
        record: rec(category, id),
        change: Change::field(field, encode(v).as_bytes()),
        author: Author::System,
    }
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn edge(st: &SqliteStore, id: &str, name: &str, from: &str, to: &str) {
    let b = [
        put("knowledge-edge", id, "name", &s(name)),
        put("knowledge-edge", id, "from", &s(from)),
        put("knowledge-edge", id, "to", &s(to)),
    ];
    ready(st.apply_local(1, &b)).unwrap();
}

fn ids(st: &SqliteStore, facet: usize, key: &str) -> Vec<String> {
    ready(st.lookup(&FACETS[facet], key))
        .unwrap()
        .into_iter()
        .map(|(r, _)| r.id)
        .collect()
}

#[test]
fn edges_are_found_by_end_and_by_name_in_normal_form() {
    let st = store("facet-edges");
    edge(&st, "e1", "Depends  On", "a", "b");
    edge(&st, "e2", "kind_of", "a", "Big Trap");
    edge(&st, "e3", "kind_of", "c", "b");
    assert_eq!(ids(&st, 0, "a"), ["e1", "e2"], "from");
    assert_eq!(ids(&st, 1, "b"), ["e1", "e3"], "to");
    assert_eq!(ids(&st, 2, "big trap"), ["e2"], "to, normal form");
    assert_eq!(ids(&st, 3, "depends on"), ["e1"], "name, normal form");
    assert!(
        ids(&st, 3, "Depends  On").is_empty(),
        "the key is already normal"
    );
}

#[test]
fn knowledge_is_found_by_each_kind_and_attestations_by_knowledge() {
    let st = store("facet-kinds");
    let kinds = Value::List(vec![s("Debt "), s("finding")]);
    ready(st.apply_local(1, &[put("knowledge", "k", "kinds", &kinds)])).unwrap();
    ready(st.apply_local(1, &[put("attestation", "t1", "knowledge_id", &s("k"))])).unwrap();
    assert_eq!(ids(&st, 5, "debt"), ["k"]);
    assert_eq!(ids(&st, 5, "finding"), ["k"]);
    assert_eq!(ids(&st, 4, "k"), ["t1"]);
    assert!(ids(&st, 4, "other").is_empty());
}

#[test]
fn a_changed_field_moves_the_record_to_its_new_key() {
    let st = store("facet-move");
    edge(&st, "e1", "depends_on", "a", "b");
    ready(st.apply_local(2, &[put("knowledge-edge", "e1", "from", &s("z"))])).unwrap();
    assert!(ids(&st, 0, "a").is_empty());
    assert_eq!(ids(&st, 0, "z"), ["e1"]);
}

#[test]
fn a_deleted_record_is_not_found() {
    let st = store("facet-delete");
    edge(&st, "e1", "depends_on", "a", "b");
    let del = LocalChange {
        record: rec("knowledge-edge", "e1"),
        change: Change::Delete,
        author: Author::System,
    };
    ready(st.apply_local(2, &[del])).unwrap();
    assert!(ids(&st, 0, "a").is_empty());
}

#[test]
fn other_modules_and_categories_are_not_indexed() {
    let st = store("facet-other");
    ready(st.apply_local(1, &[put("item", "i", "from", &s("a"))])).unwrap();
    assert!(st.facets().unwrap().is_empty());
}

#[test]
fn a_store_opened_without_the_table_fills_it_from_the_log() {
    let dir = fresh_dir("facet-legacy");
    let path = dir.join("s.db");
    {
        let st = open(&path);
        edge(&st, "e1", "depends_on", "a", "b");
    }
    Connection::open(&path)
        .unwrap()
        .execute_batch("DROP TABLE index_facet_v1")
        .unwrap();
    let st = open(&path);
    assert_eq!(ids(&st, 0, "a"), ["e1"]);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 12, failure_persistence: None, ..ProptestConfig::default() })]

    /// The table kept by the writes equals its rebuild from the log.
    #[test]
    fn the_facet_index_equals_its_rebuild(ops in prop::collection::vec((0u8..4, 0usize..4, 0usize..3), 1..25)) {
        let st = store("facet-rebuild-prop");
        for (op, k, v) in ops {
            let id = format!("e{k}");
            let val = format!("v{v}");
            match op {
                0 => edge(&st, &id, &format!("N {v}"), &val, "t"),
                1 => ready(st.apply_local(2, &[put("knowledge-edge", &id, "from", &s(&val))])).map(|_| ()).unwrap(),
                2 => ready(st.apply_local(2, &[put("attestation", &id, "knowledge_id", &s(&val))])).map(|_| ()).unwrap(),
                _ => ready(st.apply_local(3, &[LocalChange { record: rec("knowledge-edge", &id), change: Change::Delete, author: Author::System }])).map(|_| ()).unwrap(),
            }
        }
        let live = st.facets().unwrap();
        st.rebuild_facets().unwrap();
        prop_assert_eq!(live, st.facets().unwrap());
    }
}
