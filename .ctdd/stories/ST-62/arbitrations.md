# ST-62 arbitrations

## A-1 (blocking): a flat write needs a derived projection and a new port in `arbitre-core`

Measured 2026-12-06, `cargo test --release`, Apple M4 Pro, one assertion on a store of N pieces (2 attestations and 2 edges each, no withdrawn), same shape as `memory_cost.rs`:

| N | `records()` per category: knowledge / item / attestation / edge | sum | assertion |
|---|---|---|---|
| 1,000 | 7 / 14 / 33 / 33 ms | 87 ms | 173 ms |
| 5,000 | 39 / 81 / 185 / 181 ms | 486 ms | 1,809 ms |

Findings:
1. There is no double read. `commit` calls `Snap::load` once (`Pile::load`: attestation, edge, tbox-version, question, seen; then knowledge, item, compatible); `build_assert` only does keyed `state` reads. The decision record's "loads once more" is imprecise. Merging reads gains nothing.
2. A write reads 8 full categories: about 87 ms at 1,000, linear. These scans alone exceed the 50 ms target by 1.7x and grow 5.6x at 5,000.
3. Beyond the scans there is quadratic CPU in `reconcile.rs` (assertion minus scans: 85 ms at 1,000, 1.3 s at 5,000): `contradictions` pairs every `kind_of` edge with every other (`kind_of[i+1..]`, with `normal_form` inside), `Snap::author_of` is a linear `find` per edge in `usages`, `Pile::edge_alert` and `knowledge_alert` scan attestations and edges per record. Fixable with maps, no port change; worth about 70 ms at 1,000.
4. Flat is impossible with the frozen `Store`: it offers keyed reads by record id and `records(module, category)` (a full category). The neighbours a write must reconcile (edges from or to a subject, same relation name; attestations of a knowledge; the unseen-alert count) have no key: edge ids are hashes, attestation ids are random, the edge's `from`/`to` are fields. `TextIndex` indexes title and kinds only.

So "reconcile only what the write touches, through the existing index or keyed reads" cannot hold. The smallest derived projection is a rebuildable SQLite table (like `index_knowledge_v1`, INV-ST41-2) giving edges by `from`, by `to` and by name, attestations by knowledge, and the unseen-alert count, kept by `index::upkeep`. Reading it needs a port next to `TextIndex`. Crate edges (`scripts/lib/graph.py`) allow `arbitre-memory` and `arbitre-sqlite` to depend on `arbitre-core` only, so the port must live in `arbitre-core`: a foundation amendment (CONTRIBUTING, "Frozen contract").

Options for the pilot:
- **A. Amend the contract**: new port in core (`MemoryIndex`), derived tables in `arbitre-sqlite`, incremental reconcile in `arbitre-memory` plus the equivalence property test. Meets the target and is flat. Largest change; the in-memory `sim` store needs an implementation too.
- **B. No amendment, CPU only** (finding 3): about 100 ms at 1,000, about 600 ms at 5,000 (estimate). Does not meet the target.
- **C. No amendment, faster scans inside `SqliteStore::records`** (a derived table of folded record states, same trait): scans may drop several times (not measured), linear still; may reach 50 ms at 1,000, not flat. Can be combined with B.

Recommendation: A, with B done first inside the same story (it also removes the quadratic term the incremental path would still hit in `memory reconcile`). Nothing implemented: waiting for the amendment decision.
