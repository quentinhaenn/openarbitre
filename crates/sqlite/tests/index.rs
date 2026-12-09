//! The text index of the knowledge records (ST-41 T-3; PROP-ST41-2, 3, 4; matrix rows 12, 13, 15, 16, 19, 20).
#[path = "support/common.rs"]
mod common;
#[path = "support/full_vfs.rs"]
#[allow(dead_code)]
mod full_vfs;

use arbitre_core::{
    Author, Change, Hit, LocalChange, RecordId, Store, TextIndex, TextQuery, Value, encode, ready,
};
use arbitre_sqlite::{Options, SqliteStore};
use common::{fresh_dir, open};
use full_vfs::FullVfs;
use proptest::prelude::*;
use rusqlite::Connection;

const P: &str = "[\"p\",\"employer\"]";
const Q: &str = "[\"q\",\"personal\"]";

fn rec(category: &str, id: &str) -> RecordId {
    RecordId {
        module: "arbitre".into(),
        category: category.into(),
        id: id.into(),
    }
}

fn field(category: &str, id: &str, name: &str, v: &Value) -> LocalChange {
    LocalChange {
        record: rec(category, id),
        change: Change::field(name, encode(v).as_bytes()),
        author: Author::System,
    }
}

fn strs(xs: &[&str]) -> Value {
    Value::List(xs.iter().map(|x| Value::Str((*x).into())).collect())
}

/// Item title and knowledge extension of `id` in one batch (what `assert` writes).
fn put(s: &SqliteStore, id: &str, title: &str, scope: &str, kinds: &[&str]) {
    let batch = [
        field("item", id, "title", &Value::Str(title.into())),
        LocalChange {
            record: rec("knowledge", id),
            change: Change::field("scope", scope.as_bytes()),
            author: Author::System,
        },
        field("knowledge", id, "kinds", &strs(kinds)),
    ];
    ready(s.apply_local(1, &batch)).expect("put");
}

fn mark(s: &SqliteStore, id: &str, what: &str) {
    let v = Value::List(vec![
        Value::Str(what.into()),
        Value::Str("s".into()),
        Value::Int(1),
    ]);
    ready(s.apply_local(2, &[field("knowledge", id, "withdrawn", &v)])).expect("mark");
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
    .expect("R-1: FTS5 with the trigram tokenizer");
}

#[test]
fn a_word_variant_and_an_accent_still_find_the_statement() {
    let s = store("variants");
    put(
        &s,
        "a",
        "Il faut authentifier chaque appel",
        P,
        &["finding"],
    );
    put(&s, "b", "Règle de sécurité du dépôt", P, &["convention"]);
    put(&s, "c", "Rien à voir", P, &["finding"]);
    assert_eq!(
        ids(&find(&s, P, "authentification", false, 20, None)),
        ["a"]
    );
    assert_eq!(ids(&find(&s, P, "securite", false, 20, None)), ["b"]);
    assert_eq!(ids(&find(&s, P, "SÉCURITÉ", false, 20, None)), ["b"]);
    assert_eq!(
        ids(&find(&s, P, "convention", false, 20, None)),
        ["b"],
        "kind names are searched"
    );
    assert!(find(&s, P, "introuvable", false, 20, None).is_empty());
}

#[test]
fn another_partition_never_leaks() {
    let s = store("partition");
    put(&s, "a", "shared word here", P, &["finding"]);
    put(&s, "b", "shared word there", Q, &["finding"]);
    assert_eq!(ids(&find(&s, P, "shared", false, 20, None)), ["a"]);
    assert_eq!(ids(&find(&s, Q, "shared", false, 20, None)), ["b"]);
    assert!(find(&s, "[\"x\",\"y\"]", "shared", true, 20, None).is_empty());
    assert_eq!(
        ids(&find(&s, Q, "", true, 20, None)),
        ["b"],
        "the scan is partitioned too"
    );
}

#[test]
fn withdrawn_is_hidden_unless_asked_and_restore_brings_it_back() {
    let s = store("withdrawn");
    put(&s, "a", "visible fact", P, &["finding"]);
    put(&s, "b", "hidden fact", P, &["finding"]);
    mark(&s, "b", "withdrawn");
    assert_eq!(ids(&find(&s, P, "fact", false, 20, None)), ["a"]);
    assert_eq!(sorted(find(&s, P, "fact", true, 20, None)), ["a", "b"]);
    mark(&s, "b", "restored");
    assert_eq!(sorted(find(&s, P, "fact", false, 20, None)), ["a", "b"]);
}

#[test]
fn short_words_are_answered_by_a_bounded_scan() {
    let s = store("short");
    for i in 0..30 {
        put(
            &s,
            &format!("k{i:02}"),
            &format!("a note {i}"),
            P,
            &["finding"],
        );
    }
    put(&s, "zz", "xyz only", P, &["finding"]);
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
            &["finding"],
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
    let s = crowd("pages", 45);
    let got = pages(&s, 20);
    assert_eq!(got.iter().map(Vec::len).collect::<Vec<_>>(), [20, 20, 5]);
    let mut all: Vec<_> = got.concat();
    all.sort();
    let want: Vec<String> = (0..45).map(|i| format!("k{i:02}")).collect();
    assert_eq!(all, want);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 12, failure_persistence: None, ..ProptestConfig::default() })]

    /// PROP-ST41-3: any page size returns every match once, in the order of the first listing.
    #[test]
    fn pagination_is_stable_for_any_page_size(size in 1usize..=20) {
        let s = crowd("pages-prop", 30);
        let whole = find(&s, P, "common", false, 100, None);
        prop_assert_eq!(whole.len(), 30);
        let paged: Vec<String> = pages(&s, size).concat();
        prop_assert_eq!(paged, whole.into_iter().map(|h| h.id).collect::<Vec<_>>());
    }

    /// PROP-ST41-2: the index equals its rebuild after any sequence of assert, withdraw, restore, retitle.
    #[test]
    fn the_index_equals_its_rebuild(ops in prop::collection::vec((0u8..4, 0usize..5), 1..25)) {
        let s = store("rebuild-prop");
        for (n, (op, k)) in ops.iter().enumerate() {
            let id = format!("k{k}");
            match op {
                0 => put(&s, &id, &format!("statement {n} énoncé"), if n % 2 == 0 { P } else { Q }, &["finding", "trap"]),
                1 => mark(&s, &id, "withdrawn"),
                2 => mark(&s, &id, "restored"),
                _ => ready(s.apply_local(3, &[field("item", &id, "title", &Value::Str(format!("retitled {n}")))])).map(|_| ()).unwrap(),
            }
        }
        let live = s.indexed().unwrap();
        s.rebuild_index().unwrap();
        prop_assert_eq!(live, s.indexed().unwrap());
    }
}

#[test]
fn the_entry_carries_scope_withdrawal_and_text() {
    let s = store("entry");
    put(&s, "a", "Hello", P, &["finding", "trap"]);
    mark(&s, "a", "withdrawn");
    assert_eq!(
        s.indexed().unwrap(),
        [(
            "a".to_string(),
            P.to_string(),
            true,
            "Hello finding trap".to_string()
        )]
    );
}

#[test]
fn a_record_that_is_not_knowledge_is_not_indexed() {
    let s = store("plain");
    ready(s.apply_local(
        1,
        &[field("item", "g", "title", &Value::Str("a gesture".into()))],
    ))
    .unwrap();
    assert!(s.indexed().unwrap().is_empty());
}

#[test]
fn an_old_index_version_is_dropped_and_the_new_one_filled_from_the_log() {
    let dir = fresh_dir("version");
    let path = dir.join("s.db");
    {
        let s = open(&path);
        put(&s, "a", "kept in the log", P, &["finding"]);
    }
    {
        let raw = Connection::open(&path).unwrap();
        raw.execute_batch(
            "DROP TABLE index_knowledge_v1; CREATE VIRTUAL TABLE index_knowledge_v0 USING fts5(x)",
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
fn reopening_a_store_with_an_index_is_not_a_layout_damage() {
    let dir = fresh_dir("reopen");
    let path = dir.join("s.db");
    drop(open(&path));
    let s = SqliteStore::open(&path, &Options::default()).expect("second open");
    s.check_all().expect("check");
}

#[test]
fn a_failed_write_leaves_the_log_and_the_index_in_step() {
    let vfs = FullVfs::register("index");
    let path = fresh_dir("full").join("s.db");
    let s = SqliteStore::open(&path, &vfs.options()).unwrap();
    put(&s, "a", "first fact", P, &["finding"]);
    let before = (
        s.indexed().unwrap(),
        ready(s.writes_since(arbitre_core::Position(0))).unwrap(),
    );
    vfs.set_budget(0);
    let batch = [
        field("item", "b", "title", &Value::Str("second fact".into())),
        field("knowledge", "b", "scope", &Value::Str(P.into())),
    ];
    assert!(ready(s.apply_local(5, &batch)).is_err());
    vfs.unlimited();
    let after = (
        s.indexed().unwrap(),
        ready(s.writes_since(arbitre_core::Position(0))).unwrap(),
    );
    assert_eq!(before, after);
    assert_eq!(ids(&find(&s, P, "fact", false, 20, None)), ["a"]);
}

fn put_plain(s: &SqliteStore, id: &str, title: &str) {
    put(s, id, title, P, &["finding"]);
}

/// Words under 3 characters only: any of them matches (RG-108-3.1, CASE-108-6).
#[test]
fn short_words_only_match_any() {
    let s = store("short-or");
    put_plain(&s, "a", "ai");
    put_plain(&s, "b", "Quiet zone");
    put_plain(&s, "c", "Goal");
    assert_eq!(ids(&find(&s, P, "go ai", false, 20, None)), ["a", "c"]);
}

/// Stored text and query are lowercased by the same function (RG-108-3.2, CASE-108-7).
#[test]
fn unicode_lowercase_matches() {
    let s = store("short-unicode");
    let upper_e = char::from_u32(0xC9).unwrap().to_string(); // capital E acute
    let lower_e = char::from_u32(0xE9).unwrap().to_string();
    let upper_a = char::from_u32(0xC0).unwrap().to_string(); // capital A grave
    let lower_a = char::from_u32(0xE0).unwrap().to_string();
    put_plain(&s, "a", &format!("{upper_e}cole"));
    put_plain(&s, "b", &format!("{upper_a} la carte"));
    assert_eq!(ids(&find(&s, P, &lower_e, false, 20, None)), ["a"]);
    assert_eq!(ids(&find(&s, P, &upper_e, false, 20, None)), ["a"]);
    assert_eq!(ids(&find(&s, P, &lower_a, false, 20, None)), ["b"]);
}

/// A short word next to a long one is ignored: by design (RG-108-3.3, CASE-108-8).
#[test]
fn short_word_ignored_next_to_long() {
    let s = store("short-ignored");
    put_plain(&s, "a", "auth token");
    put_plain(&s, "b", "go only");
    assert_eq!(ids(&find(&s, P, "go auth", false, 20, None)), ["a"]);
}

/// Pagination by `after` on the scan path (CASE-108-9).
#[test]
fn scan_pagination_after() {
    let s = store("short-pages");
    for (id, title) in [
        ("k0", "ai"),
        ("k1", "go"),
        ("k2", "ai"),
        ("k3", "go"),
        ("k4", "ai"),
    ] {
        put_plain(&s, id, title);
    }
    let p1 = find(&s, P, "go ai", false, 2, None);
    assert_eq!(ids(&p1), ["k0", "k1"]);
    let p2 = find(&s, P, "go ai", false, 2, p1.last());
    assert_eq!(ids(&p2), ["k2", "k3"]);
    let p3 = find(&s, P, "go ai", false, 2, p2.last());
    assert_eq!(ids(&p3), ["k4"]);
}

/// CASE-108-10.
#[test]
fn scan_no_match_is_empty() {
    let s = store("short-none");
    put_plain(&s, "a", "ai");
    assert!(find(&s, P, "zq xj", false, 20, None).is_empty());
}

/// FTS path: Unicode query and OR of long words (CASE-108-7, RG-108-3).
#[test]
fn fts_path_unicode_and_or() {
    let s = store("fts-or");
    let upper_e = char::from_u32(0xC9).unwrap();
    let lower_e = char::from_u32(0xE9).unwrap();
    put_plain(&s, "a", &format!("{upper_e}cole auth"));
    put_plain(&s, "b", "zebra only");
    let q = format!("{lower_e}cole");
    assert_eq!(ids(&find(&s, P, &q, false, 20, None)), ["a"]);
    assert_eq!(ids(&find(&s, P, "auth nothing", false, 20, None)), ["a"]);
    assert_eq!(
        sorted(find(&s, P, "auth zebra", false, 20, None)),
        ["a", "b"]
    );
}
