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

## A-1 answer (Quentin, 2026-12-06)

Option A: a port in `arbitre-core` (with its `sim` implementation), derived rebuildable tables in `arbitre-sqlite` kept in the write transaction, incremental reconcile in `arbitre-memory`, equivalence property test, `memory reconcile` stays the full pass. B only if a loop still shows after the index. Fix the decision record's "double read" sentence. `membership.rs` (ST-49) out of scope. Amendment declared in the story and PR body; a `scripts/lib/graph.py` change would go in a separate `st-62/ci` branch.

Design sketch (not built): a generic facet index (`records_by(category, field, key)`) over `arbitre/knowledge-edge` (`from`, `to`, normalized `name`, normalized `to`), `attestation` (`knowledge_id`) and `knowledge` (normalized `kinds`); keys come from one pure function in core shared by the sqlite table and the sim store (`normal_form` moves to core). Incremental reconcile loads: the subjects of touched edges and knowledge (plus the sources of single-valued or `contradicts` edges into them, plus the subjects of open contradiction questions), the promotion names they use (plus open promotion keys), the alert delta of touched ids (running alert count stored in the `group` record), and always the small categories (questions, versions, compatible, alert-seen). A `Version`, `Compatible` or `Question` event falls back to the full pass.

## A-2 (blocking): the new target (5 ms at 1,000, flat) is out of reach of A alone

Quentin's addition: assertion under 5 ms at 1,000 pieces, flat to 5,000; break the cost down; report SQLite settings.

Settings today (`SqliteStore::settings()`): `journal_mode = wal`, `synchronous = 2 (FULL)`, `fullfsync = ON`, `checkpoint_fullfsync = ON`.

Measured 2026-12-06, release, Apple M4 Pro, store of N pieces (2 attestations, 2 edges each):

| Step | N = 1,000 | N = 5,000 |
|---|---|---|
| Whole assertion (today) | 159 ms | 1,841 ms |
| `Snap::load` (reconcile read, 8 category scans) | 88 ms | 531 ms |
| `apply_items`: `read_items` (full `item` category scan, in core) | 15 ms | 98 ms |
| `apply_items` of one item create, nothing else | 19 ms | 104 ms |
| Bare `apply_local` of one field (commit with fullfsync, no item, no memory) | 4.0 ms | 4.7 ms |
| Rest (reconcile compute, quadratic loops): assertion minus the first three of the above | about 55 ms | about 1.2 s |

Not separated (no hook without a code change): FTS upkeep and index upkeep inside `apply_local`. The bare write includes the upkeep of one non-indexed record only.

Findings:
1. **The commit floor is about 4 ms**, almost all `F_FULLFSYNC` (`synchronous=FULL` + `fullfsync=ON` on macOS). An assertion cannot be under 5 ms with these settings whatever the code does: 4 ms is spent before any read or compute. With `fullfsync=OFF` the commit is expected near 1 ms (not measured). Changing the settings is a durability decision: not made here.
2. **`apply_items` in core scans every item** (`read_items` + `plan_ops` over all items and edges) on each call, so any item write costs 15 ms at 1,000 and 98 ms at 5,000, for every module, not only memory. The memory index and incremental reconcile do not touch it. Flat needs `apply_items` to plan from the touched items only (signature unchanged; internals are the frozen item system: `Plan` validates parents, loops and transitions against all items). A second foundation amendment, larger than the memory one.
3. With A alone: reconcile read and compute drop to about 1 ms, so the assertion is about 4 ms (commit) + 15 ms (`read_items`) + upkeep, roughly 20 to 25 ms at 1,000, still growing with `read_items` (about 100 ms at 5,000). With A plus the `apply_items` change: about 5 to 8 ms with fullfsync, about 2 to 4 ms without (estimates).

Options:
- **A only**: about 20 to 25 ms at 1,000, not flat (item scan). Beats the first target (50 ms), not the new one.
- **A + `apply_items` planning from touched items** (second amendment): flat, about 5 to 8 ms, above 5 ms because of the fsync floor.
- **A + `apply_items` + `fullfsync=OFF`** (settings arbitration): flat, about 2 to 4 ms. Trades the `F_FULLFSYNC` guarantee (WAL with `synchronous=FULL` still survives a process crash; a power loss on a drive that lies about flush can lose the last commits).

Nothing built: waiting for the choice. Suggested split: ST-62 = A (memory), a follow-up story for `apply_items`, the settings decided separately.

## A-2 answer (Quentin, 2026-12-06)

Option 1, the memory index only. No `apply_items` change, no follow-up story, `fullfsync` stays ON: they wait for a real need. Target = what A gives, measured, "flat in the memory part". The commit floor and the `apply_items` scan are named ceilings in the decision record.
