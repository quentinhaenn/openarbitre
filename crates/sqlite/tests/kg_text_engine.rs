//! The text engine of the index (trigram, short words, diacritics, stems, pages, rebuild) on
//! `kg-node` records. Ported from `index.rs` (ST-41, ST-108) when the v1 records went (ST-123).
#[path = "support/common.rs"]
mod common;
#[path = "support/full_vfs.rs"]
#[allow(dead_code)]
mod full_vfs;

use arbitre_core::{
    Author, Change, Hit, LocalChange, RecordId, Store, TextIndex, TextQuery, Value, encode, kg,
    ready,
};
use arbitre_sqlite::{Options, SqliteStore};
use common::{fresh_dir, open};
use full_vfs::FullVfs;
use proptest::prelude::*;
use rusqlite::Connection;

const P: &str = "[\"p\",\"employer\"]";
const Q: &str = "[\"q\",\"personal\"]";

fn field(cat: &str, id: &str, name: &str, v: &Value) -> LocalChange {
    LocalChange {
        record: RecordId {
            module: "arbitre".into(),
            category: cat.into(),
            id: id.into(),
        },
        change: Change::field(name, encode(v).as_bytes()),
        author: Author::System,
    }
}

fn node(id: &str, statement: &str, scope: &str) -> Vec<LocalChange> {
    vec![
        field(kg::NODE, id, kg::CLASS, &Value::Str("decision".into())),
        field(
            kg::NODE,
            id,
            kg::SCOPE,
            &arbitre_core::decode(scope).unwrap(),
        ),
        field(kg::NODE, id, "statement", &Value::Str(statement.into())),
    ]
}

fn put(s: &SqliteStore, id: &str, statement: &str, scope: &str) {
    ready(s.apply_local(1, &node(id, statement, scope))).expect("put");
}

/// Withdraws (`true`) or restores (`false`) `id` with a new trace `t`.
fn mark(s: &SqliteStore, id: &str, t: &str, withdrawn: bool) {
    let b = [
        field(kg::TRACE, t, kg::NODE_OF, &Value::Str(id.into())),
        field(kg::TRACE, t, kg::WITHDRAWN, &Value::Bool(withdrawn)),
    ];
    ready(s.apply_local(2, &b)).expect("mark");
}

fn find(
    s: &SqliteStore,
    partition: &str,
    text: &str,
    incl: bool,
    limit: usize,
    after: Option<&Hit>,
) -> Vec<Hit> {
    let q = TextQuery {
        partition,
        text,
        include_withdrawn: incl,
        limit,
        after,
    };
    ready(s.search(&q)).expect("search")
}

fn ids(hits: &[Hit]) -> Vec<&str> {
    hits.iter().map(|h| h.id.as_str()).collect()
}

fn sorted(hits: Vec<Hit>) -> Vec<String> {
    let mut v: Vec<String> = hits.into_iter().map(|h| h.id).collect();
    v.sort();
    v
}

fn store(tag: &str) -> SqliteStore {
    open(&fresh_dir(tag).join("s.db"))
}

#[test]
fn trigram_fts5_is_in_the_bundled_build() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE VIRTUAL TABLE t USING fts5(x, tokenize = 'trigram remove_diacritics 1')",
    )
    .expect("FTS5 with the trigram tokenizer");
}

#[test]
fn a_word_variant_and_an_accent_still_find_the_statement() {
    let s = store("e-variants");
    put(&s, "a", "Il faut authentifier chaque appel", P);
    put(&s, "b", "Règle de sécurité du dépôt", P);
    put(&s, "c", "Rien à voir", P);
    assert_eq!(
        ids(&find(&s, P, "authentification", false, 20, None)),
        ["a"]
    );
    assert_eq!(ids(&find(&s, P, "securite", false, 20, None)), ["b"]);
    assert_eq!(ids(&find(&s, P, "SÉCURITÉ", false, 20, None)), ["b"]);
    assert!(find(&s, P, "introuvable", false, 20, None).is_empty());
}

#[test]
fn another_partition_never_leaks() {
    let s = store("e-partition");
    put(&s, "a", "shared word here", P);
    put(&s, "b", "shared word there", Q);
    assert_eq!(ids(&find(&s, P, "shared", false, 20, None)), ["a"]);
    assert_eq!(ids(&find(&s, Q, "shared", false, 20, None)), ["b"]);
    assert_eq!(ids(&find(&s, Q, "sh", false, 20, None)), ["b"], "scan too");
}

#[test]
fn withdrawn_is_hidden_unless_asked_and_restore_brings_it_back() {
    let s = store("e-withdrawn");
    put(&s, "a", "visible fact", P);
    put(&s, "b", "hidden fact", P);
    mark(&s, "b", "t1", true);
    assert_eq!(ids(&find(&s, P, "fact", false, 20, None)), ["a"]);
    assert_eq!(sorted(find(&s, P, "fact", true, 20, None)), ["a", "b"]);
    mark(&s, "b", "t2", false);
    assert_eq!(sorted(find(&s, P, "fact", false, 20, None)), ["a", "b"]);
}

#[test]
fn short_words_are_answered_by_a_bounded_scan() {
    let s = store("e-short");
    for i in 0..30 {
        put(&s, &format!("k{i:02}"), &format!("a note {i}"), P);
    }
    put(&s, "zz", "xyz only", P);
    let hits = find(&s, P, "a", false, 20, None);
    assert_eq!(hits.len(), 20);
    assert_eq!(hits[0].id, "k00");
    assert_eq!(ids(&find(&s, P, "xy", false, 20, None)), ["zz"]);
    assert_eq!(
        find(&s, P, "", false, 5, None).len(),
        5,
        "no words lists the partition"
    );
}

fn crowd(tag: &str, n: usize) -> SqliteStore {
    let s = store(tag);
    for i in 0..n {
        put(
            &s,
            &format!("k{i:02}"),
            &format!("common {}", "pad ".repeat(i % 4)),
            P,
        );
    }
    s
}

fn pages(s: &SqliteStore, size: usize) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut after: Option<Hit> = None;
    loop {
        let hits = find(s, P, "common", false, size, after.as_ref());
        if hits.is_empty() {
            return out;
        }
        after = hits.last().cloned();
        out.push(hits.into_iter().map(|h| h.id).collect());
    }
}

#[test]
fn forty_five_matches_page_twenty_twenty_five_without_gap_or_duplicate() {
    let s = crowd("e-pages", 45);
    let got = pages(&s, 20);
    assert_eq!(got.iter().map(Vec::len).collect::<Vec<_>>(), [20, 20, 5]);
    let mut all: Vec<_> = got.concat();
    all.sort();
    let want: Vec<String> = (0..45).map(|i| format!("k{i:02}")).collect();
    assert_eq!(all, want);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 12, failure_persistence: None, ..ProptestConfig::default() })]

    /// Any page size returns every match once, in the order of the first listing.
    #[test]
    fn pagination_is_stable_for_any_page_size(size in 1usize..=20) {
        let s = crowd("e-pages-prop", 30);
        let whole = find(&s, P, "common", false, 100, None);
        prop_assert_eq!(whole.len(), 30);
        let paged: Vec<String> = pages(&s, size).concat();
        prop_assert_eq!(paged, whole.into_iter().map(|h| h.id).collect::<Vec<_>>());
    }

    /// The index equals its rebuild after any sequence of add, withdraw, restore.
    #[test]
    fn the_index_equals_its_rebuild(ops in prop::collection::vec((0u8..3, 0usize..5), 1..25)) {
        let s = store("e-rebuild-prop");
        for (n, (op, k)) in ops.iter().enumerate() {
            let id = format!("k{k}");
            match op {
                0 => put(&s, &id, &format!("statement {n} énoncé"), if n % 2 == 0 { P } else { Q }),
                1 => mark(&s, &id, &format!("t{n}"), true),
                _ => mark(&s, &id, &format!("t{n}"), false),
            }
        }
        let live = s.indexed().unwrap();
        s.rebuild_index().unwrap();
        prop_assert_eq!(live, s.indexed().unwrap());
    }
}

#[test]
fn the_entry_carries_scope_withdrawal_and_text() {
    let s = store("e-entry");
    put(&s, "a", "Hello", P);
    mark(&s, "a", "t1", true);
    assert_eq!(
        s.indexed().unwrap(),
        [("a".to_string(), P.to_string(), true, "Hello".to_string())]
    );
}

#[test]
fn a_record_that_is_not_a_node_is_not_indexed() {
    let s = store("e-plain");
    ready(s.apply_local(
        1,
        &[field("item", "g", "title", &Value::Str("a gesture".into()))],
    ))
    .unwrap();
    assert!(s.indexed().unwrap().is_empty());
}

#[test]
fn an_old_index_version_is_dropped_and_the_new_one_filled_from_the_log() {
    let path = fresh_dir("e-version").join("s.db");
    {
        let s = open(&path);
        put(&s, "a", "kept in the log", P);
    }
    {
        let raw = Connection::open(&path).unwrap();
        raw.execute_batch(
            "DROP TABLE index_knowledge_v2; CREATE VIRTUAL TABLE index_knowledge_v0 USING fts5(x)",
        )
        .unwrap();
    }
    let s = open(&path);
    assert_eq!(ids(&find(&s, P, "log", false, 20, None)), ["a"]);
    let raw = Connection::open(&path).unwrap();
    let old: i64 = raw
        .query_row("SELECT count(*) FROM sqlite_schema WHERE name LIKE 'index\\_knowledge\\_v0%' ESCAPE '\\'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(old, 0);
}

#[test]
fn v1_index_data_is_dropped_and_only_kg_nodes_are_searchable() {
    let path = fresh_dir("e-v1-inert").join("s.db");
    {
        let s = open(&path);
        put(&s, "a", "kept in the log", P);
        ready(s.apply_local(
            3,
            &[field(
                "knowledge",
                "k1",
                "statement",
                &Value::Str("legacy log entry".into()),
            )],
        ))
        .unwrap();
    }
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "DROP TABLE IF EXISTS index_knowledge_v2;
             DROP TABLE IF EXISTS index_knowledge_v1;
             CREATE VIRTUAL TABLE index_knowledge_v1 USING fts5(
                 text, id UNINDEXED, partition UNINDEXED, withdrawn UNINDEXED,
                 tokenize = 'trigram remove_diacritics 1');
             INSERT INTO index_knowledge_v1 (text, id, partition, withdrawn)
                 VALUES ('legacy log entry', 'k1', '[\"p\",\"employer\"]', 0);
             CREATE TABLE index_facet_v1 (x);
             CREATE TABLE index_facet_v2 (x);",
        )
        .unwrap();
    let s = open(&path);
    assert_eq!(
        ids(&find(&s, P, "legacy", false, 20, None)),
        Vec::<&str>::new()
    );
    assert_eq!(ids(&find(&s, P, "log", false, 20, None)), ["a"]);
    let count = |like: &str| -> i64 {
        Connection::open(&path)
            .unwrap()
            .query_row(
                &format!("SELECT count(*) FROM sqlite_schema WHERE name LIKE '{like}' ESCAPE '\\'"),
                [],
                |r| r.get(0),
            )
            .unwrap()
    };
    assert_eq!(count("index\\_facet\\_v%"), 0, "facet tables");
    assert_eq!(count("index\\_knowledge\\_v1%"), 0, "the v1 text table");
}

#[test]
fn reopening_a_store_with_an_index_is_not_a_layout_damage() {
    let path = fresh_dir("e-reopen").join("s.db");
    drop(open(&path));
    let s = SqliteStore::open(&path, &Options::default()).expect("second open");
    s.check_all().expect("check");
}

#[test]
fn a_failed_write_leaves_the_log_and_the_index_in_step() {
    let vfs = FullVfs::register("kg-index");
    let path = fresh_dir("e-full").join("s.db");
    let s = SqliteStore::open(&path, &vfs.options()).unwrap();
    put(&s, "a", "first fact", P);
    let before = (
        s.indexed().unwrap(),
        ready(s.writes_since(arbitre_core::Position(0))).unwrap(),
    );
    vfs.set_budget(0);
    assert!(ready(s.apply_local(5, &node("b", "second fact", P))).is_err());
    vfs.unlimited();
    let after = (
        s.indexed().unwrap(),
        ready(s.writes_since(arbitre_core::Position(0))).unwrap(),
    );
    assert_eq!(before, after);
    assert_eq!(ids(&find(&s, P, "fact", false, 20, None)), ["a"]);
}

/// Words under 3 characters only: any of them matches.
#[test]
fn short_words_only_match_any() {
    let s = store("e-short-or");
    put(&s, "a", "ai", P);
    put(&s, "b", "Quiet zone", P);
    put(&s, "c", "Goal", P);
    assert_eq!(ids(&find(&s, P, "go ai", false, 20, None)), ["a", "c"]);
}

/// Stored text and query are lowercased by the same function.
#[test]
fn unicode_lowercase_matches() {
    let s = store("e-unicode");
    let upper_e = char::from_u32(0xC9).unwrap().to_string();
    let lower_e = char::from_u32(0xE9).unwrap().to_string();
    let upper_a = char::from_u32(0xC0).unwrap().to_string();
    let lower_a = char::from_u32(0xE0).unwrap().to_string();
    put(&s, "a", &format!("{upper_e}cole"), P);
    put(&s, "b", &format!("{upper_a} la carte"), P);
    assert_eq!(ids(&find(&s, P, &lower_e, false, 20, None)), ["a"]);
    assert_eq!(ids(&find(&s, P, &upper_e, false, 20, None)), ["a"]);
    assert_eq!(ids(&find(&s, P, &lower_a, false, 20, None)), ["b"]);
}

/// A short word next to a long one is ignored: by design.
#[test]
fn short_word_ignored_next_to_long() {
    let s = store("e-short-ignored");
    put(&s, "a", "auth token", P);
    put(&s, "b", "go only", P);
    assert_eq!(ids(&find(&s, P, "go auth", false, 20, None)), ["a"]);
}

/// Pagination by `after` on the scan path.
#[test]
fn scan_pagination_after() {
    let s = store("e-short-pages");
    for (id, title) in [
        ("k0", "ai"),
        ("k1", "go"),
        ("k2", "ai"),
        ("k3", "go"),
        ("k4", "ai"),
    ] {
        put(&s, id, title, P);
    }
    let p1 = find(&s, P, "go ai", false, 2, None);
    assert_eq!(ids(&p1), ["k0", "k1"]);
    let p2 = find(&s, P, "go ai", false, 2, p1.last());
    assert_eq!(ids(&p2), ["k2", "k3"]);
    let p3 = find(&s, P, "go ai", false, 2, p2.last());
    assert_eq!(ids(&p3), ["k4"]);
}

#[test]
fn scan_no_match_is_empty() {
    let s = store("e-short-none");
    put(&s, "a", "ai", P);
    assert!(find(&s, P, "zq xj", false, 20, None).is_empty());
}

/// FTS path: Unicode query and OR of long words.
#[test]
fn fts_path_unicode_and_or() {
    let s = store("e-fts-or");
    let upper_e = char::from_u32(0xC9).unwrap();
    let lower_e = char::from_u32(0xE9).unwrap();
    put(&s, "a", &format!("{upper_e}cole auth"), P);
    put(&s, "b", "zebra only", P);
    let q = format!("{lower_e}cole");
    assert_eq!(ids(&find(&s, P, &q, false, 20, None)), ["a"]);
    assert_eq!(ids(&find(&s, P, "auth nothing", false, 20, None)), ["a"]);
    assert_eq!(
        sorted(find(&s, P, "auth zebra", false, 20, None)),
        ["a", "b"]
    );
}
