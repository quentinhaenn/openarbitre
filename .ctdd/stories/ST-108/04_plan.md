# ST-108: plan

One PR, zone Full (sqlite). Tests first (`tests-first-coder.md`): the owner writes red tests in their own commit; one coder makes them green without touching a test; the owner checks `git diff --name-only <start>..HEAD`. Devil's advocate applied: `05_devil.md`. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-sqlite` and `arbitre-core`; once `cargo test -q --workspace --all-features`; `arbitre diff summarize`. Wrong case tried per task.

## T-1 no-op writes and open (RG-108-1)
Files: `sqlite/src/lib.rs`, and `sqlite/src/index.rs` / `facet.rs` only if the open test fails. Reuse: `mark`, `clock`, `exec`, the full-disk harness of `sqlite/tests/full.rs`.
RED TESTS:
- `sqlite/tests/noop.rs::noop_apply_changes_no_byte` (db and `-wal` bytes equal after `apply` of an already-applied batch; CASE-108-1), `::noop_advance_watermark_changes_no_byte` (`to < mark` and `to == mark`), `::apply_with_new_write_advances_clock` (CASE-108-2), `::advance_watermark_keeps_larger_mark` (CASE-108-3, literal marks 5 then 3 reads 5).
- `sqlite/tests/full.rs::noop_apply_and_advance_succeed_on_full_disk` (INV-108-1).
- `sqlite/tests/noop.rs::open_up_to_date_store_changes_no_byte` (CASE-108-1, DoD: db and `-wal` unchanged on `create:false` open of an up-to-date store). It may pass today: it then pins; wrong case tried: add a write to `open_once` and watch it fail.
- `sqlite/tests/noop.rs::index_version_bump_rebuilds_on_open` (CASE-108-4: store written with an older index version, `create:false` open rebuilds; guards against skipping `ensure`).
Green: no-op detection inside the transaction, guarded upsert. If `open_up_to_date_store_changes_no_byte` fails, make the offending `ensure`/`advance` write only when needed; never skip a step.

## T-2 `check_all` poison (RG-108-2)
Files: `sqlite/src/lib.rs`.
RED TEST `sqlite/tests/damage.rs::check_all_poisons_on_corrupted_marker` (CASE-108-5: corrupt a write, `check_all` returns `Corrupted`, second call returns the same damage). Green: `advance` through `self.exec`.

## T-3 text index short words (RG-108-3)
Files: `sqlite/src/index.rs`. Reuse: `words`, `MIN_TERM`.
RED TESTS `sqlite/tests/index.rs`: `short_words_only_match_any` (`"go ai"` hits the record id holding only "ai"), `unicode_lowercase_matches` (`"é"` hits `"École"`, `"à"` hits `"À la"`), `short_word_ignored_next_to_long` (`"go auth"`), `scan_pagination_after`, `scan_no_match_is_empty`, `fts_path_unicode_and_or` (a 3+ letter query `"école"` finds `"École"` on the FTS path, and two long words are OR-ed: `"auth zebra"` finds a record holding only "auth"); literal hit ids in each. Green: Rust scan with `to_lowercase().contains`, any-of, and the `ponytail:` comment.

## Close
`07_review.md`, `state.json`, project card.
