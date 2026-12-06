# ST-62 plan

One PR.
- T-1 core: `record_index.rs` (`Facet`, `FACETS`, `facet_keys`, `normal_form`, `RecordIndex`), `SimStore` impl; memory re-exports `normal_form`. Test: `facet_keys` (string, list, normal, absent, deleted).
- T-2 sqlite: `facet.rs`, `ensure` at open, `upkeep` in `apply_local` and `apply`, `RecordIndex` impl, hooks `facets()` and `rebuild_facets()`. Tests: rebuild equals upkeep; lookup after withdraw/delete; a store opened without the table fills it.
- T-3 memory: `Pile::small`, `part.rs` (`Load`, `Part`, `Snap::load_part`), `plan(.., part)`, `commit` incremental by default, `commit_full`, `Ctx::full`, group `alerts` field. Bounds `RecordIndex` on the writing operations.
- T-4 tests: `crates/memory/tests/incremental.rs` property (inc vs full equal after each step) and the written-out scenario; wrong case: skip one neighbour, watch it fail.
- T-5 measure: extend `memory_cost.rs` to 5,000 with the breakdown; numbers and ceilings in `docs/decisions/ST-42-memory-vocabulary.md`; fix the "double read" sentence.
- T-6 `scripts/ci.sh`, phase 8 review, PR body.
