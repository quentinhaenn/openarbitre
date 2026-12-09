# ST-119: red tests (2026-12-09)

Commit "ST-119: story, skeleton and red tests". Specs: `01_story.md` (light cycle, no `02_specs.md`).

## Skeleton

- `crates/diff/src/lib.rs`: `pub fn summarize_with(cwd, head, base, _index: &dyn Fn(&str) -> FileIndex)`, a stub that calls `summarize` and ignores `_index`.
- `crates/cli/src/wiring/diff.rs`: `summarize_cached(root, head, base, db) -> Result<(Computed, Stats), ActionError>`, a `todo!("ST-119")` stub (`allow(dead_code)` outside tests until wired); `#[cfg(test)] mod tests` -> `diff_tests.rs`.

## Tests (red seen: 4 fail, none passes by accident)

| Test | AC | Red because |
|---|---|---|
| `crates/diff/tests/summarize_st119.rs::the_injected_indexer_is_the_radius_indexer` | AC-4 | the stub never calls the indexer: 0 calls, expected 3 (head a.rs and b.rs, base a.rs) |
| `crates/cli/src/wiring/diff_tests.rs::second_call_on_an_unchanged_repo_parses_nothing` | AC-1 | `todo!` panic. Literals: cold `Stats{parsed:4,hits:0}` (head a, b, c + base a), then `{0,4}`; the radius caller `rust:fx::b::run` in `src/b.rs` (checked on the uncached path) |
| `..::a_changed_file_is_the_only_one_parsed` | AC-2 | `todo!` panic. After b.rs changes: `{parsed:1,hits:4}` (head b2 misses; head a, c and base a, b hit, b being the blob parsed as head b in the first call) |
| `..::the_uncached_path_gives_the_same_summary` | AC-3 | `todo!` panic on the cached side |

AC-5 is a command (`cargo tree -p arbitre-diff -e normal | grep rusqlite` prints nothing), run by the coder.

## Old tests

None expected to block. `crates/cli/tests/diff_summary.rs` and `crates/diff/tests/summarize_st118.rs` run the uncached or cached path with an unchanged contract; a failure there is a regression (a) unless proven otherwise, reported to the owner, never edited.
