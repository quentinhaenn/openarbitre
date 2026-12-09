#![cfg(feature = "cache")]
//! ST-119: the cache entry round-trips the facts and the public items. Locked.

use arbitre_codegraph::{Cache, extract_rust};
use std::path::PathBuf;

const SHA: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

#[test]
fn facts_and_public_items_survive_the_cache() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("st119-cache");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cache = Cache::open(&dir.join("c.sqlite"), 3).unwrap();
    let idx = extract_rust("use crate::a::b as c;\npub fn f() -> u32 { c() }\n");
    assert_eq!(idx.public.len(), 1); // a real index, not an empty one
    cache.put(SHA, "rust", &idx);
    assert_eq!(cache.get(SHA, "rust"), Some(idx));
}
