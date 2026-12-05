# Architecture Frame — ST-06: The sorted stack, the score, one gesture at a time

Inputs: `02_specs.md`, `01b_ux.md`; cadre `03_archi.md` "Extension du 2026-12-05" (§ "Planning : un geste à la fois", record table `plan/item`, `plan/settings`, `plan/view/<device hex>`); code on `main` at `f1d0816` (`crates/plan/src/{lib,item}.rs` from ST-05, `crates/core/src/{module,item,graph,catalog}.rs`). This document adds only what the cadre leaves open for ST-06.

## Codebase scope

### Modules impacted
| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/plan` (`arbitre-plan`) | ST-05: `plan.add/edit/done/delete/reopen/list/show`, extension record (4 fields) | the whole story | Extend |
| `crates/plan/src/item.rs` | pure ST-05 rules; `to_value` builds the item object | extension gains `rank`; output gains `position`, `planned` | Extend |
| `crates/plan/src/lib.rs` | descriptors, handlers, `Pile` loader (564 lines) | `list`, `show`, `add` change; new descriptors | Modify, handlers of new actions go in `actions.rs` |
| `crates/cli/tests/plan.rs`, `crates/plan/tests/plan.rs` | ST-05 acceptance and rule tests | new rows | Extend |
| `crates/cli/src/modules.rs`, `crates/cli/Cargo.toml` | registry | none (`Plan` already registered) | None |
| `arbitre-core` (frozen contract, ST-A1) | consumed: `playable`, `unblocks`, `ModuleStore::{items, edges, records, state, apply_items}`, `Recipient`, `StoredStatus` | none | **None** |
| `CONTRIBUTING.md` | record layouts | one line for the three new record shapes (`plan/settings`, `plan/view/<device>`, `rank`) | One line |

### Target tree
```
crates/plan/src/
├── lib.rs       descriptors (+5 actions, list/show inputs and outputs), dispatch, revalidate (+rank, +weights); add calls the first-sight pass after its write
├── item.rs      Extension gains `rank: Option<String>`; to_value gains position/planned/score
├── score.rs     NEW, pure: Weights, factors, Breakdown, proposed order           (RG-ST06-2.x)
├── stack.rs     NEW, pure: rank keys (between), stack order, insertion position, move, apply, first-sight plan   (RG-ST06-1.x, 3.x)
├── current.rs   NEW, pure: current gesture, pinned question, urgent question, announcement   (RG-ST06-4.x, 5.x)
└── actions.rs   NEW, I/O: now, move, apply, weights.show, weights.set; the shared "load the stack, run first sight, build the inputs" step
crates/plan/tests/plan.rs        rules on the core simulators (`sim`)
crates/cli/tests/plan.rs         CLI rows: positions, now, announcement across two invocations, weights
```
Three pure files named as the cadre plans (`item`, `score`, `current`) plus `stack.rs` for the order; the I/O is kept out of them so every rule is a function of values (replicas, clocks and counting stores are simulated at the I/O boundary only). `actions.rs` exists only to keep `lib.rs` under ~800 lines; it holds no rule.

## Existing patterns to follow
| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| One record per item extension, scalar canonical-JSON fields, `decode` returns the first bad field | `plan/item.rs` | Yes | `rank` is a JSON string; absent = never ranked. |
| First write of a record writes all fields (ST-05 P-5) | `plan/lib.rs::own_changes` | Yes | The five fields, `rank` included, written together; a rank write on an agent item without a record writes the four defaults too. |
| `Pile::load` once per call, all decisions on values | `plan/lib.rs` | Yes | Extended with `edges` and the `settings` and `view` records. One read of each per call (RG-ST06-G.2). |
| `write(view, own, ops)` one atomic apply | `plan/lib.rs` | Yes | First-sight, move, apply: one `apply_items` with only `own` changes. |
| Surface-neutral result document built by `to_value`; the renderer prints it | `plan/item.rs`, `core::render` | Yes | `breakdown`, `current`, `question` are objects in that document; nothing is formatted by the module. |
| Integer-only arithmetic, `no_std` | crate attribute | Yes | Factors in thousandths; no floats (RG-ST06-2.1). |
| Descriptor groups: a path that prefixes another is a group | `core::catalog` | Yes | `plan.weights.show`, `plan.weights.set`. `plan.list` and `plan.show` keep their ST-05 names. |

## Interfaces

### Pure rules (new)
```
Weights { priority, fits, urgency, short, unblocks : u32 0..=100 } ; Weights::default() ; Weights::decode(record) -> (Weights, [(field, bad value)])
Inputs  { id, created, ext: Extension, unblocks: usize, capacity: Option<u32 available minutes> }   // what a score needs, built by actions.rs
Factors / Breakdown { per factor: value (thousandths or Unknown), weight, contribution } ; score ; score_max
proposed_order([Inputs], Weights, max_unblocks) -> [id]
rank:  between(Option<&str>, Option<&str>) -> String      // strictly between; None = open end
       spread(n) -> [String]                                // n increasing keys, for apply
stack_order([(id, Option<rank>)]) -> [id]                   // (rank, id); unranked excluded
first_sight(stack, unranked in (created, id) order, scoring fn, current fn) -> [(id, rank)]   // RG-ST06-3.1/3.2
move_to(stack, id, p) -> Result<[(id, rank)], OutOfRange>   // may return several writes only on rank ties
apply(stack, proposed) -> ([(id, rank)], moved)
current(stack, playable set, items) -> Option<id> ; pinned_question(items) -> Option<id> ; urgent_question(items, pinned) -> Option<id>
announce(shown: Option<id>, now_current: Option<id>, facts about `shown`) -> Option<Announcement{ reason }>
```
No trait: there is one implementation of everything (AGENTS.md). Scoring takes `capacity: Option<_>` as a plain argument, which is how the later agenda module plugs in without a port today.

### Consumed from the foundation (all merged)
`arbitre_core::{playable, unblocks, Item, Edge, Recipient, StoredStatus, ItemOp, is_work}` and `ModuleStore::{items, edges, records, state, apply_items, device}`. `unblocks` is called once per stack item for `max_x unblocks(x)`: O(n × (n + e)); measured at 1,000 (R-1).

### Stored records (cadre table, refined)
| Record | Fields | Writer |
|---|---|---|
| `plan/item/<id>` | + `rank` (string) | first sight (add, any reading action), move, apply |
| `plan/settings` | `w_priority`, `w_fits`, `w_urgency`, `w_short`, `w_unblocks` (JSON integers); absent = default | `plan.weights.set` |
| `plan/view/<device hex>` | `shown` (item id, or absent) | `plan.now`; cleared by the pilot's `done`, `delete`, `move`, `edit` on that item |

### Actions (descriptors)
`plan.now` (output: `announcement`, `current`, `question`, `urgent`, `waiting`, `hint`, `note`), `plan.move` (`id`, `to` integer min 1), `plan.apply` (output `moved`, `note`), `plan.weights.show`, `plan.weights.set` (five optional integers 0..=100: allowed, only booleans and lists are barred as optional inputs). `plan.list` inputs `scores` (enum `yes`), `order` (enum `stack`, `proposed`), `status`; `plan.show` output gains `breakdown`.

### Flows
1. **`plan list` / `show` / `now`**: `Pile::load` (items, edges, `item` and `settings` records, the view record for `now`) → `first_sight` over unranked active pilot work items → if any, one `apply_items` writing ranks → rebuild positions in memory → build the document. The write is the only one a read action performs (plus `now`'s `shown`).
2. **`plan add`**: ST-05 write, then the same first-sight pass in a second transaction before the result is built (so the output carries `position`). If the process stops between the two, the item is ranked by the next reading action (RG-ST06-3.2): this is why the pass runs at every read. Two transactions instead of one is deliberate (the new item's score needs the stored item); a single-apply variant needs a virtual `Item` and is not worth it.
3. **`plan move` / `apply`**: load, first sight folded into the same apply, pure `move_to` / `apply`, one `apply_items`; `move` clears the device's `shown` when the moved item equals it (one more own change in the same apply).
4. **`plan now`**: current, question, urgent question, announcement from pure functions; `shown := current` written in the same call; the announcement is computed from `shown` before it is overwritten.
5. **`done` / `delete` / `edit`**: ST-05 handlers gain one own change (`view/<device> shown` cleared when it equals the item).

## Decisions of the architecture (within the specs' latitude)
- **A-1 — Ranks are strings compared as bytes, and `(rank, id)` is the stack order.** Equal keys from a merge never produce two items at one position; a move next to a tie rewrites neighbours' ranks only then (RG-ST06-1.3). `apply` rewrites with `spread`. Key growth after many insertions at one point is bounded in practice; When an insertion or move would produce a key over 64 characters, the same apply re-spreads every rank (positions unchanged; specs US-3 row 16); no error, no surface message.
- **A-2 — No new dependency.** A fractional-index crate is not added; `between` is ~40 lines. A dependency would be a foundation amendment.
- **A-3 — Weights are one record, not five.** One `plan/settings` record keeps `weights.set` atomic.
- **A-4 — Reads write ranks authored by the calling surface, not `System`.** `ModuleStore` fixes the author at construction; the cadre's "`System`" is not reachable without a core change. The writes are still the module's own namespace and fully replayable. The DA checks this against "reads have no effect" of `plan.list` (RG-ST06-CONFLIT-1).
- **A-5 — `plan.now` is declared mutating** (it writes `shown`); `plan.list`/`plan.show` are declared read: their first-sight write is bookkeeping that is idempotent and not observable except through positions, which the pilot would see anyway. If the conformance or a surface policy (read-only assistant) objects, first sight moves to the first mutating call and reads show unranked items last (fallback written in the specs' Dependencies).
- **A-6 — No `Item` construction in the pure layer.** The I/O step builds `Inputs`; the pure functions never see the store (cheap tests, simulators only where specs require them).
- **A-7 — The pilot's `shown` clearing is in the ST-05 handlers, not in a hook.** Four places (`done`, `delete`, `edit`, `move`), one helper.

## Classification DDD
| Component | Zone | C-TDD rigour |
|---|---|---|
| `score.rs`, `stack.rs`, `current.rs` (pure rules) | Core | Full: properties on simulated streams; mutation suspended this sprint, catch-up at the sprint's end on these three files |
| `actions.rs`, `lib.rs` wiring | Core (thin) | Full tests, no logic of their own |
| Descriptors and output keys | Supporting | Conformance + CLI acceptance |
| `zones.toml` | — | `Full = ["crates/plan/src/**"]` unchanged (ST-05) |

## Dependencies
**Internal:** `arbitre-core` only (unchanged crate graph, `scripts/lib/graph.py` already allows `arbitre-plan → arbitre-core`). **External:** none; `jiff` already declared. No network.

## Constraints and limits
- **Frozen contract**: nothing in `arbitre-core` changes; the generic conformance and the parity test run with the five new actions and must pass without edits (a lane F file is not touched).
- **no_std + alloc** for `arbitre-plan`, integer arithmetic.
- **Performance**: constant number of store reads per call (PROP-ST06-4); measured wall time on 1,000 items on SQLite, 500 ms threshold (RG-ST06-G.2). Cost drivers: `unblocks` for every item (O(n²)), `records("item")` (cadre § "Relecture de toute la catégorie"); if over, a batch `unblocks` or a derived projection is a **separate** follow-up (a core / adapter amendment), not ST-06.
- **Migration**: none. Existing items have no `rank`: first sight ranks them in creation order with the scores of that moment, once.
- **Sync**: ranks are last-write-wins per record field; the order stays total thanks to the id tie-break (CONFLIT-2).
- **Output**: `position` and `planned` on every list line; `breakdown` identical to JSON because it is the same document.

## Anti-patterns and debt met
| Where | Impact | Recommendation |
|---|---|---|
| `crates/plan/src/lib.rs` (564 lines, handlers + descriptors + loader) | grows by ~300 | new handlers in `actions.rs`; do not refactor ST-05 handlers beyond the `shown` helper |
| `crates/core/src/ports.rs.bak` committed | none for ST-06 | boy-scout: noted for ST-A1 owners, not touched here |
| `ModuleStore::item(id)` rereads all items | none: handlers use `Pile` | none |
| ST-05 open points (done→deleted workaround, control characters in titles) | `now` prints titles | titles go through the same renderer escaping as ST-05; no new handling |
