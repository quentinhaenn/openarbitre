# ST-105: architecture

Nothing moves between crates; every fix lands where the defect lives.

| Rule | Where | Change |
|---|---|---|
| RG-105-1 | `core/src/store.rs` (trait), `core/src/sim_store.rs`, `sqlite/src/lib.rs`, `core/src/item.rs` (`apply_items`), `plan/src/lib.rs` (`add`) | new `Store::peek_stamp(pt) -> Result<Stamp, StoreError>`: read the clock row, `HybridClock::issue` on a copy, no write. One helper `item::seed(device, stamp)` shared by `apply_items` and `plan::add`. |
| RG-105-2 | `core/src/graph.rs` | collect non-deleted children first, then test non-empty and all done |
| RG-105-3 | `core/src/item.rs` | `decode_item` ends with `valid(&item)`; `valid` gets a `due` check (jiff `civil::Date` parse plus a length-10 check; jiff is already a core dependency, `catalog.rs:305`) |
| RG-105-4 | `core/src/value.rs` | `escape` handles the surrogate pair; `object` refuses a key already present |
| RG-105-5 | `sqlite/src/lib.rs` | `apply` and `advance_watermark` detect the no-op before `set_clock` / `INSERT` (read first, take `IMMEDIATE` only if there is a write, re-check inside); `open_once` skips `wal`/`advance`/`ensure` when `!options.create`; `check_all` calls `advance` through `self.exec` |
| RG-105-6 | `sqlite/src/index.rs` | fallback joins with `OR`; the scan compares Rust-lowercased text (lowercase at index time into a column, or register a SQL function in `ensure`); pick the smaller diff at skeleton time |

No new dependency. `Store::peek_stamp` is the only contract addition. Principal and Dispatcher are ST-106.
