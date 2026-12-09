# ST-121: knowledge graph v2, index and traversal (chantier 3)

Specs: `.ctdd/cadre/kg-model/kg-traversal.md`. Needs ST-120. Pilot decision 2026-12-10: the index is kept by the store, in the write's transaction.

## Need
Reads of the knowledge graph cost what their budget needs, never a node's degree, never show an edge the caller may not read, rank results by a defined cost; graph constraints hold even under concurrent writes.

## Acceptance criteria
- AC-1 A foundation port in `crates/core` (`EdgeIndex`: `next(bucket, after)`, `head(node)`, plus a declaration of edge records and per-relation constraints as data) is implemented by `crates/sqlite` (tables `key`, `node`, `adj` of `kg-traversal.md` 2.1) and by `SimStore`. The store updates it in the same transaction as each write, like `index.rs` and `facet.rs`; a version bump rebuilds it on open. The foundation never names a class or relation of the model: it reads the declaration.
- AC-2 `unlink` (a `Delete` of a triple) removes both rows; a withdrawn node (latest trace) is not reported by any walk. Rows of every version of a `supersedes` chain are keyed under the chain's head (2.3, pilot choice a).
- AC-3 Declared constraints (acyclic, functional, inverse functional, at most one active in) are checked inside the write's transaction against the committed state: a local write that violates one is rolled back whole with the constraint's id; a merged write is kept and its violations returned in the apply report.
- AC-4 `Search` (algorithm 2) returns the `k` cheapest nodes, ties by `(recency, id)`, deterministic; only buckets of `R(c)` are opened (INV-KG-4); a node is reported once, at its cheapest accepting state, with `λ`.
- AC-5 The automata `lineage`, `neighbourhood(hops)` and `context` are data (tables 3.2 to 3.4); `neighbourhood(n, 0)` is empty; `Conflict` has no outgoing transition.
- AC-6 `context_for(symbols, files, dirs, project, k ≤ 50)` seeds as algorithm 3 and reports freshness per pick: `fresh`, `to_recheck`, `unresolved`, through a port `Anchors { current_hash(&Ref) -> Option<String> }`.
- AC-7 The store's full-text index covers the statements of `kg-node` records.
