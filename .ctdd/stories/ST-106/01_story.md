# ST-106: item ids and decoded records (chantier 1, story 2 of 4)

Epic: `.ctdd/cadre/refonte-ch1-epics.md`. Local to `crates/core`, `plan` and the `Store` implementors.

## Need (pilot, audit 2026-12-09 chapter 1)
A write is lost (id collision), a truth is false (`parents_to_confirm`), a record the spec rejects is accepted (`decode_item`), the stored JSON is misparsed (`value.rs`). Each finding was checked against the code on 2026-12-09.

## Verdicts (checked against the code)
| Finding | Verdict | Evidence |
|---|---|---|
| 1.1 `item_id` collision | confirmed | `core/src/item.rs:924-925` seed `device-now`, index from 0; same in `plan/src/lib.rs:554` (`item_id(.., 0)`); `item.rs:641-643` refuses a taken id |
| 1.2 `parents_to_confirm` vacuous | confirmed | `core/src/graph.rs:113-123` `peek()` on unfiltered children, then `.filter(!Deleted).all(Done)` is true on an empty set |
| 1.3 `decode_item` skips `valid`, `due` unchecked | confirmed | `item.rs:401-424` checks the title only; `valid` (`item.rs:291-299`) runs on ops, not on decode, and tests `due` non-empty only. Action input is already a real date (`catalog.rs:305,347` `Schema::Date`), so the gap is the synced or stored record |
| 1.4 `value.rs` parser (RFC 8259) | confirmed (2 of 3) | duplicate key overwritten (`map.insert`, `object`); `😀` refused (`escape`: `char::from_u32` of a surrogate is `None`). Unsorted keys accepted: by design, `arbitre_pilot.rs:253,260` decodes then re-encodes |

## Acceptance criteria
- AC-1 Two item creations in the same millisecond, in one process or two, get two different ids; none fails `item_invalid ... taken`.
- AC-2 A parent whose children are all deleted is not "to confirm".
- AC-3 A stored item with a missing `due` on a dated commitment, or a `due` that is not a real `YYYY-MM-DD` date, lands in `bad_records`, not in the stack.
- AC-4 `decode` reads surrogate pairs, refuses a duplicate key, and still refuses everything else it refused.
- AC-5 Before merge, `decode_items` run over a read-only copy of the pilot's real store drops no item silently into `bad_records` (T-5).

## Contract change (thawed until v2)
`Store` gains `reserve_stamp(pt) -> Result<Stamp, StoreError>`: issues the next stamp and commits the clock row in one IMMEDIATE transaction. Ids unique across processes, no retry, no schema change. Ids already stored are never rewritten. `valid` now refuses a bad `due` (`item_invalid`, the existing refusal id). Migration: none for data; every `Store` implementor adds one method (`SqliteStore`, `SimStore`, the doubles at `memory/tests/reads.rs:19` and `plan/tests/props.rs:350`).

## Tasks
T-1 item ids, T-2 `parents_to_confirm`, T-3 `valid` on decode and `due`, T-4 value parser, T-5 real-store check. See `04_plan.md`.

## Out of scope
The read-validate-write race of `apply_items` beyond what `reserve_stamp` gives (the existing `ponytail:` stays); SQLite no-ops and text search (ST-108).
