# ST-105: the core stops losing and misreading records (chantier 1, part 1)

## Need (pilot, audit 2026-12-09, chapter 1, "Chantier 1")
`crates/core` and `crates/sqlite` carry defects that lose a write (id collision), report a false truth (`parents_to_confirm`), accept a record the spec rejects (`decode_item`), mis-parse the stored JSON (`value.rs`), write on disk when nothing changed (`SqliteStore`) and return wrong search hits (`TextIndex`). Findings are claims: each was checked against the code on 2026-12-09 (table below). The identity and dispatch part of chantier 1 is ST-106.

## Verdicts (checked against the code)
| Finding | Verdict | Evidence |
|---|---|---|
| 1.1 `item_id` collision | confirmed | `core/src/item.rs:924-925` seed `device-now`, index from 0; same in `plan/src/lib.rs:554` (`item_id(.., 0)`); `item.rs:641-643` refuses a taken id |
| 1.2 `parents_to_confirm` vacuous | confirmed | `core/src/graph.rs:113-123` `peek()` on unfiltered children, then `.filter(!Deleted).all(Done)` is true on an empty set |
| 1.3 `decode_item` skips `valid`, `due` unchecked | confirmed | `item.rs:401-424` checks the title only; `valid` (`item.rs:291-299`) is called on ops, not on decode, and only tests `due` non-empty. Action input is already a real date (`catalog.rs:305,347` `Schema::Date`, jiff), so the gap is the synced or stored record |
| 1.4 `value.rs` parser | confirmed (2 of 3) | duplicate key overwritten (`map.insert`, `object`); `😀` refused (`escape`: `char::from_u32` of a surrogate is `None`). Unsorted keys accepted: by design, `arbitre_pilot.rs:253,260` decodes then re-encodes (normalizes) |
| 1.5 no-op writes in `SqliteStore` | confirmed | `sqlite/src/lib.rs:680-694` `apply` always `IMMEDIATE` + `set_clock` (UPDATE) even when `got.new` is empty and the clock is unchanged; `lib.rs:744-756` `advance_watermark` always `INSERT OR REPLACE`, even for `to <= mark` |
| 1.6 `open(create:false)` writes; `check_all` skips poison | confirmed | `lib.rs:157-168` `wal()`, `advance`, `index::ensure`, `facet::ensure` run whatever `options.create` is; `lib.rs:178-182` `advance` runs outside `self.exec`, so a `Corrupted` from it never sets `poisoned` (RG-ST02-7.2) |
| 1.7 FTS short words and Unicode | confirmed (2 of 3) | (a) short words ignored when a 3+ letter word is present: **by design**, `docs/decisions/ST-41-memory.md:30`, `index.rs:182`. (b) fallback joins words with `AND` (`index.rs:211`) where the decision says OR-ed: confirmed. (c) `lower(text)` is ASCII-only in SQLite (`index.rs:211`) while the query is lowercased by Rust: confirmed |
| Typed `Principal` | confirmed, ST-106 | `ctx.caller.is_none()` read as the pilot: `plan/src/calendarsync.rs:109`, `plan/src/actions.rs:301`, `memory/src/reach.rs:13-18` (`None` = no limit), `cli/src/wiring/agents_end.rs:559` (`unwrap_or("pilot")`); about 60 `caller:` sites |
| Unified `Dispatcher` / 5.6 | confirmed, ST-106 | three copies of the call path: `cli/src/main.rs:117-135`, `cli/src/mcp/call.rs:63,113-121`, `cli/src/serve/routes.rs:303-307`; only MCP and CLI fill omitted lists and booleans (`mcp/call.rs:~45-60`), HTTP does not |
| 5.6 `plan.capacity.show` | confirmed, ST-106 | `plan/src/lib.rs:948-954` input `vec![]`, `environment` only in the output (`dayplan.rs:250-253`); UI sends it (`GetStarted.tsx:18`, `Environments.tsx:207`), `conforms` refuses an undeclared key (`catalog.rs:372`) |
| 5.6 `memory.search` `states` | confirmed, ST-106 | `many("states")` is required (`arbitre_memory.rs:35-37`, `:172`); `Knowledge.tsx:33` omits it; only CLI and MCP default it |
| 5.6 `memory.answer` `domain`/`codomain` | confirmed, ST-106 | required lists (`arbitre_memory_vocab.rs:161-162`); `Questions.tsx:29` sends only `question` and `option` |

Counts: 13 items checked, 13 confirmed in whole or in part, 0 false. Two sub-claims are by design and not fixed: unsorted keys accepted (1.4), short words ignored next to a long word (1.7).

## Acceptance criteria
- AC-1 Two item creations in the same millisecond, in one process or two, get two different ids; none fails `item_invalid ... taken`.
- AC-2 A parent whose children are all deleted is not "to confirm".
- AC-3 A stored item with a missing `due` on a dated commitment, or a `due` that is not a real `YYYY-MM-DD` date, lands in `bad_records`, not in the stack.
- AC-4 `decode` reads surrogate pairs, refuses a duplicate key, and still refuses everything else it refused.
- AC-5 An `apply` that adds nothing, an `advance_watermark` that does not move the mark, and an `open` without `create` change no byte of the database file or its `-wal` (on a full disk they succeed).
- AC-6 `check_all` poisons the handle on a `Corrupted` from the marker update.
- AC-7 Text search with only short words matches any of them (OR), and `"é"` finds `"École"`.

## Contract change (thawed until v2)
`Store` gains one read, `peek_stamp` (T-1): implemented by `SqliteStore` and `SimStore`. No stored format changes: ids already stored are never rewritten. `valid` now refuses a bad `due`; `item_invalid` is the existing refusal id. Migration: none for data; every `Store` implementor adds one method.

## Tasks
T-1 item id, T-2 `parents_to_confirm`, T-3 `decode_item` and `due`, T-4 JSON parser, T-5 SQLite no-ops and open, T-6 text index. See `04_plan.md`.

## Out of scope
Principal and Dispatcher (ST-106); the read-validate-write race of `apply_items` beyond one retry (RG-105-1.3, the existing `ponytail:` stays); memory freshness and the other audit chapters.
