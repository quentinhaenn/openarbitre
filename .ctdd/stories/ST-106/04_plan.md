# ST-106: plan

One PR, zone Full (core). Tests first (`tests-first-coder.md`): the owner writes skeleton and red tests in their own commit; one coder makes them green without touching a test; the owner checks `git diff --name-only <start>..HEAD`. Devil's advocate applied: `05_devil.md`. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-core`, `arbitre-sqlite`, `arbitre-plan`, `arbitre-memory`; once `cargo test -q --workspace --all-features`; `arbitre diff summarize` before the push. Wrong case tried per task, said in the PR.
Order: T-2, T-3, T-4 independent; T-1 first of the `sqlite/src/lib.rs` edits in the epic.

## T-1 item ids from a reserved stamp (RG-106-1)
Files: `core/src/store.rs`, `core/src/sim_store.rs`, `core/src/item.rs`, `plan/src/lib.rs`, `sqlite/src/lib.rs`, doubles `memory/tests/reads.rs:19` (Spy) and `plan/tests/props.rs:350` (Counting): each adds `reserve_stamp` delegating to `inner` (the Counting one also calls `hit()`). Reuse: `HybridClock::issue`, `clock(tx)`, `item_id`.
RED TESTS:
- `core/tests/store.rs::reserve_stamp_increases` (CASE-106-3: fresh `SimStore`, `reserve_stamp(0)` twice gives `(l, c)` then `(l, c+1)`; then `apply_local(0, ..)` stamps strictly after), `::reserve_stamp_exhausted` (CASE-106-3b: `ClockExhausted`, no panic).
- `core/tests/item_apply.rs::two_creates_same_now_get_two_ids` (CASE-106-1: two `apply_items` creates, same `now`, two distinct ids, both read back), `::same_seed_same_id` (CASE-106-2).
- `sqlite/tests/contract.rs::reserve_stamp_unique_across_handles` (CASE-106-3c: two handles on one file, same `pt`, different stamps) and `::reserve_stamp_persists` (reopen: next reserve is greater).
- `plan/tests/plan.rs::two_adds_same_ms_get_two_ids`.
Skeleton: `reserve_stamp` on the trait, `todo!()` in both stores, `item::seed` stub. Green (coder): implement in both stores (SQLite: IMMEDIATE tx, read row, issue, write row), `seed`, switch the two call sites; reserve only when a create has no explicit id.

## T-2 `parents_to_confirm` (RG-106-2)
Files: `core/src/graph.rs`. Reuse: `StoredStatus`.
RED TESTS `core/tests/graph.rs`: `parents_to_confirm_only_deleted_child` expects `[]`; `..._deleted_and_done` expects `[parent]`; `..._deleted_and_active` expects `[]`; `..._no_child` expects `[]` (CASE-106-4..7). Green: filter children before the non-empty test.

## T-3 `valid` on decode and `due` (RG-106-3)
Files: `core/src/item.rs`. Reuse: jiff as in `catalog.rs:305`; `BadRecord`, `decode_items`.
RED TESTS `core/tests/item.rs` through `decode_items` (bad record carries id and reason): `decode_dated_commitment_without_due_is_bad`; `decode_rejects_bad_due` for each of `"2026-02-30"`, `"2026-2-3"`, `" 2026-12-09"`, `"2026-12-09T10:00"`; `decode_accepts_good_due` (`"2026-12-09"`, and a non-dated type with no due); `decode_gesture_due_soon_is_bad`. Sweep: existing stored fixtures with a valid `due` still decode. Green: call `valid` in `decode_item`, add the `due` check in `valid`.

## T-4 value parser (RG-106-4)
Files: `core/src/value.rs`.
RED TESTS `core/tests/value.rs`: `decode_surrogate_pair` (`"😀"` is `Str("😀")`); `decode_lone_surrogates_refused` (`"\uD83D"`, `"\uDE00"`, `"\uD83Dx"` give `None`); `decode_duplicate_key_refused` (`{"a":1,"a":2}`, `{"a":1,"a":2}` give `None`); `decode_unsorted_keys_ok` (`{"b":1,"a":2}`); `roundtrip_values` (INV-106-2 over a hand-made set including `"😀"`, empty object, nested depth 3; no new dependency). Green: pair in `escape`, key check in `object`.

## T-5 real-store check (RG-106-5, owner step before merge)
Not a coder task. Copy the pilot's store read-only (`sqlite3 <store> ".backup <copy>"` into `$CLAUDE_JOB_DIR/tmp`), run the items listing with the old and the new binary on the copy, compare `bad_records`: no growth. Any new bad record is a data finding, reported in the PR body before merge.

## Close
`07_review.md`, `docs/contract/ST-106.md` (`reserve_stamp`, stricter `valid`), `state.json`, project card.
