# ST-108: red tests

Start commit: origin/main `b567d22b`. Run: `cargo test -p arbitre-sqlite --all-features --no-fail-fast`. No stub was needed: every test goes through the public API.

## Red (fail today, for the expected reason)
| Test | Fails because |
|---|---|
| `sqlite/tests/damage.rs::check_all_poisons_on_corrupted_marker` (CASE-108-5) | a trigger aborts the marker `UPDATE`; the first `check_all` returns `Corrupted`, the second returns `Ok` (the trigger is gone and nothing poisoned the handle) |
| `sqlite/tests/index.rs::short_words_only_match_any` (CASE-108-6) | `"go ai"` is AND-ed: no hit instead of `["a","c"]` |
| `sqlite/tests/index.rs::unicode_lowercase_matches` (CASE-108-7) | SQLite `lower()` is ASCII-only: `"é"` finds nothing instead of `["a"]` |
| `sqlite/tests/index.rs::scan_pagination_after` (CASE-108-9) | same AND: first page empty instead of `["k0","k1"]` |

## Pins (pass today, must stay green)
- `sqlite/tests/noop.rs`: `noop_apply_changes_no_byte`, `noop_advance_watermark_changes_no_byte`, `apply_with_new_write_advances_clock`, `advance_watermark_keeps_larger_mark`, `open_up_to_date_store_changes_no_byte` (1.6a "by design" confirmed), `index_version_bump_rebuilds_on_open`.
- Finding 1.5 already holds at the byte level: SQLite overwrites a cell in place and skips the page when the bytes are identical (`UPDATE device SET clock...` with the same values; `INSERT OR REPLACE` of the same row). Verified by mutation: an extra `UPDATE device SET clock_c = clock_c + 1` in `apply` and in `advance_watermark` makes both no-op tests fail ("db or -wal changed"). So T-1 has no red; its code change makes the no-op explicit (no reliance on that engine optimisation).
- INV-108-1 (full disk): the existing `full.rs::no_op_writes_succeed` already covers a stored batch, an empty batch and watermarks `<=` the mark with budget 0, and passes. The plan's `noop_apply_and_advance_succeed_on_full_disk` was not added: it would duplicate it.
- `index.rs::short_word_ignored_next_to_long` (CASE-108-8), `::scan_no_match_is_empty` (CASE-108-10), `::fts_path_unicode_and_or` (the FTS path is already OR-ed and diacritic-insensitive).

## Wrong case tried
- no-op tests: extra clock `UPDATE` in `apply` and in `advance_watermark` -> both fail; reverted.
