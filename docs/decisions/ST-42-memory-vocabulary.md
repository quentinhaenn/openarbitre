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
| one more assertion | 25 ms | **135 ms** (reconcile included) |
| fingerprints of 20 files, copy | | 72 to 97 ms |
| fingerprints of 20 files, default branch | | about 160 ms |
| adding a single-valued constraint over 1,000 edges (10 violations, 10 questions) | | 155 ms |
| write of the 1,000 pieces | 349 ms | 256 ms |

**Verdict on the projection threshold (100 ms)**: reads stay under it, a **write crosses it** at about 750 pieces of this shape (one extra pass over the whole store per write: `Snap::load` rereads every `knowledge`, `item`, `attestation` and `knowledge-edge` record, and `build_assert` loads once more). Not built here (no real project is near 750 pieces yet; the cost is linear in pieces). The answer is the derived projection already named by ST-41 (attestations, edges, last attestation, classes), shared by `Pile::load` and `Snap::load`; open it as a story when a real project passes about 500 pieces, or earlier if the `Snap`/`Pile` double read is merged first (not measured).

A search page of a repository adds one `git` call per repository: about 160 ms on the default branch for 20 files (several processes: reference lookup, `ls-tree`), 70 to 100 ms in a copy. A page with freshness on 1,000 pieces is therefore about 230 ms on the default branch. Ceiling, same remedy side: resolve the default reference once per repository and read the tree once (not built).

## Deviations from the plan

See `.ctdd/stories/ST-42/07_review.md` and `arbitrations.md` (A-8 seen action, A-9 launch result).
