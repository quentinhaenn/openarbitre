# ST-108: coder brief (self-contained)

Repo `openarbitre`, crate `crates/sqlite` (`arbitre-sqlite`). Comments: one line, English (`AGENTS.md`). Do the three changes below, nothing else.

## Hard rules
- **Never edit a test** (`crates/sqlite/tests/**`). If a test looks wrong: stop and report the test and why.
- Allowed files: `crates/sqlite/src/lib.rs`, `crates/sqlite/src/index.rs`. Nothing else: no `Cargo.toml`, no new dependency, no new column, no new rusqlite feature. `crates/memory` is untouched.
- No literal `\uXXXX` escapes in source. No Co-Authored-By. Do not push.

## Tests to turn green
- `tests/damage.rs::check_all_poisons_on_corrupted_marker`
- `tests/index.rs::short_words_only_match_any`, `::unicode_lowercase_matches`, `::scan_pagination_after`

Already green, must stay green: all of `tests/noop.rs`, `tests/full.rs`, `tests/index.rs`, `tests/damage.rs` and the rest of the crate.

## Changes
1. `lib.rs` `check_all` (RG-108-2.1): run the marker update through `self.exec` so a `Corrupted` poisons the handle. Today: `let top = self.read(...)?; advance(&self.conn.borrow(), top)`. Use `self.exec(TransactionBehavior::Immediate, |tx| advance(tx, top))` (a `Transaction` derefs to `Connection`; error type `StoreError`). `open_once` keeps calling `advance` on its connection.
2. `lib.rs` (RG-108-1.1, 1.2), explicit no-ops. `apply`: keep the IMMEDIATE transaction; when `got.new` is empty and `got.clock` equals `k`, skip the inserts, `set_clock` and the `upkeep` calls and return `got.report`. `advance_watermark`: one statement `INSERT INTO watermarks (peer, mark) VALUES (?1, ?2) ON CONFLICT(peer) DO UPDATE SET mark = excluded.mark WHERE excluded.mark > mark`, replacing the read of `mark(tx, peer)` and the `INSERT OR REPLACE`. The blob is big-endian `l` then `c`, so a bytes comparison orders like `Watermark`; `advance_watermark_keeps_larger_mark` covers `(5,0)`, `(3,0)`, `(5,1)`. These tests are pins today (SQLite already skips identical overwrites); they must stay green.
3. `index.rs` `search` (RG-108-3): when `match_expr` is `None` and the query has words, replace the SQL `instr(lower(text), ..)` fallback by a Rust scan: select `id, text` of the partition (same `partition` and `withdrawn` filter) ordered by `id`; skip rows with `id <= after.id` when `after` is set (score is always `0.0`); keep a row when `text.to_lowercase()` contains ANY of the already lowercased `words`; stop at `limit`; return `Hit { id, score: 0.0 }`. No words at all keeps listing the partition as today. Add on the scan: `// ponytail: full partition scan; upgrade: an indexed lowercase column`. The FTS path is untouched.

## Checks (from the worktree, `PATH=$HOME/.cargo/bin:$PATH`)
- `cargo fmt --check -p arbitre-sqlite`
- `cargo clippy -p arbitre-sqlite --all-targets --all-features -- -D warnings`
- `cargo test -q -p arbitre-sqlite --all-features`

The main session runs the workspace. Report: files changed, test results, and `git diff --name-only` (no test file may appear).
