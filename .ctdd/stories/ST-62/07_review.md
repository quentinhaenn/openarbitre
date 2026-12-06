# ST-62 review (phase 8)

`reviewer` and `ponytail:ponytail-review` were invoked; they return instructions, applied here.

## reviewer

Verdict after fixes: approved.

| Rule | Status | Evidence |
|---|---|---|
| RG-ST62-1, 2 (index, facets, rebuild) | covered | `crates/sqlite/tests/facet.rs` (lookups, normal form, move, delete, legacy open, rebuild equals upkeep) |
| RG-ST62-3 (fallback to full) | covered | answers and `memory reconcile` go through `Snap::load` (existing tests); `reads.rs` shows the full pass reads the big categories |
| RG-ST62-4 to 7 (contradictions, promotions, alerts, open count) | covered | `crates/memory/tests/incremental.rs`: two stores, same random writes, equal questions, items and group record after every step; the written-out scenario |
| AC-62.2 no whole big category | covered | `crates/memory/tests/reads.rs` (spy store) |
| AC-62.1 ST-41 and ST-42 tests unchanged | covered | no existing test file edited |
| AC-62.6 measure | covered | `memory_cost.rs`, decision record |

Finding fixed during the story: `Snap::apply` pushed a re-asserted edge next to its retired copy, so the stored alert count (and the title right after the write) kept an alert the store no longer had; the full pass hid it by recomputing on the next write, the incremental count carried it. `apply` now replaces the edge by id (found by the property test, minimal case classify, retire the edge, classify again, assert).

Mutation testing is suspended during sprint v4.1 (AGENTS.md); not run.

## ponytail-review

- `reads.rs`, `incremental.rs`: leftover `let _ =` lines and an unused import: deleted.
- `part.rs`: `Load::first(kind: u8, ..)` uses numeric kinds; kept, one place, four values (`yagni` to name them).
- `memory_cost.rs`: the population loop is copied from the first test; left, local measurement code (could become a helper when a third test needs it).
- `commit_full` next to `Ctx::full`: both are needed (`memory reconcile` must be full whatever the context; the test reference sets the context).
net: -6 lines applied.
