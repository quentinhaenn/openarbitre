# ST-62 - A memory write that does not scale with the store (issue #150)

Need (Quentin, 2026-12-06): one memory assertion costs 135 ms on 1,000 pieces (ST-41: 25 ms) and grows linearly: each write rereads the whole store to recompute contradictions, promotions and alerts.

Goal: the memory part of a write reads and recomputes only the neighbours of what it touches, through an index, so it stops scaling with the store. Behaviour unchanged. Measured, no fixed threshold beyond "flat in the memory part" (A-2).

Out of scope, named ceilings (decision record "Measured costs"): the commit's `F_FULLFSYNC` (about 4 ms, settings unchanged), and `apply_items` in core, which scans every item on each item write (15 ms at 1,000, 98 ms at 5,000). Not touched ("over-engineering until a real need shows").

Foundation amendment (CONTRIBUTING, "Frozen contract"), declared here and in the PR body: a new port `RecordIndex` in `arbitre-core` (with `Facet`, `FACETS`, `facet_keys`, and `normal_form` moved from `arbitre-memory`), implemented by `SimStore` and `SqliteStore`. No existing type or record layout changes; one field `alerts` is added to the `memory-question/group` record (a derived count).

Acceptance:
- AC-62.1 Every ST-41 and ST-42 test stays green, unchanged.
- AC-62.2 A write that touches records reads no whole `attestation`, `knowledge-edge`, `knowledge` or `item` category for its reconcile; it reads the small categories (questions, versions, compatible, alert-seen) and the index.
- AC-62.3 Incremental reconcile gives the same questions, items and group record as the full reconcile (property test over random write sequences, full store vs incremental store, equal after every step).
- AC-62.4 `memory reconcile` stays the full pass; a vocabulary, compatibility or question change reconciles in full.
- AC-62.5 The index is derived and rebuildable: rebuilt from the log it equals the one kept by writes (test), and it is created and filled when a store without it is opened.
- AC-62.6 `crates/cli/tests/memory_cost.rs` measures 1,000 and 5,000 pieces and breaks one assertion down; numbers in `docs/decisions/ST-42-memory-vocabulary.md`.
