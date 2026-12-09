# ST-108: SqliteStore repairs (chantier 1, story 4 of 4)

Epic: `.ctdd/cadre/refonte-ch1-epics.md`. Local to `crates/sqlite`. Merge after ST-106 (both edit `sqlite/src/lib.rs`).

## Need (pilot, audit 2026-12-09 chapter 1)
`SqliteStore` writes on disk when nothing changed, `check_all` skips poison, and text search returns wrong hits. Each finding checked against the code on 2026-12-09.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 1.5 no-op writes | confirmed | `sqlite/src/lib.rs:680-694` `apply` always `IMMEDIATE` + `set_clock` (UPDATE) even when `got.new` is empty and the clock is unchanged; `lib.rs:744-756` `advance_watermark` always `INSERT OR REPLACE`, even for `to <= mark` |
| 1.6(a) `open(create:false)` writes | by design | `lib.rs:157-168` runs `wal()`, `advance`, `index::ensure`, `facet::ensure`; on an up-to-date store none writes a page. Not skipped: an index version bump must still rebuild. Pinned by a test (T-1) |
| 1.6(b) `check_all` skips poison | confirmed | `lib.rs:178-182` `advance` runs outside `self.exec`, so a `Corrupted` from it never sets `poisoned` (RG-ST02-7.2) |
| 1.7 text search | confirmed (2 of 3) | (a) short words ignored next to a 3+ letter word: by design, `docs/decisions/ST-41-memory.md:30`, `index.rs:182`. (b) the fallback joins words with `AND` (`index.rs:211`) where the decision says OR-ed: confirmed. (c) `lower(text)` is ASCII-only in SQLite (`index.rs:211`) while the query is lowercased by Rust: confirmed |

## Acceptance criteria
- AC-1 An `apply` that adds nothing and an `advance_watermark` that does not move the mark change no byte of the database and write no frame to the `-wal` (they succeed on a full disk).
- AC-2 `open(create:false)` of an up-to-date store changes no byte of the db or the `-wal` (DoD test). If that test fails, each `ensure`/`advance` step is made to write only when needed; none is skipped, so an index version bump still rebuilds.
- AC-3 `check_all` poisons the handle on a `Corrupted` from the marker update.
- AC-4 Text search with only short words matches any of them (OR); `"é"` finds `"École"`.

## Contract change
None: no trait or format change.

## Tasks
T-1 no-op writes and open, T-2 `check_all` poison, T-3 FTS5 short words. See `04_plan.md`.

## Out of scope
Item ids and `reserve_stamp` (ST-106); the by-design short-word rule next to a long word; memory freshness (chantier 3).
