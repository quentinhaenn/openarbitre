//! ST-121 T-5 red test: the text index covers the statements of `kg-node` records, by scope
//! partition, withdrawn nodes hidden (`kg-traversal.md` 6). Locked.
#[path = "support/common.rs"]
mod common;

use arbitre_core::{
    Author, Change, LocalChange, RecordId, Store, TextIndex, TextQuery, Value, encode, kg, ready,
};
use common::{fresh_dir, open};

const P: &str = r#"["employer","P"]"#;

fn put(out: &mut Vec<LocalChange>, cat: &str, id: &str, field: &str, v: Value) {
    out.push(LocalChange {
        record: RecordId {
            module: "arbitre".into(),
            category: cat.into(),
            id: id.into(),
        },
        change: Change::field(field, encode(&v).as_bytes()),
        author: Author::System,
    });
}

fn node(id: &str, scope: &str, statement: &str) -> Vec<LocalChange> {
    let mut out = vec![];
    put(
        &mut out,
        kg::NODE,
        id,
        kg::CLASS,
        Value::Str("decision".into()),
    );
    put(
        &mut out,
        kg::NODE,
        id,
        kg::SCOPE,
        arbitre_core::decode(scope).unwrap(),
    );
    put(
        &mut out,
        kg::NODE,
        id,
        "statement",
        Value::Str(statement.into()),
    );
    out
}

fn hits(
    st: &arbitre_sqlite::SqliteStore,
    partition: &str,
    text: &str,
    withdrawn: bool,
) -> Vec<String> {
    let q = TextQuery {
        partition,
        text,
        include_withdrawn: withdrawn,
        limit: 10,
        after: None,
    };
    ready(st.search(&q))
        .unwrap()
        .into_iter()
        .map(|h| h.id)
        .collect()
}

#[test]
fn statements_are_searchable_in_their_scope() {
    let st = open(&fresh_dir("kg-text").join("store.db"));
    let mut b = node("a", P, "read git trees in memory");
    b.extend(node("e", r#"["employer"]"#, "memory budget per session"));
    ready(st.apply_local(1_000, &b)).unwrap();
    assert_eq!(hits(&st, P, "trees", false), ["a"]);
    assert!(hits(&st, P, "budget", false).is_empty(), "another scope");
    assert_eq!(hits(&st, r#"["employer"]"#, "budget", false), ["e"]);

    let mut t = vec![];
    put(&mut t, kg::TRACE, "t1", kg::NODE_OF, Value::Str("a".into()));
    put(&mut t, kg::TRACE, "t1", kg::WITHDRAWN, Value::Bool(true));
    ready(st.apply_local(2_000, &t)).unwrap();
    assert!(hits(&st, P, "trees", false).is_empty(), "withdrawn");
    assert_eq!(hits(&st, P, "trees", true), ["a"]);
}
