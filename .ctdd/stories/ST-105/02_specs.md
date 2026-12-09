# ST-105: specs

Rules for the confirmed findings only. Cases name the literal values the tests assert.

## RG-105-1 item ids (1.1)
- RG-105-1.1 Generated item ids are seeded from `Store::peek_stamp(now)`: the stamp the next `apply_local(now, ..)` would issue, read without writing. Seed = `<device hex>-<l>-<c>` of that stamp; ops of one call keep the index `n` (RG-STA1-1.8, D-3: same seed and `n` give the same id).
- RG-105-1.2 `plan::add` uses the same seed helper as `apply_items` (one format).
- RG-105-1.3 If `apply_items` fails with `item_invalid` because a generated id is taken (another writer committed between read and write), it re-reads and retries once; the second failure is returned as is.
- INV-105-1 After a successful `apply_local`, `peek_stamp(now)` is strictly greater than every stamp issued before it.
- CASE-105-1 two `apply_items` creates with the same `now` give two ids, both stored. CASE-105-2 same seed and `n` give the same id (unchanged). CASE-105-3 `peek_stamp` writes nothing (file bytes unchanged). CASE-105-3b a clock at `L_MAX` makes `peek_stamp` return the `ClockExhausted` store error, not a panic.

## RG-105-2 parents to confirm (1.2)
- RG-105-2.1 A parent is to confirm only if it has at least one non-deleted child and all non-deleted children are done. Non-emptiness is tested after the deleted filter.
- CASE-105-4 one child `Deleted`: not listed. CASE-105-5 children `Deleted`+`Done`: listed. CASE-105-6 `Deleted`+`Active`: not listed. CASE-105-7 no child: not listed.

## RG-105-3 decoded items (1.3)
- RG-105-3.1 `decode_item` calls `valid(&item)`; its refusal message becomes the `BadRecord` reason.
- RG-105-3.2 `valid` accepts a `due` only if it is a real calendar date written `YYYY-MM-DD` (10 characters, year >= 1, month and day valid); a present but empty `due` stays refused. The rule holds for every item type.
- CASE-105-8 dated commitment without `due`: bad record. CASE-105-9 `"2026-02-30"`, `"2026-2-3"`, `" 2026-12-09"`, `"2026-12-09T10:00"`: bad. CASE-105-10 `"2026-12-09"` good; non-dated type with no `due` good. CASE-105-11 a gesture with `due = "soon"`: bad.

## RG-105-4 JSON values (1.4)
- RG-105-4.1 `decode` reads `😀` as U+1F600. A lone high or low surrogate, or a high one not followed by `\uDC00-\uDFFF`, gives `None`.
- RG-105-4.2 `decode` gives `None` when an object repeats a key, after escape resolution (`"a"` and `"a"` are the same key).
- RG-105-4.3 Everything else is unchanged: no null, no float, depth 32, unsorted keys accepted (the writer re-encodes, `arbitre_pilot.rs`).
- INV-105-2 `decode(encode(v)) == Some(v)` for every `Value`, astral characters included.
- CASE-105-12 `"😀"` (as JSON text) gives the astral char. CASE-105-13 `"\uD83D"`, `"\uDE00"`, `"\uD83Dx"` give `None`. CASE-105-14 `{"a":1,"a":2}` and `{"a":1,"a":2}` give `None`. CASE-105-15 `{"b":1,"a":2}` still decodes.

## RG-105-5 SQLite no-ops (1.5, 1.6)
- RG-105-5.1 `apply` with `got.new` empty and `got.clock` equal to the stored clock opens no write transaction and writes nothing; it still returns the report.
- RG-105-5.2 `advance_watermark` with `to <=` the stored mark writes nothing; an unknown peer or a larger mark writes once.
- RG-105-5.3 `apply_local` with an empty batch is unchanged (already a no-op).
- RG-105-5.4 `open` with `create: false` on an existing store does not run `wal()`, `advance`, `index::ensure` or `facet::ensure`. A store whose index or facet table is missing opens, and the reads that need them fail with the existing store error, never with a write. (`ponytail:` the next `create: true` open rebuilds them.)
- RG-105-5.5 `check_all` runs `advance` through `exec`, so a `Corrupted` poisons the handle (RG-ST02-7.2).
- INV-105-3 (Q-R1) A read-only open, a no-op `apply` and a no-op `advance_watermark` succeed on a full disk.
- CASE-105-16 bytes of the db and `-wal` before and after a no-op `apply`, a no-op `advance_watermark` and a `create:false` open: equal. CASE-105-17 `apply` of a batch with one new write still writes and advances the clock. CASE-105-18 `check_all` on a store with a corrupted write returns `Corrupted`, and the next call returns the same damage.

## RG-105-6 text search (1.7)
- RG-105-6.1 With only words under 3 characters, a record matches if it contains any of them (OR), as the FTS path does; score 0.0, order `(score, id)`.
- RG-105-6.2 The scan compares case-insensitively for every Unicode letter: stored text and query are lowercased by the same function (Rust `str::to_lowercase`); SQLite `lower()` is not used.
- RG-105-6.3 Unchanged, by design: words under 3 characters are ignored when the query has a longer word (`docs/decisions/ST-41-memory.md`).
- CASE-105-19 `"go ai"` finds a record holding only "ai". CASE-105-20 query `"é"` finds text `"École"`; `"à"` finds `"À la"`. CASE-105-21 `"go auth"` ignores `go`. CASE-105-22 pagination by `after` still works on the scan path.
