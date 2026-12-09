# ST-106: architecture

Nothing moves between crates; every fix lands where the defect lives.

| Rule | Where | Change |
|---|---|---|
| RG-106-1 | `core/src/store.rs` (trait), `core/src/sim_store.rs`, `sqlite/src/lib.rs`, `core/src/item.rs` (`apply_items`), `plan/src/lib.rs` (`add`) | new `Store::reserve_stamp(pt) -> Result<Stamp, StoreError>`: one IMMEDIATE transaction reads the clock row, `HybridClock::issue`, writes the row back. One helper `item::seed(device, stamp)` shared by `apply_items` and `plan::add`. Store doubles delegate to their inner store (`memory/tests/reads.rs:19`, `plan/tests/props.rs:350`). |
| RG-106-2 | `core/src/graph.rs` | collect non-deleted children first, then test non-empty and all done |
| RG-106-3 | `core/src/item.rs` | `decode_item` ends with `valid(&item)`; `valid` gets a `due` check (jiff `civil::Date` parse plus a length-10 check; jiff is already a core dependency, `catalog.rs:305`) |
| RG-106-4 | `core/src/value.rs` | `escape` handles the surrogate pair; `object` refuses a key already present |

No new dependency. `reserve_stamp` is the only contract addition. `sqlite/src/lib.rs` is shared with ST-108: this story merges first.
