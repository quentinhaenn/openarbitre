# ST-106: specs

## RG-106-1 item ids (1.1)
- RG-106-1.1 `Store::reserve_stamp(pt)` issues the stamp the next `apply_local(pt, ..)` would, and commits the clock row (`K' = stamp`) in one IMMEDIATE transaction. Errors: `ClockExhausted` store error at `L_MAX`, no panic.
- RG-106-1.2 Generated item ids are seeded from a reserved stamp: `item::seed(device, stamp)` = `<device hex>-<l>-<c>`; ops of one call keep the index `n` (RG-STA1-1.8, D-3: same seed and `n` give the same id). `apply_items` reserves once, only when some op is a `Create` without an explicit id; `plan::add` reserves the same way. One format, one helper.
- INV-106-1 Two `reserve_stamp` calls (same `pt`, same or different handle on one file) return strictly increasing stamps; the next `apply_local` stamps strictly after the last reserved one.
- CASE-106-1 two `apply_items` creates with the same `now` give two different ids, both stored. CASE-106-2 same seed and `n` give the same id (unchanged). CASE-106-3 `reserve_stamp(0)` twice gives `(l, c)` then `(l, c+1)` literal on `SimStore` from a fresh clock. CASE-106-3b clock at `L_MAX`: `ClockExhausted`. CASE-106-3c two `SqliteStore` handles on one file, one reserve each at the same `pt`: two different stamps (cross-process uniqueness).

## RG-106-2 parents to confirm (1.2)
- RG-106-2.1 A parent is to confirm only if it has at least one non-deleted child and every non-deleted child is done. Non-emptiness is tested after the deleted filter.
- CASE-106-4 one child `Deleted`: not listed. CASE-106-5 `Deleted`+`Done`: listed. CASE-106-6 `Deleted`+`Active`: not listed. CASE-106-7 no child: not listed.

## RG-106-3 decoded items (1.3)
- RG-106-3.1 `decode_item` calls `valid(&item)`; its refusal message becomes the `BadRecord` reason.
- RG-106-3.2 `valid` accepts a `due` only if it is a real calendar date written `YYYY-MM-DD` (10 characters, year >= 1, month and day valid); a present but empty `due` stays refused. Every item type.
- CASE-106-8 dated commitment without `due`: bad record. CASE-106-9 `"2026-02-30"`, `"2026-2-3"`, `" 2026-12-09"`, `"2026-12-09T10:00"`: bad. CASE-106-10 `"2026-12-09"` good; a non-dated type with no `due` good. CASE-106-11 a gesture with `due = "soon"`: bad.

## RG-106-4 JSON values, RFC 8259 (1.4)
- RG-106-4.1 `decode` reads a surrogate pair `😀` as U+1F600. A lone high or low surrogate, or a high one not followed by `\uDC00-\uDFFF`, gives `None`.
- RG-106-4.2 `decode` gives `None` when an object repeats a key, after escape resolution (`"a"` and `"a"` are the same key).
- RG-106-4.3 Unchanged: no null, no float, depth 32, unsorted keys accepted (the writer re-encodes, `arbitre_pilot.rs`).
- INV-106-2 `decode(encode(v)) == Some(v)` for every `Value`, astral characters included.
- CASE-106-12 `"😀"` (JSON text) gives the astral char. CASE-106-13 `"\uD83D"`, `"\uDE00"`, `"\uD83Dx"` give `None`. CASE-106-14 `{"a":1,"a":2}` and `{"a":1,"a":2}` give `None`. CASE-106-15 `{"b":1,"a":2}` still decodes.

## RG-106-5 real data
- RG-106-5.1 Before merge the owner runs `decode_items` over a read-only copy of the pilot's real store and compares `bad_records` before and after the change; the count must not grow. Result goes in the PR body.
