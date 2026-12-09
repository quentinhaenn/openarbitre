# ST-106: skeleton and red tests

Skeleton: `Store::reserve_stamp(pt) -> Result<Stamp, ApplyError>` on the trait, `todo!()` in `SimStore` and `SqliteStore`, delegating in the two doubles (`Spy` in `memory/tests/reads.rs`, `Counting` in `plan/tests/props.rs`, which also calls `hit()`); `item::seed(device, stamp)` is `todo!()`. Those are the only `impl Store` in the workspace. Compiles for `arbitre-core`, `-sqlite`, `-plan`, `-memory` (all targets, all features).

## Red (16 tests, each seen failing: 15 new, 1 amended)
| Test | Where | Failure seen |
| --- | --- | --- |
| `reserve_stamp_increases` | `core/tests/store.rs` | `todo!()` at `sim_store.rs:166` |
| `reserve_stamp_exhausted` | same | `todo!()` at `sim_store.rs:166` |
| `two_creates_same_now_get_two_ids` | `core/tests/item_apply.rs` | second `apply_items` refused: `item_invalid ... taken` (unwrap at `item_apply.rs:1002`) |
| `same_seed_same_id` | same | `todo!()` in `item::seed` |
| `generated_ids_are_stable_across_copies` (amended: seed is now `<hex>-5000-0`) | same | suffix assertion at `item_apply.rs:896`: id is `4dfd29b3-<hex>-5000-0` today, wanted to end `-<hex>-5000-0-0` (seed `<hex>-5000-0`, index 0) |
| `parents_to_confirm_only_deleted_child` | `core/tests/graph.rs` | `left: ["P"] right: []` |
| `decode_dated_commitment_without_due_is_bad` | `core/tests/item.rs` | the item is decoded, `bad` is empty |
| `decode_rejects_bad_due` | same | `"2026-02-30"` decodes as an item |
| `decode_gesture_due_soon_is_bad` | same | the item is decoded |
| `valid_refuses_a_bad_due_on_any_type` | same | `valid` returns `Ok` (`err_id` expect_err, `support/items.rs:115`) |
| `decode_surrogate_pair` | `core/tests/value.rs` | `left: None right: Some(Str("😀"))` |
| `decode_duplicate_key_refused` | same | `left: Some(Object({"a": Int(2)})) right: None` |
| `reserve_stamp_unique_across_handles` | `sqlite/tests/interleave.rs` | `todo!()` at `sqlite/src/lib.rs:656` |
| `reserve_stamp_persists` | same | same |
| `reserve_stamp_exhausted_leaves_the_clock` | same | same |
| `two_adds_same_ms_get_two_ids` | `plan/tests/plan.rs` | second `plan.add` refused (`expect("add")`, `plan.rs:1806`) |

## Green today (pins, cannot be red against the current code)
- `core/tests/graph.rs`: `parents_to_confirm_deleted_and_done`, `..._deleted_and_active`, `..._no_child` (the bug is only the all-deleted case; they guard the fix).
- `core/tests/item.rs`: `decode_accepts_good_due` (good dates, leap day, non-dated type with no due).
- `core/tests/value.rs`: `decode_lone_surrogates_refused`, `decode_unsorted_keys_ok`, `roundtrip_values` (INV-106-2: the writer already emits astral characters raw).
They fail if the coder breaks the neighbouring behaviour (wrong case to try: refuse every `due` containing a digit; accept a lone surrogate).

## Deviations from `04_plan.md`
- `reserve_stamp` returns `Result<Stamp, ApplyError>`, not `StoreError`. `StoreError` is a closed set of three (RG-ST02-6.5, matched exhaustively in `inbox`, `plan`, `cli`); a fourth variant would ripple. `L_MAX` gives `Rejected(Rejection::Local { index: 0, error: WriteError::ClockExhausted })`, the refusal `apply_local` already gives. Callers already handle `ApplyError`.
- The SQLite tests are in `interleave.rs` (multi-handle tests live there), not `contract.rs` (one harness test). Added `reserve_stamp_exhausted_leaves_the_clock`.
- Amended an existing test: `generated_ids_are_stable_across_copies` pinned the old seed `<hex>-<now>`; the format is now `<hex>-<l>-<c>` (RG-106-1.2). That is the owner's edit, in this commit.
- Pair and escape tests build their `\uXXXX` text at run time (`esc()` in `value.rs`): a source literal `😀` is rewritten to the raw character by some editors and tools, which silently turns the test into a pin.
