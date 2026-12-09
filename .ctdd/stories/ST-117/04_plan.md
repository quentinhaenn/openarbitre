# ST-117: plan

File: `crates/diff/src/bounds.rs` (new, `pub mod bounds`), tests `crates/diff/tests/bounds.rs`. Reuse: `zones::glob`; codegraph tree-sitter walk for `after`. T-2 adds to codegraph one function `top_level_items(text) -> Vec<Item{key, hash}>` (every top-level item incl. `use`, `macro_rules!`, inner attributes; `src/rust/items.rs`), owned by this story. Rust only: no TS locking.

## T-1 Scope
RED TESTS: `file_outside_allowed_is_reported`: allowed `["crates/a/src/x.rs"]`, changed `crates/a/src/y.rs` gives `[Outside{"crates/a/src/y.rs"}]`. `glob_allows_a_subtree`: allowed `["crates/a/**"]`, change `crates/a/src/y.rs` gives `Ok`. `empty_allowed_allows_nothing`: allowed `[]`, `Modified` `crates/a/src/x.rs` gives `[Outside{"crates/a/src/x.rs"}]`. `parent_segment_is_a_bad_path`: change path `crates/a/../b.rs` gives `BadPath`. `deleted_file_outside_is_reported`: allowed `["crates/a/**"]`, `Deleted` `crates/b/old.rs` gives `[Outside{"crates/b/old.rs"}]`. `reports_are_sorted_by_path`: allowed `["crates/q/**"]`, changes in the order `crates/z.rs`, `crates/a.rs`, `crates/m.rs` give `[Outside{"crates/a.rs"}, Outside{"crates/m.rs"}, Outside{"crates/z.rs"}]`.
Wrong case (T-1): allow when the glob matches any segment prefix only; `file_outside_allowed_is_reported` fails. Return the changes unsorted; `reports_are_sorted_by_path` fails.

## T-2 Locked tests
RED TESTS (rust sources in the test; locks are built with `top_level_items(before)` of the whole file): `unchanged_locked_test_passes`: `after` identical to `before`. `comment_edit_passes`: `after` adds `// note` inside the body. `body_edit_is_caught`: `assert_eq!(add(1,2),3)` becomes `assert_eq!(add(1,2),4)`: `LockedChanged{f,"adds"}`. `ignore_attribute_is_caught`: `#[ignore]` added above `#[test] fn adds`. `deleted_test_is_caught`: `LockedRemoved`. `file_renamed_is_caught`: `LockedFileMoved`. `new_test_next_to_a_locked_one_passes`: a second `#[test] fn other` added in an allowed file passes. `locked_file_untouched_is_not_read`: change list without the file passes.
Item-level lock (B4), `before` = `use helpers::check as verify;
#[test]
fn adds() { verify(1); }` unless stated:
- `shadow_macro_is_caught`: `after` adds `macro_rules! assert_eq { ($a:expr, $b:expr) => {} }` at the top: `[LockedChanged{file,"assert_eq"}]`.
- `inner_cfg_any_is_caught`: `after` adds `#![cfg(any())]` as first line: `[LockedChanged{file,"#![cfg(any())]"}]`.
- `use_as_swap_is_caught`: `after` has `use helpers::noop as verify;`: `[LockedChanged{file,"verify"}]`.
- `common_helper_edit_is_caught`: locked `crates/a/tests/common/mod.rs` `pub fn setup() -> u32 { 1 }`, `after` returns `2`: `[LockedChanged{"crates/a/tests/common/mod.rs","setup"}]`.
- `fixture_edit_is_caught`: `LockedBytes{"crates/a/tests/fixtures/in.json", sha256 of "{}"}`, `after` is `{ }` (one byte more): `[LockedChanged{"crates/a/tests/fixtures/in.json","<file>"}]`.
- `new_helper_fn_is_caught`: `after` adds `fn helper() {}`: `[LockedChanged{file,"helper"}]`.
- `new_test_with_extra_attribute_passes`: `after` adds `#[test] #[ignore] fn extra() {}`: `Ok` (a new test is free; the lock is on what existed).
Wrong case (T-2): compare only `body_hash` of `#[test]` fns; `ignore_attribute_is_caught`, `shadow_macro_is_caught`, `inner_cfg_any_is_caught`, `use_as_swap_is_caught` and `common_helper_edit_is_caught` all fail.

## T-3 Types and messages
RED TESTS: `bound_messages_name_file_and_test`: `Bound::LockedChanged` display is `"locked test changed: crates/a/tests/t.rs::adds"`; `Outside` is `"file not allowed for this task: crates/a/src/y.rs"`. `result_is_deterministic`: same input twice gives the same vector. `locked_removed_message`: `LockedRemoved` display is `"locked test removed: crates/a/tests/t.rs::adds"`.
Wrong case (T-3): print the `Outside` message with the file name only; `bound_messages_name_file_and_test` fails. Shuffle the vector with a hash map iteration; `result_is_deterministic` fails over 20 runs.

Also in this story: amend `docs/decisions/tests-first-coder.md` (owner, not the coder): how `verify_task_bounds` relates to the local `git diff` guard.
Coder B4 (Sonnet). The coder receives: this plan, `bounds.rs` stubs with types and `todo`-free signatures returning `Ok(())`, `tests/bounds.rs`; the instruction not to wire it anywhere (chantier 4).
