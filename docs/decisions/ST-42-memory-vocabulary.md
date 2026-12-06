# Decision ST-42: shared memory (vocabulary, contradictions, freshness)

- Date: 2026-12-06 · Story: ST-42 · Sources: `.ctdd/stories/ST-42/` (specs v2, archi, plan v2, arbitrations A-1 to A-9, DA review, `07_review.md`).
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

Pure rules in `arbitre-memory` (`no_std`): `tbox.rs` (vocabulary versions), `contradict.rs`, `promote.rs`, `fresh.rs`. Records and the store-side steps: `record.rs`, `reconcile.rs` (the question step of every write), `answer.rs` (vocabulary edits, answers, listing, examples), `ops.rs`. Wiring: `arbitre_memory.rs` (identity, binding, evidence, freshness at the reader's place), `arbitre_memory_vocab.rs` (pilot-only actions and readers), `agents_session.rs` (launch line, `Proven`).

- **Vocabulary**: version 1 is built in; stored versions `arbitre/tbox-version/<n>` are the only source (entries and refused names are folded from them, no second record). Names compare in normal form, at most 64 characters.
- **Questions are records**, not items: `arbitre/memory-question/mq-<hash>`; the stack carries **one** grouped item `mg-<generation>` "Knowledge to arbitrate (N)", `N` = open questions + alerts not marked seen. Reconcile rewrites its title in the same batch as each write.
- **Alerts** are derived from the withdrawal trace and never stored; the pilot marks one **seen** with a record `arbitre/alert-seen/<id>` (`at` of the withdrawal acknowledged). A later withdrawal has a later `at` and counts again. Written by the pilot only.
- **Binding**: a session proven by its token acts in the project whose repository contains its own (canonical path), and in no other. Its attestations take revision and fingerprints from its own copy; others read the default branch.
- **Launch**: the launcher capability `Capability::Memory` (Claude adapter, `SimLauncher`) gives the launch message one fixed line; a launcher without it shows a watched rule. The launch result says `tools` or `none: ...` and **not** the project: the `agents` module reads only its own namespace (frozen core), so the project is resolved at each memory call (live bind, D-5).

## Race handling

`apply_items` is read, validate, write, not one SQLite transaction. Three cases:

- Two writers raise the same question: the second is refused (`id taken`), rereads and replans once; if it still fails, the write goes through without the question ops and reports `reconcile: pending` (never refused for it). `arbitre memory reconcile` and the next write on either subject repair.
- Two writers create the same keyed individual (`classify` or `assert` with `concerns` on a new file) at once: the second is refused `item_invalid` (id taken). Found by the two-process test (matrix row 20); `classify` and `assert` now replan once and find the individual. Other writes do not create individuals.
- `Place::Default` reads `origin/HEAD`, else the head of the clone (ceiling).

## Measured costs (T-9, AC-35.6)

`cargo test --release -p arbitre --all-features --test memory_cost -- --ignored --nocapture` (`crates/cli/tests/memory_cost.rs`), 1,000 pieces (a third withdrawn, 2 attestations and 2 edges each). Apple M4 Pro, macOS 27.2.1, 2026-12-06:

| Operation | ST-41 | ST-42 |
|---|---|---|
| search, first page of 20 | 68 ms | 70 ms |
| read of one piece | 66 ms | 62 ms |
| search page with freshness already stamped | | 68 ms |
| one more assertion | 25 ms | **135 ms** (reconcile included); 20 ms after ST-62 |
| fingerprints of 20 files, copy | | 72 to 97 ms |
| fingerprints of 20 files, default branch | | about 160 ms |
| adding a single-valued constraint over 1,000 edges (10 violations, 10 questions) | | 155 ms |
| write of the 1,000 pieces | 349 ms | 256 ms |

**Verdict on the projection threshold (100 ms)**: reads stay under it, a **write crossed it** at about 750 pieces of this shape: each write reread eight whole categories (`Pile::load`: attestations, edges, versions, questions, seen; then `Snap::load`: knowledge, items, compatible) to recompute contradictions, promotions and alerts, linear in pieces. (An earlier version of this note spoke of a "double read" of `Snap`/`Pile`; there was one read, of eight categories: merging reads gains nothing.) Opened as ST-62, below.

## ST-62: a write reconciles only what it touches

`RecordIndex` (port in `arbitre-core`, foundation amendment declared in `.ctdd/stories/ST-62/01_story.md`), table `index_facet_v1` in `arbitre-sqlite` kept in the write transaction, incremental reconcile in `arbitre-memory` (`part.rs`): a write reads the neighbours of what it touches (edges by end and name, attestations by knowledge, knowledge by kind) and the small categories (questions, versions, compatible, alert-seen). Vocabulary, compatibility and question changes, and `memory reconcile`, still reconcile in full. The alert count is stored in the `group` record (`alerts`) so the grouped title needs no scan.

`cargo test --release -p arbitre --all-features --test memory_cost assertion_cost -- --ignored --nocapture`, store of N pieces (2 attestations and 2 edges each, a third withdrawn), one assertion, median of 5, Apple M4 Pro, 2026-12-06, machine shared with other sessions:

| One assertion | N = 1,000 before | N = 1,000 after | N = 5,000 before | N = 5,000 after |
|---|---|---|---|---|
| Total | 139 to 159 ms | 20 to 22 ms | 1,841 ms | 94 ms |
| Reconcile read | 88 ms (eight categories) | 0.12 ms | 531 ms | 0.11 ms |
| Reconcile compute | about 55 ms | 0.002 ms | about 1.2 s | 0.002 ms |
| Commit, `F_FULLFSYNC` (bare write of one field) | 4.0 ms | 4.0 ms | 4.7 ms | 4.0 ms |
| Journal append and projection (6 fields, no index, minus the floor) | 0 | 0 | 0 | 0 |
| Facet upkeep, per record | | 0.026 ms | | 0.026 ms |
| Text index (FTS) upkeep, per knowledge or item record | 0.02 ms | 0.02 ms | 0.05 ms | 0.05 ms |
| `apply_items` scan of every item (`read_items`) | 15 ms | 15 ms | 91 to 98 ms | 91 ms |
| Other (decode, plan, validation) | | about 1 to 2 ms | | about 1 to 2 ms |

The memory part is flat (0.1 ms to read, 0.002 ms to compute, 0.026 ms per record to index, from 1,000 to 5,000 pieces). The `before` columns come from the numbers of `.ctdd/stories/ST-62/arbitrations.md` A-1 and A-2. The facet upkeep was first 85 us (1,000) and 323 us (5,000) per record: the delete by `(category, id)` scanned the table until `index_facet_v1_id` was added.

SQLite settings today, unchanged: `journal_mode = wal`, `synchronous = FULL`, `fullfsync = ON`, `checkpoint_fullfsync = ON`.

**Named ceilings** (not done, arbitrated A-2: wait for a real need):
- **Commit floor**: about 4 ms per write, almost all `F_FULLFSYNC`. Lower only by weakening `fullfsync` (a durability decision, to arbitrate).
- **`apply_items` scans every item** (`read_items` and `plan_ops` over all items and edges) on each item write, for every module: 15 ms at 1,000, about 91 ms at 5,000. It is now the whole growth of an assertion. The fix is to plan from the touched items only, inside the frozen item system (`Plan` validates parents, loops and transitions against all items).
- Questions, versions, compatible and alert-seen are read whole on each write: they grow with the pilot's decisions, not with pieces.
- A promotion name used by many pieces but not yet promoted loads its usages on each write that touches it.
- The quadratic loops of the full pass (`contradictions` over `kind_of` edges, `author_of` per edge) remain; they only run in the full pass now (vocabulary answers, `memory reconcile`: 93 ms at 1,000, 550 to 725 ms at 5,000 to read, plus compute). Maps there, only if the full pass becomes a problem.

A search page of a repository adds one `git` call per repository: about 160 ms on the default branch for 20 files (several processes: reference lookup, `ls-tree`), 70 to 100 ms in a copy. A page with freshness on 1,000 pieces is therefore about 230 ms on the default branch. Ceiling, same remedy side: resolve the default reference once per repository and read the tree once (not built).

## Deviations from the plan

See `.ctdd/stories/ST-42/07_review.md` and `arbitrations.md` (A-8 seen action, A-9 launch result).
