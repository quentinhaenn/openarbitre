# ST-110: red tests (owner session)

Skeleton: `crates/codegraph` (`Cargo.toml`, `src/lib.rs`, `model.rs`, `rust/{mod,symbols,edges}.rs`). Stubs return empty values, so everything compiles and nothing passes. Run: `cargo test -q -p arbitre-codegraph --no-fail-fast`. `cargo clippy -p arbitre-codegraph --all-targets --all-features -- -D warnings` is clean.

T-1 has no new test by design (pure move, guard = existing diff tests).

## Observed: 17 of 17 fail

`rust_symbols.rs` (12): `symbols_of_a_small_file` (assert_eq on `[]`), `skeleton_drops_body_keeps_doc`, `struct_skeleton_keeps_fields`, `attributes_are_in_the_skeleton`, `body_hash_ignores_comments_and_spaces`, `body_hash_is_64_lowercase_hex`, `impl_methods_have_type_scoped_paths`, `pub_crate_is_not_pub`, `cfg_test_flag_is_exact`, `test_attribute_paths`, `broken_file_keeps_what_parsed`, `extractor_version_is_bound_to_the_output` (digest of the empty index differs from the pin). Most fail by indexing or `unwrap` on the empty symbol list: they fail for the stub, the "wrong case" line in each test says what else it catches.

`rust_edges.rs` (5): `alias_import_is_resolved`, `macro_invocation_is_a_call`, `trait_impl_edge`, `tested_by_and_tags`, `non_test_caller_is_not_tested_by` (also asserts the `Calls` edge, so the stub cannot pass it).

## Pins

- `broken_file_keeps_what_parsed`: `fn ok() {}\nfn broken( {` gives `error = Some((11, "the reader could not parse this part (unexpected syntax)"))`. Observed by running tree-sitter-rust 0.24.2 once: `(source_file (function_item ..) (ERROR (identifier)))`, ERROR at byte 11. Neither 21 nor 22 as the plan guessed.
- `extractor_version_is_bound_to_the_output`: SHA-256 of `format!("{index:?}")` = `e4e99c38582693cad419faf7f19c3c72405ca405dbc7bfd15478dd387414ffff`, computed from a hand-built expected `FileIndex` (not from the extractor) for the fixture `/// Adds.\npub fn add() { 1 + 2 }\nfn helper() {}`.
- `body_hash_is_64_lowercase_hex`: `274bc232ea22e43391d803ff99cc96ae814590fe3c48dd7eea5be93958b2fb88` = SHA-256 of `{ 1 + 2 }` (leaf tokens of the body, joined by one space); this fixes the token-stream definition.

## Deviations from `04_plan.md`

- Golden fixture is a 2-fn file with no type and no call, not the five-line file of `symbols_of_a_small_file`: its edge set (u32, field access) is not decidable before the implementation, and a digest pin must not depend on it.
- Serialization = derived `Debug` (codegraph may not take serde, AC-1). Model field names and order are therefore part of the pin.
- T-1 moves `parse.rs` only. `cargo.rs` and `structure.rs` use diff's `Snapshot`/`facts` and `toml_edit`; moving them would make codegraph depend on `arbitre_*`. `arbitre-diff` keeps its tree-sitter deps for `structure.rs`.
- No `cache` feature declared yet (ST-112 adds it); diff uses codegraph's default features.
- Contract choices the plan left open (span, skeleton, body definition, edge direction, impl paths) are in `07_coder_brief_A2.md`.
