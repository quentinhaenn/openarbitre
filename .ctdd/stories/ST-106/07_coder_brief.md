# ST-106: coder brief (self-contained)

Make the red tests of `06_red.md` green. Read only this file, the skeleton and the tests. Work in this worktree only; no push, no PR, no commit of a test change.

## Rule: never edit a test
No file under `crates/*/tests/` and no `*_tests.rs` changes. A test you think is wrong: STOP, do not touch it, report the test name and the reason. The owner fixes it in its own commit.

## Tests to turn green
- `core/tests/store.rs`: `reserve_stamp_increases`, `reserve_stamp_exhausted`.
- `core/tests/item_apply.rs`: `two_creates_same_now_get_two_ids`, `same_seed_same_id`, `generated_ids_are_stable_across_copies`.
- `core/tests/graph.rs`: `parents_to_confirm_only_deleted_child`.
- `core/tests/item.rs`: `decode_dated_commitment_without_due_is_bad`, `decode_rejects_bad_due`, `decode_gesture_due_soon_is_bad`, `valid_refuses_a_bad_due_on_any_type`.
- `core/tests/value.rs`: `decode_surrogate_pair`, `decode_duplicate_key_refused`.
- `sqlite/tests/interleave.rs`: `reserve_stamp_unique_across_handles`, `reserve_stamp_persists`, `reserve_stamp_exhausted_leaves_the_clock`.
- `plan/tests/plan.rs`: `two_adds_same_ms_get_two_ids`.
- Pins, green before and after: `graph.rs` `parents_to_confirm_{deleted_and_done,deleted_and_active,no_child}` and `parents_to_confirm_cases`; `item.rs` `decode_accepts_good_due`; `value.rs` `decode_lone_surrogates_refused`, `decode_unsorted_keys_ok`, `roundtrip_values`, `decode_literals`, `decode_refuses_everything_else`; every test that passed before.

## State of the tree (skeleton commit)
`Store::reserve_stamp(&self, pt) -> Result<Stamp, ApplyError>` exists; `SimStore` and `SqliteStore` implement it as `todo!()`; the test doubles delegate. `arbitre_core::seed(device, stamp)` (`core/src/item.rs`) is `todo!()`.

## The change, per site
1. `core/src/store.rs`: add one pure helper next to `rebuild`, used by both stores:
   `pub fn reserve(device: DeviceId, k: ClockState, pt: u64) -> Result<Stamp, ApplyError>`: `HybridClock::new(device)`, `receive` the stamp `(k.l, k.c, device)` exactly as `rebuild` does, then `issue(pt)`; `ClockExhausted` maps to `ApplyError::Rejected(Rejection::Local { index: 0, error: WriteError::ClockExhausted })`. Returns the stamp; the caller commits `ClockState::from(stamp)`.
2. `core/src/sim_store.rs`: `reserve_stamp`: `borrow_mut`, `gate(true)?`, `reserve(st.device, st.clock, pt)?`, then `st.charge(1)?` and `st.store(Vec::new(), ClockState::from(stamp))` (same order as `apply`: charge before store; on error the clock is unchanged).
3. `sqlite/src/lib.rs`: `reserve_stamp`: `check_poison()?`, then `self.exec(TransactionBehavior::Immediate, |tx| { let k = clock(tx)?; let s = reserve(self.device, k, pt)?; set_clock(tx, s.into())?; Ok(s) })` (mirror `apply_local`; `store.rs` is glob-exported, so make `reserve` `pub`, not `pub(crate)`).
4. `core/src/item.rs`: `seed(device, stamp)` = `format!("{}-{}-{}", device.hex(), stamp.l, stamp.c)`. `apply_items`: reserve ONCE, only when some op is `ItemOp::Create { id: None, .. }`: `let stamp = store.reserve_stamp(now).await?; seed(store.device().await?, stamp)`; otherwise any placeholder seed (it is unused). Errors: `ApplyError` already converts into `ItemApplyError` (check the existing `?` on `apply_local`).
5. `plan/src/lib.rs` (`add`, near line 554): replace `item_id(&format!("{}-{}", device.hex(), ctx.clock.now()), 0)` by reserving a stamp through the module store view (`ctx.store`), `item::seed(device, stamp)`, `item_id(&seed, 0)`. If `ModuleStore` has no `reserve_stamp` forwarder, add a one-line forwarder in `core/src/module.rs` next to `apply_items` (allowed). Map `ApplyError` like the neighbouring `apply_items` call does.
6. `core/src/graph.rs` `parents_to_confirm`: collect the non-deleted children first, then `!kids.is_empty() && kids.all(Done)`.
7. `core/src/item.rs`: `valid` gains the `due` check for every type: when `due` is `Some(d)`, `d` must be 10 bytes and `jiff::civil::Date` must parse it (`d.len() == 10 && d.parse::<jiff::civil::Date>().is_ok()`, as at `catalog.rs:305`); a present empty `due` stays refused; message `"due must be a date written YYYY-MM-DD"`. Year 0 and a month over 12 must be refused (tests `0000-01-01`, `2026-13-01`; jiff refuses both). `decode_item` ends with `valid(&item).map_err(|e| e.message().to_string())?` before `Ok(item)`; keep the message of the dated-commitment refusal as is (`"a dated commitment needs a due date"`, a test asserts it).
8. `core/src/value.rs`: `escape` reads `\uD800-\uDBFF` followed by `\uDC00-\uDFFF` as one `char` (combine `0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)`); a lone high or low surrogate, or a high one not followed by a low escape, gives `None`. `object`: `None` when the key is already in the map (use `map.insert(..).is_some()` or `contains_key` before inserting). No other change; depth 32, no null, no float.

## Files allowed
`core/src/{store,sim_store,item,graph,value,module}.rs`, `sqlite/src/lib.rs`, `plan/src/lib.rs`. Nothing else. If a green needs another file, stop and report.

## Checks (touched crates only; the main session runs the whole workspace)
- `cargo fmt --check`
- `cargo clippy -p arbitre-core -p arbitre-sqlite -p arbitre-plan -p arbitre-memory --all-targets --all-features -- -D warnings`
- `cargo test -q -p arbitre-core --all-features`, then `-p arbitre-sqlite`, `-p arbitre-plan`, `-p arbitre-memory`, each on its own (`--all-features`). Not `--workspace`.
- `git diff --name-only <start>..HEAD` must list no test file (the owner checks it too). Put the output in your report.
- One wrong case tried per task (invert the condition, e.g. make `reserve` not commit the clock, drop the `!kids.is_empty()`, accept a lone surrogate): watch the test fail, say so in the report.
- Comments: one line saying what, no history (`AGENTS.md`).

## Last step (T-5): the pilot's real store, read-only copy
The store is `~/Library/Application Support/arbitre/arbitre.db` (`--store` default: `ARBITRE_STORE`, then this path). Never open the original with any tool.
1. `mkdir -p .claude/tmp/real` in the worktree (`.claude/` is git-ignored; commit nothing from it).
2. Copy the files, not a SQLite open: `cp "$HOME/Library/Application Support/arbitre/arbitre.db"* .claude/tmp/real/` (the `.db`, `-wal`, `-shm` together, so the copy is consistent).
3. Baseline: `~/Perso/openarbitre/target/release/arbitre --json --store .claude/tmp/real/arbitre.db item list` (an older build: before the change; save the output in `.claude/tmp/real/before.json`; copy the folder again if the run changed it).
4. After green: `cargo build -p arbitre` in the worktree, then run `target/debug/arbitre --json --store .claude/tmp/real2/arbitre.db item list` on a second fresh copy (`.claude/tmp/real2`); save `after.json`.
5. Report: item count and `bad_records` count before and after, and the id and reason of EVERY record that is in `after` and not in `before`. A new bad record is a data finding: report it, do not fix it, do not change code to hide it.
