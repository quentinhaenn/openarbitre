#![cfg(feature = "cache")]
use arbitre_codegraph::{Cache, FileIndex, extract_rust};
use std::path::PathBuf;

const SHA: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

fn db(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("st112-cache-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("code-index.sqlite")
}

fn one_fn() -> FileIndex {
    let idx = extract_rust("pub fn hello() {}\n");
    assert_eq!(idx.symbols.len(), 1);
    idx
}

#[test]
fn put_then_get_roundtrips() {
    let cache = Cache::open(&db("roundtrip"), 1).unwrap();
    cache.put(SHA, "rust", &one_fn());
    assert_eq!(cache.get(SHA, "rust"), Some(one_fn()));
}

#[test]
fn key_includes_lang() {
    let cache = Cache::open(&db("lang"), 1).unwrap();
    cache.put(SHA, "rust", &one_fn());
    assert_eq!(cache.get(SHA, "rust"), Some(one_fn()));
    assert_eq!(cache.get(SHA, "ts"), None);
}

#[test]
fn key_includes_extractor_version() {
    let path = db("version");
    Cache::open(&path, 1).unwrap().put(SHA, "rust", &one_fn());
    assert_eq!(Cache::open(&path, 2).unwrap().get(SHA, "rust"), None);
    assert_eq!(
        Cache::open(&path, 1).unwrap().get(SHA, "rust"),
        Some(one_fn())
    );
}

#[test]
fn members_survive_the_cache() {
    let idx = extract_rust("pub struct Quote { pub final_price: u64, cost_price: u64 }\n");
    let cache = Cache::open(&db("members"), 1).unwrap();
    cache.put(SHA, "rust", &idx);
    let got = cache.get(SHA, "rust").expect("cached");
    let m: Vec<(&str, &str)> = got.symbols[0]
        .members
        .iter()
        .map(|m| (m.name.as_str(), m.ty.as_str()))
        .collect();
    assert_eq!(m, [("final_price", "u64"), ("cost_price", "u64")]);
}
