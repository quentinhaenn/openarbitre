//! ST-119: the judge consumes codegraph, so its extraction and cache key are Full (read from the real file).

use std::fs;
use std::path::Path;

use arbitre_diff::zones::{Zone, parse, zone_of};

#[test]
fn codegraph_extraction_is_full() {
    // wrong case: drop one codegraph entry from scripts/full-paths.toml
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/full-paths.toml");
    let list = fs::read_to_string(file).unwrap();
    let lowering = parse(&[("z/zones.toml", "Gen = [\"crates/codegraph/**\"]\n")]).unwrap();
    let z = lowering.with_full_paths(Some(&list));
    for p in [
        "crates/codegraph/src/rust/parse.rs",
        "crates/codegraph/src/rust/symbols.rs",
        "crates/codegraph/src/lib.rs",
        "crates/codegraph/src/cache.rs",
        "crates/codegraph/src/tree.rs",
    ] {
        assert_eq!(zone_of(p, &z), Zone::Full, "{p}");
    }
    // the rest of codegraph stays lowerable
    assert_eq!(zone_of("crates/codegraph/src/query/x.rs", &z), Zone::Gen);
}
