# ST-105: plan

One PR, six tasks, zone Full (core and sqlite). Per `docs/decisions/tests-first-coder.md`: the owner session writes the skeleton (stubs with short docstrings) and the red tests, in their own commit; a fresh coder (Haiku, effort low; Sonnet for T-1 and T-5) makes them green without touching a test; the owner records the start commit and checks `git diff --name-only <start>..HEAD` for a test file on return. A coder that finds a test wrong stops and reports.

Devil's advocate on this plan: one pass, Opus effort medium, before the red tests (Full zone). Before pushing: `cargo fmt --check`; `cargo clippy -p arbitre-core -p arbitre-sqlite -p arbitre-plan --all-targets --all-features -- -D warnings`; `cargo test -q -p arbitre-core -p arbitre-sqlite -p arbitre-plan --all-features`; `arbitre diff summarize`. Wrong case tried per task and said in the PR.

Order: T-2, T-3, T-4, T-6 are independent; T-1 and T-5 touch `sqlite/src/lib.rs` and run in sequence (T-5 then T-1, or T-1 first).

## T-1 item id from the stamp (RG-105-1)
Files: `core/src/store.rs`, `core/src/sim_store.rs`, `core/src/item.rs`, `plan/src/lib.rs`, `sqlite/src/lib.rs`. Reuse: `HybridClock::issue`, `clock(tx)` and `rebuild` in sqlite, `item_id`.
- Red tests (owner session): `core/tests/item_apply.rs` (two creates same `now`, CASE-105-1/2; retry on taken, RG-105-1.3, with a store double that commits a rival between read and write), `core/tests/store.rs` (`peek_stamp` writes nothing, INV-105-1, exhausted clock CASE-105-3b), `sqlite/tests/contract.rs` (same on `SqliteStore`, file bytes unchanged), `plan` test: two `add` in the same ms. Skeleton: `peek_stamp` stub on the trait with `todo!()` in both stores, `item::seed` stub.
- Green (fresh coder, Sonnet): implement `peek_stamp` in both stores, `seed`, switch the two call sites, retry once.

## T-2 `parents_to_confirm` (RG-105-2)
Files: `core/src/graph.rs`. Reuse: `StoredStatus`.
- Red: `core/tests/graph.rs` CASE-105-4 to 7 with literal expected vectors.
- Green (Haiku): filter children before the non-empty test.

## T-3 decoded items and `due` (RG-105-3)
Files: `core/src/item.rs`. Reuse: jiff as in `catalog.rs:305`; `BadRecord`, `decode_all`.
- Red: `core/tests/item.rs` CASE-105-8 to 11 through `decode_items` (bad records carry the id and the reason); keep an existing-test sweep: stored fixtures with a valid `due` still decode.
- Green (Haiku): call `valid` in `decode_item`, add the `due` check in `valid`.

## T-4 JSON parser (RG-105-4)
Files: `core/src/value.rs`. Reuse: none.
- Red: `core/tests/value.rs` CASE-105-12 to 15, INV-105-2 over a small hand-made set of values (no new dependency, no property library).
- Green (Haiku): pair in `escape`, key check in `object`.

## T-5 SQLite no-ops and open (RG-105-5)
Files: `sqlite/src/lib.rs`. Reuse: `mark`, `clock`, `exec`, the full-disk harness of `sqlite/tests/full.rs`.
- Red: `sqlite/tests/full.rs` (no-op `apply`, no-op `advance_watermark`, `create:false` open succeed on a full disk, INV-105-3), `sqlite/tests/settings.rs` or a new `sqlite/tests/noop.rs` (bytes of db and `-wal` unchanged, CASE-105-16/17), `sqlite/tests/damage.rs` (`check_all` poisons, CASE-105-18).
- Green (Sonnet): no-op detection before the write, `open_once` gate on `create`, `check_all` through `exec`.

## T-6 text index (RG-105-6)
Files: `sqlite/src/index.rs`. Reuse: `words`, `MIN_TERM`.
- Red: `sqlite/tests/index.rs` CASE-105-19 to 22 with literal hit ids.
- Green (Haiku): `OR` in the fallback, Unicode-aware lowercase compare.

## Close
Owner session: `07_review.md` (reviewer and ponytail-review), `docs/contract/ST-105.md` (the `peek_stamp` addition and the stricter `valid`), `state.json` phases, GitHub project card. CI is off during the rebuild (`engine-first-refonte.md`): the PR body lists the scoped checks run.
