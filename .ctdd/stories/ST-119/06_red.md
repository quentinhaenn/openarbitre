# ST-119: red tests (2026-12-09, widened)

Commit "ST-119: widened to one analyser (red)". Specs: `01_story.md` (light cycle, no `02_specs.md`). Pilot decision of 2026-12-09: diff consumes codegraph, one analyser (cited as "the widening decision" below).

## Skeleton

- `crates/codegraph/src/model.rs`: `PublicItem`; `FileIndex` gains `facts: FileFacts` and `public` (both empty in `extract_rust` and the cache decoder: the stubs). `parse.rs`: `Clone`, `PartialEq`, `Eq` derives on `FileFacts` and the `Raw*` types. `lib.rs` exports `PublicItem`.
- `crates/diff/src/lib.rs`: `summarize_with(.., _index)` stub calling `summarize` (ignores the indexer).
- `crates/cli/src/wiring/diff.rs`: `summarize_cached` is a `todo!` stub; `#[cfg(test)] mod tests` -> `diff_tests.rs`.

## Tests (red seen)

| Test | AC | Red because |
|---|---|---|
| `codegraph/tests/facts_st119.rs` (4 tests: facts equal `parse_file`, public items `("fn","f","pub fn f ( ) -> u32",2)`, version 3; `a_broken_file_has_no_public_item` is a PIN, green) | AC-5 | facts and public empty; version 2 |
| `codegraph/tests/cache_st119.rs::facts_and_public_items_survive_the_cache` | AC-5 | public empty (`assert_eq!(len, 1)`) |
| `codegraph/tests/rust_symbols.rs::extractor_version_is_bound_to_the_output` (owner edit, below) | AC-5 | digest and version |
| `diff/tests/summarize_st119.rs::the_reader_and_the_radius_consume_the_injected_indexer` | AC-4 | the stub ignores the indexer: violation and radius still seen |
| `..::the_real_index_gives_violation_and_radius` | AC-4 | PIN, green with the stub (the control of the previous one) |
| `diff/tests/one_analyser.rs` (3 tests) | AC-6 | `structure.rs`, `rust/mod.rs`, `radius.rs` parse themselves; the manifest has tree-sitter |
| `diff/tests/zones_st119.rs::codegraph_extraction_is_full` | AC-7 | the list lacks the codegraph entries |
| `cli/src/wiring/diff_tests.rs` (3 tests) | AC-1, 2, 3 | `todo!` panic. Literals: cold `parsed == 4` (blobs a, a2, b, c), second call 0, after b changes 1 |

AC-6's `cargo tree` check is a command in the brief.

## Old tests (a/b/c)

- (b) `codegraph/tests/rust_symbols.rs::extractor_version_is_bound_to_the_output`: it pinned version 2 and a digest of a `FileIndex` without the facts diff consumes. The widening decision (and the coordinator's addition 2) says the golden test must cover them: owner edit in this commit (version 3, a fixture with a `use ... as`, a call and a public fn, digest of the hand-built `FileIndex` computed from the `extract_rust` output with `facts` and `public` filled by hand). It fails until C1 lands.
- Kept compatible by design, expected green, no edit: every diff test calling `Rust` directly (`rules.rs`, `rust_reader.rs`, `extract_*.rs`, `invariants.rs` unit tests): `Rust` stays a unit struct (the uncached default) and the facts are the same `parse_file` output. A failure there is (a), a regression of C2.
- Watch (a) in C1: codegraph tests comparing a `FileIndex` (`cache.rs`, `tree.rs`, `project.rs`, `rust_*.rs`): the new fields must not change symbols or edges.
- C4 (read trees without checkouts, commit "ST-119: read trees without checkouts (red)"): skeleton `checkout::read_tree` (`todo!`). Red: `read_tree_st119.rs` (4 tests: literal paths and readings incl. non-UTF-8 `NotUtf8`, symlink `Symlink`, absent and directory `CannotRead`; equality with the checkout reader; bad revision; source scan) and `spawns_st119.rs` (logging `git` on `PATH`: 0 `worktree add`, 0 `cat-file blob`, at most 8 `cat-file --batch`; 3 `worktree add` today). PIN green: `summarize_st119::the_summary_is_the_one_the_checkout_reader_gave`. The six `with_checkout` tests of `crates/diff/tests/checkout.rs` stay green (the function stays, no production caller left): no a/b/c; removing it is a pilot call. Brief: `07_coder_brief_C4.md`.
- None known for (c). A test that only pins WHERE parsing happens would be a (b) citing the widening decision; grep finds none (`tree_sitter` appears in no diff test, only in `src/rust/structure.rs`).
