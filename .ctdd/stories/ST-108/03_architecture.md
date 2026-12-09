# ST-108: architecture

Nothing moves between crates.

| Rule | Where | Change |
|---|---|---|
| RG-108-1.1, 1.2 | `sqlite/src/lib.rs` `apply`, `advance_watermark` | detect the no-op inside the IMMEDIATE transaction; skip `set_clock` and inserts; watermark upsert guarded by `WHERE excluded.mark > mark` |
| RG-108-1.4 | `sqlite/src/lib.rs` `open_once`, `index::ensure`, `facet::ensure` | test first; fix only a step that writes on an up-to-date store; no step skipped |
| RG-108-2.1 | `sqlite/src/lib.rs` `check_all` | `advance` through `self.exec` |
| RG-108-3 | `sqlite/src/index.rs` | short-words-only path becomes a Rust scan of the partition; reuse `words`, `MIN_TERM` |

No new dependency, no schema change.
