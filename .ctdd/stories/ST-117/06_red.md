# ST-117: red tests (2026-12-09)

Commit "ST-117: skeleton and red tests". Skeleton: `crates/diff/src/bounds.rs` (types, `Display` printing nothing, `verify_task_bounds` returning `Ok(())`), `crates/codegraph/src/rust/items.rs` (`Item`, `top_level_items` returning `[]`, declared in `rust/mod.rs`; `lib.rs` untouched on purpose, ST-113 works there).

Deviations from the plan: `Locked` is one enum (`Items(LockedFile)` | `Bytes(LockedBytes)`) so the pilot's three-parameter signature holds; `allowed_files` is `&[&str]`; the codegraph helper gets its own seven tests (`crates/codegraph/tests/rust_items.rs`) because the diff tests alone would pass vacuously on an empty lock: the diff tests' `lock()` helper asserts the lock is non-empty, so every test that builds one fails until `top_level_items` works.

## Red: 30 seen failing, 1 pin

- `cargo test -p arbitre-codegraph --test rust_items`: 7 failed, 0 passed (`keys(SRC)` is `[]`, want the six keys; `no item adds`).
- `cargo test -p arbitre-diff --test bounds`: 23 failed, 1 passed.
  - T-1 failing on stub `Ok(())`: `file_outside_allowed_is_reported`, `empty_allowed_allows_nothing`, `parent_segment_is_a_bad_path`, `deleted_file_outside_is_reported`, `reports_are_sorted_by_path`.
  - T-2 / item-level, failing on the empty lock (panic "top_level_items returned nothing"), will then need the real verdict: `unchanged_locked_test_passes`, `comment_edit_passes`, `body_edit_is_caught`, `ignore_attribute_is_caught`, `deleted_test_is_caught`, `file_renamed_is_caught`, `new_test_next_to_a_locked_one_passes`, `locked_file_untouched_is_not_read`, `shadow_macro_is_caught`, `inner_cfg_any_is_caught`, `use_as_swap_is_caught`, `common_helper_edit_is_caught`, `new_helper_fn_is_caught`, `new_test_with_extra_attribute_passes`.
  - `fixture_edit_is_caught`: `Ok(())` where `[LockedChanged{.., "<file>"}]` is wanted (it also pins identical bytes passing).
  - T-3: `bound_messages_name_file_and_test`, `locked_removed_message` (left `""`), `result_is_deterministic` (stub `Ok`).
- Pin, green today, must stay green: `glob_allows_a_subtree` (guards against over-blocking).

The four bypasses (`shadow_macro_is_caught`, `inner_cfg_any_is_caught`, `use_as_swap_is_caught`, `common_helper_edit_is_caught`) each want `LockedChanged` with the exact key (`assert_eq`, `#![cfg(any())]`, `verify`, `setup`). Wrong case for T-2: hashing only `#[test]` fns fails all four plus `ignore_attribute_is_caught`.

## Old tests that block the coder (rule of 2026-12-09)

None found at skeleton time (`bounds` and `items` are new modules, nothing old pins them). If one blocks later, the coder stops and reports; the owner classifies it here: (a) real regression (owner fixes); (b) pins the old contract, citing the spec rule it contradicts (no citation = (c)); (c) forces a design compromise: pilot decides only, the owner lists test, compromise and proposal here, never rewrites or deletes it, and reports.
