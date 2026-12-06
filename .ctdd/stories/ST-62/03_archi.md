# ST-62 architecture

Decisions:
1. **A generic facet index, not a memory-specific one.** The port knows categories and fields (`Facet`), not contradictions or promotions: the memory crate decides what to look up. Keys come from one pure function in core (`facet_keys`) used by the SQLite table and the sim store, so they cannot drift. `normal_form` moves to core for the same reason (it keys the table); `arbitre-memory::tbox` re-exports it.
2. **The port lives in `arbitre-core`** because `scripts/lib/graph.py` lets `arbitre-memory` and `arbitre-sqlite` depend on core only. No `graph.py` change.
3. **Derived table in `arbitre-sqlite`**, `index_facet_v1 (category, field, normal, key, id)`, `WITHOUT ROWID`, kept by `facet::upkeep` in the write transaction next to the FTS upkeep; rebuilt at open when missing (`ensure`), like `index_knowledge_v1`.
4. **Incremental reconcile = the same `Snap::plan` over a smaller snapshot** (`part.rs`, `Snap::load_part`), not a second algorithm: the pair, usage and proposal code is shared; only the snapshot, the name filter, the open count and the alert count differ (`Option<&Part>`). Open questions are re-checked in the same universe, so lifting uses the full pass's rule.
5. **The alert count is stored** in the group record (`alerts`), the smallest derived value that makes the total computable without scanning alerts. A record without it forces the full pass once.
6. **Fallback to the full pass** for any vocabulary, compatibility or question event (the vocabulary changes everything), and for `memory reconcile` (`Ctx::full`, `commit_full`).
7. Not done (ceilings in the decision record): `apply_items` scan, fsync floor, maps in the quadratic loops (B), only if a loop still shows in the measure.
