# ST-121: plan

Module `crates/memory/src/kg/index/`. `rusqlite` becomes a dependency of `arbitre-memory` (third user after `crates/sqlite` and `crates/codegraph`: one amendment line in `docs/decisions/ST-01-dependencies.md`). Zone Full.

### T-1 Index, interning, catch-up (AC-1)
- Files: `kg/index/schema.rs` (the three tables, `meta(position, version)`), `kg/index/catchup.rs` (`fn catch_up(store, conn)`: decode `kg-node` / `kg-triple` writes since `position`, insert two `adj` rows per triple, one per direction).
- RED (`kg_index.rs`, `SimStore` + temp dir): after one triple, `adj` has exactly two rows with the literal key values; a symmetric triple is found from both ends; deleting the file and reading again gives the same rows; a second catch-up with no new write changes nothing (row count and `position`).

### T-2 Heads (AC-2)
- Files: `kg/index/heads.rs`.
- RED: chain `a1 <- a2 <- a3` (`a2 supersedes a1`, ...), `x derives_from a1`: `head(a1) == a3`; the rows of `x`'s triple are reachable from `a3`; adding `a4 supersedes a3` re-keys them under `a4`.

### T-3 Search (AC-3, algorithms 1 and 2)
- Files: `kg/index/search.rs` (`Cursor`, `Next`, `search(caller, automaton, seeds, k)`).
- RED (`kg_search.rs`):
  - `cheapest_k_exact`: a node with 1000 neighbours at cost 1 and one at cost 0 through another path, `k = 3`: the cost-0 node first, then the two most recent of the 1000; the number of `Next` calls is below 10 (counter on the cursor).
  - `unreadable_never_enumerated`: neighbours in project Q, caller bound to P: none returned, and `Next` is never called on a Q bucket.
  - `reported_once_at_cheapest`: a node reachable at cost 1 (state A) and 3 (state B) is reported once with A's `λ`.
  - `ties_by_recency_then_id`: three neighbours at equal cost, stamps known: literal order.

### T-4 Automata and context_for (AC-4, AC-5, algorithm 3)
- Files: `kg/automata.rs` (the three tables as data), `kg/context.rs` (`context_for`, `Freshness` via a `trait Anchors { current_hash(&Ref) -> Option<String> }`, implemented by the CLI over codegraph in ST-122).
- RED: the worked example of `kg-traversal.md` 3.4 (`[f1 (0, symbol), d2 (1, motivated), d1 (3, ancestor)]`); `neighbourhood(n, 0) == []`; a contradicting decision is reported `conflict` and its own neighbours are not; a file seed `file:r1:src` matches `file:r1:src/a.rs`, not `file:r1:srcx.rs`; freshness `fresh`, `to_recheck`, `unresolved` with a fake `Anchors`.

### T-5 Graph checks (AC-6, algorithm 4)
- Files: `kg/index/checks.rs`.
- RED: `ClosesCycle` true on `a -> b -> c` + `c -> a`, false on a diamond; second active `answers` on one Question refused; `confirms` then `refutes` on one Hypothesis refused.

Coder: Sonnet; the hardest story, tasks in order, one commit per task. Receives the red commit, this plan, `kg-traversal.md`.
