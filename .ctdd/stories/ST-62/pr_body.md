## ST-62: a memory write reconciles only what it touches (closes #150)

One assertion cost 135 ms on 1,000 pieces and grew linearly: each write read eight whole categories to recompute contradictions, promotions and alerts. It now reads the neighbours of what it touches through an index; the memory part is flat.

### Foundation amendment (CONTRIBUTING, "Frozen contract")

A new port `RecordIndex` in `arbitre-core` (with `Facet`, `FACETS`, `facet_keys`; `normal_form` moves from `arbitre-memory`, which re-exports it), implemented by `SimStore` (scan) and `SqliteStore` (table `index_facet_v1`, kept in the write transaction, rebuilt when missing). No existing type or record layout changes; the `memory-question/group` record gains a derived field `alerts`. Chosen by Quentin (A-1, A-2 in `.ctdd/stories/ST-62/arbitrations.md`). `scripts/lib/graph.py` needs no change (core stays the only dependency).

### Measured (`memory_cost`, one assertion, N pieces; details and breakdown in `docs/decisions/ST-42-memory-vocabulary.md`)

| | N = 1,000 | N = 5,000 |
|---|---|---|
| before | 139 to 159 ms | 1,841 ms |
| after | 20 to 22 ms | 94 ms |
| reconcile read + compute, after | 0.12 ms | 0.11 ms |

The growth that remains is `apply_items` in core scanning every item (15 ms, 91 ms), plus the commit's `F_FULLFSYNC` floor (about 4 ms; settings unchanged: WAL, `synchronous=FULL`, `fullfsync=ON`). Both are named ceilings in the decision record, not touched (A-2).

### Where to look

- `crates/memory/src/part.rs`: the snapshot of an incremental write (subjects, promotion names, alert ids); `reconcile.rs`: `plan(.., Option<&Part>)` shares the full pass's code; `commit` is incremental, `commit_full` and `Ctx::full` reconcile everything; vocabulary, compatibility and question events fall back to the full pass.
- `crates/sqlite/src/facet.rs`: the table and its upkeep. The delete by `(category, id)` needed a second index (first version scanned the table: 323 us per record at 5,000, now 26 us flat).
- Declared limit: records received from another device without a reconcile are caught by the next full pass or vocabulary change, not by an unrelated write.

### Trade-offs

- A bug fixed on the way: `Snap::apply` kept a retired copy of a re-asserted edge, so the title right after the write could keep an alert the store no longer had (found by the property test).
- Not done: maps in the quadratic loops (they now run only in the full pass).

### Wrong cases tried

Each made the equivalence test fail (and was reverted): skipping the sources of edges into a touched knowledge; reading no promotion usages; zeroing the alert count before the write; ignoring the subjects of open contradiction questions. Also seen failing: the first run without the edge fix.

### Tests

`crates/memory/tests/incremental.rs` (full store vs incremental store, 1,500 random sequences run once by hand, 48 in CI), `reads.rs` (no whole big category), `crates/sqlite/tests/facet.rs`; existing ST-41 and ST-42 tests untouched.
