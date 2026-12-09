# ST-121: plan

Foundation amendment (port in `crates/core`, implementation in `crates/sqlite`, like `TextIndex`/`facet`); algorithms in `crates/memory/src/kg/` (`no_std`). Zone Full throughout. One commit per task, in order.

### T-1 Port and index upkeep (AC-1, AC-2)
- Files: `crates/core/src/edge_index.rs` (trait, `EdgeDecl`, `Bucket`, `Row`), `crates/core/src/sim_store.rs` (in-memory implementation), `crates/sqlite/src/edge.rs` (schema, upkeep called beside `index::upkeep` and `facet::upkeep` in `apply_local` and `apply`, rebuild on version bump), `crates/memory/src/kg/decl.rs` (the declaration for `kg-node`, `kg-triple`, `kg-trace`).
- RED (`crates/sqlite/tests/edge.rs`, and the same cases on `SimStore`): after one triple, exactly two `adj` rows with literal key values; a symmetric triple found from both ends; `unlink` removes both rows; a write that fails later in the same transaction leaves no row (fault VFS, as `crash.rs`); deleting the index tables and reopening rebuilds the same rows; heads: chain `a1 <- a2 <- a3`, `x derives_from a1` is reachable from `a3`, `a4 supersedes a3` re-keys it under `a4`.

### T-2 Constraints in the transaction (AC-3)
- Files: `crates/sqlite/src/edge.rs`, `sim_store.rs`.
- RED: `a -> b -> c` then `c -> a` on an acyclic relation: refused, nothing written, constraint id returned; a diamond passes; a second active triple into a one-active-in target refused; `supersedes` functional and inverse functional; the same cycle arriving by `apply` (merge): written, and the report lists the violation with the triple ids.

### T-3 Search (AC-4, algorithms 1 and 2)
- Files: `crates/memory/src/kg/search.rs`.
- RED (`crates/memory/tests/kg_search.rs`, on `SimStore`): `cheapest_k_exact` (1000 neighbours at cost 1, one at cost 0 by another path, `k = 3`: the cost-0 node then the two most recent; fewer than 10 `next` calls, counted); `unreadable_never_enumerated` (no `next` on a bucket of another project); `reported_once_at_cheapest` (one node at cost 1 in state A and 3 in state B: once, with A's `λ`); `ties_by_recency_then_id` (literal order); a withdrawn node never reported.

### T-4 Automata and context_for (AC-5, AC-6, algorithm 3)
- Files: `kg/automata.rs` (tables as data), `kg/context.rs`.
- RED: the worked example of 3.4 (`[f1 (0, symbol), d2 (1, motivated), d1 (3, ancestor)]`); `neighbourhood(n, 0) == []`; a contradicting decision reported `conflict`, its neighbours not; `file:r1:src` seeds `file:r1:src/a.rs`, not `file:r1:srcx.rs`; freshness `fresh`, `to_recheck`, `unresolved` with a fake `Anchors`.

### T-5 Full text on statements (AC-7)
- Files: `crates/sqlite/src/index.rs`, `crates/core/src/record_index.rs`.
- RED: a `kg-node` statement found by a word of it, in its scope only; a withdrawn node not found.

Coder: Sonnet; hardest story. Receives the red commit, this plan, `kg-traversal.md`.
