# ST-121: knowledge graph v2, index and traversal (chantier 3)

Specs: `.ctdd/cadre/kg-model/kg-traversal.md` (all sections). Needs ST-120.

## Need
Reads of the knowledge graph cost what their budget needs, never what a node's degree is, never show an edge the caller may not read, and rank results by a defined cost.

## Acceptance criteria
- AC-1 A local index file `kg-index.sqlite` next to the store holds `key`, `node`, `adj` exactly as `kg-traversal.md` 2.1 (integers, `WITHOUT ROWID`, recency in the key). It is derived: deleting it rebuilds it; it records the store position it has indexed and **catches up** from `writes_since(position)` before every read and every validation.
- AC-2 Rows of every version of a `supersedes` chain are keyed under the chain's head; a walk reaching an old version reports the head and sees the triples of the whole chain (2.3, pilot choice a).
- AC-3 `Search` (algorithm 2) returns the `k` cheapest nodes, ties by `(recency, id)`, deterministic; only buckets of `R(c)` are opened (INV-KG-4); a node is reported once, at its cheapest accepting state, with `λ`.
- AC-4 The automata `lineage`, `neighbourhood(hops)` and `context` are data (tables of `kg-traversal.md` 3.2 to 3.4), not code paths; `neighbourhood(n, 0)` is empty; `contradicts` ends a walk because `Conflict` has no outgoing transition.
- AC-5 `context_for(symbols, files, dirs, project, k ≤ 50)` seeds as algorithm 3 and reports freshness per pick: `fresh`, `to_recheck` (a code anchor's current hash differs from the triple's revision) or `unresolved` (the anchor no longer exists).
- AC-6 Graph checks of section 7 run on the index: `ClosesCycle` for `derives_from`, `refines`, `supersedes`; at most one active `answers` per Question and `defines` per Concept; `confirms` and `refutes` on one Hypothesis.
