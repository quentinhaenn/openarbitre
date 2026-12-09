# ST-117: plan

File: `crates/diff/src/bounds.rs` (new, `pub mod bounds`), tests `crates/diff/tests/bounds.rs`. Reuse: `zones::glob`; codegraph `extract_rust`/`extract` for `after`.

## T-1 Scope
RED TESTS: `file_outside_allowed_is_reported`: allowed `["crates/a/src/x.rs"]`, changed `crates/a/src/y.rs` gives `[Outside{"crates/a/src/y.rs"}]`. `glob_allows_a_subtree`: allowed `["crates/a/**"]`, change `crates/a/src/y.rs` gives `Ok`. `empty_allowed_allows_nothing`. `parent_segment_is_a_bad_path`: change path `crates/a/../b.rs` gives `BadPath`. `deleted_file_outside_is_reported`. `reports_are_sorted_by_path`.

## T-2 Locked tests
RED TESTS (rust sources in the test): `unchanged_locked_test_passes`: locked `adds` with its hash from `before`, `after` identical. `comment_edit_passes`: `after` adds `// note` inside the body. `body_edit_is_caught`: `assert_eq!(add(1,2),3)` becomes `assert_eq!(add(1,2),4)`: `LockedChanged{f,"adds"}`. `ignore_attribute_is_caught`: `#[ignore]` added above `#[test] fn adds`. `deleted_test_is_caught`: `LockedRemoved`. `file_renamed_is_caught`: `LockedFileMoved`. `new_test_next_to_a_locked_one_passes`: a second `#[test] fn other` added in an allowed file passes. `locked_file_untouched_is_not_read`: change list without the file passes.
Wrong case: compare only `body_hash`; `ignore_attribute_is_caught` fails.

## T-3 Types and messages
RED TESTS: `bound_messages_name_file_and_test`: `Bound::LockedChanged` display is `"locked test changed: crates/a/tests/t.rs::adds"`; `Outside` is `"file not allowed for this task: crates/a/src/y.rs"`. `result_is_deterministic`: same input twice gives the same vector.

The coder receives: this plan, `bounds.rs` stubs with types and `todo`-free signatures returning `Ok(())`, `tests/bounds.rs`; the instruction not to wire it anywhere (chantier 4).
