# ST-122: plan

Same method as ST-120 (epic 3A, one coder). Contract change stated here: the `tbox-version` record id and the edge field `retired_at` (add-only for data, legacy readable); no data rewrite.

### T-1 Collision-free version ids (Full)
- Rules: AC-1, AC-2. Files: `crates/memory/src/record.rs` (`version_id`, `decode_version`, `Out::tbox_version`), `crates/memory/src/answer.rs` (`versions`, `write_version` `:54`, `answer` Promotion branch `:163-182`, remove the `ponytail:`), `crates/memory/src/tbox.rs` only if `Version.n` becomes derived. Reuse: `ctx.seed` (unique per call: device, time, random), as `item_id(ctx.seed, k)` does.
- RED (`crates/memory/tests/ops.rs` or `reconcile.rs`, sim store with two devices):
  - `two_devices_adding_a_word_at_once_keep_both`: device A and B each `set_entry` a different name from the same base, sync both ways -> `versions()` holds 2 stored entries numbered `[2, 3]` (1 is the built-in, not stored), both names present in `Tbox::fold`.
  - `numbers_follow_time_then_id`: stored ids `00..05-x` and `00..09-a` -> numbered 2 and 3 in that order; with equal `at` the lexicographic id decides.
  - `legacy_numeric_version_ids_sort_first`: a stored `tbox-version/2` and a new id -> legacy is 2, new is 3.
  - `vocabulary_n_after_a_concurrent_pair`: `vocabulary(Some(3))` contains both names; `vocabulary(Some(4))` -> id `memory_invalid`, "the latest is 3".

### T-2 Retirement time on edges (Full)
- Rules: AC-3. Files: `crates/memory/src/record.rs` (`MemEdge.retired_at: Option<u64>`, `Out::retire_edge(id, by, at)`, `decode_edge`), `ops.rs` (`withdraw_edge` `:405`, `edge_alert` `:634`). Reuse: `ctx.clock.now()`.
- RED:
  - `edge_alert_counts_again_after_a_later_retirement`: pilot attests edge e (t=100); session retires it at t=500; `seen` mark at 300 -> alert counts (`unseen == true`); mark at 600 -> `false`; no mark -> `true`.
  - `edge_alert_never_uses_zero`: legacy edge (no `retired_at`), attestation at 100, mark at 50 -> counts; mark at 100 -> does not count.
  - `retire_edge_writes_its_time`: `withdraw_edge` at clock 777 -> `MemEdge.retired_at == Some(777)`.

Epic 3A coder receives: the single batch ST-120, ST-121, ST-122: the red-test commit (skeletons and tests only), the three `04_plan.md` briefs, and the order ST-120 -> ST-121 -> ST-122. One fresh Haiku subagent (Sonnet if it fails two rounds); contest path in `tests-first-coder.md`; guard `git diff --name-only <start>..HEAD` on test files.
