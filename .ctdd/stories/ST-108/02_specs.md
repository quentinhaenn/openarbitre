# ST-108: specs

## RG-108-1 SQLite no-ops and open (1.5, 1.6a)
- RG-108-1.1 `apply` keeps its IMMEDIATE transaction; when `got.new` is empty and `got.clock` equals the stored clock it skips `set_clock` and the inserts, writes no page, and still returns the report.
- RG-108-1.2 `advance_watermark` is one statement: `INSERT ... ON CONFLICT(peer) DO UPDATE SET mark = excluded.mark WHERE excluded.mark > mark` (column names as in the schema). A mark that does not move writes nothing; an unknown peer or a larger mark writes once.
- RG-108-1.3 `apply_local` with an empty batch is unchanged (already a no-op).
- RG-108-1.4 `open` with `create:false` on an up-to-date store changes no byte of the db or the `-wal`. `wal()`, `advance`, `index::ensure` and `facet::ensure` all still run (an index version bump rebuilds); if one of them writes on an up-to-date store, it is made to write only when needed.
- INV-108-1 (Q-R1) A no-op `apply`, a no-op `advance_watermark` and an up-to-date `open` succeed on a full disk.
- CASE-108-1 bytes of the db and the `-wal` before and after a no-op `apply`, a no-op `advance_watermark` (`to` less than and equal to the mark) and an up-to-date `create:false` open: equal. CASE-108-2 `apply` of a batch with one new write writes and advances the clock. CASE-108-3 `advance_watermark` to a larger mark, then reading it back, returns the larger mark; to a smaller one, the larger stays. CASE-108-4 a store whose index table holds an older version, opened with `create:false`, is rebuilt (the version bump rebuilds).

## RG-108-2 `check_all` (1.6b)
- RG-108-2.1 `check_all` runs `advance` through `self.exec`, so a `Corrupted` poisons the handle (RG-ST02-7.2).
- CASE-108-5 `check_all` on a store with a corrupted write returns `Corrupted`, and the next call on the same handle returns the same damage.

## RG-108-3 text search (1.7)
- RG-108-3.1 With only words under 3 characters, the fallback scans the partition in Rust: a record matches if its lowercased text contains any of the lowercased words (OR); score 0.0, order `(score, id)`; pagination by `after` kept. A `ponytail:` comment on the scan names the ceiling (full partition scan) and the upgrade (an indexed column). No new column, no new rusqlite feature.
- RG-108-3.2 Stored text and query are lowercased by the same function (`str::to_lowercase`); SQLite `lower()` is not used.
- RG-108-3.3 Unchanged, by design: words under 3 characters are ignored when the query has a longer word.
- CASE-108-6 `"go ai"` finds a record holding only "ai". CASE-108-7 query `"é"` finds `"École"`; `"à"` finds `"À la"`. CASE-108-8 `"go auth"` ignores `go`. CASE-108-9 pagination by `after` works on the scan path. CASE-108-10 a query matching nothing returns no hit.
