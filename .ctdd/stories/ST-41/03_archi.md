# Architectural framing: ST-41, Shared memory (assert, read, search)

Sources: `02_specs.md` (RG-ST41-*), `.ctdd/cadre/03_archi.md` "Memoire" and A-5/A-6, plan v4.1 § ST-41, code at `7d54ff7`. Descriptive: the plan decides the how. Phase 3 applied by hand: the `architecte` skill returned instructions only.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/memory` (`arbitre-memory`) | does not exist | pure rules: validation, base vocabulary v1, `untyped`, key ids, path prefix, pagination, nearest-neighbour ordering. `no_std` + `alloc`, depends on `arbitre-core` only | **new crate** |
| `crates/core` | frozen contract; `is_work` free function, `ItemType::Knowledge`, `Edge`, `Repo::fingerprints`, `Context.caller` | new file `text_index.rs`: port `TextIndex` + naive simulator; one `mod` line at the end of `lib.rs` | extension (new file) |
| `crates/sqlite` | store adapter | FTS5 table (`trigram remove_diacritics 1`) maintained **inside** the write transaction of `apply_local`/`apply` for the records of `arbitre/knowledge`; implements `TextIndex`; rebuild from the log | extension |
| `crates/sources` `Git` | `head`, `tracked_clean` real; rest stubs | `fingerprints` made real (blob id of a file, tree id of a folder; D-4) | extension, pending A-4 |
| `crates/cli/src/wiring/arbitre.rs` (+ child file) | foundation actions (`item`, `settings`) | `arbitre memory assert/classify/search/read/vocabulary/withdraw/restore/withdraw-edge/project list` and the `pilot_only` `memory project set` | new child file `arbitre_memory.rs`, one `#[path]` line |
| `crates/cli/src/mcp`, `main.rs` | tools derived from the catalogue | none (derived; `pilot_only` already hidden) | none |
| `crates/plan` | stack, score, count | consumes `is_work` only; tests with 1,000 knowledge items | none (tests) |

```
crates/memory/src/{lib,vocab,validate,key,page}.rs   pure rules (Full)
crates/core/src/text_index.rs                        port + simulator
crates/sqlite/src/index.rs                           FTS5 table, transactional upkeep, TextIndex impl
crates/sources/src/git.rs                            fingerprints (real)
crates/cli/src/wiring/arbitre_memory.rs              actions, CLI/MCP descriptors, attestation assembly
crates/cli/tests/memory.rs                           acceptance through the real binary
```
New dependency: none (`rusqlite` bundled already carries FTS5, to confirm by a probe test; if not, a foundation amendment, see Risks). New crate `arbitre-memory` needs one row in the CI edges script: allowed to depend on `arbitre-core` only, not on `arbitre-sqlite`/`arbitre-sources` (A-8 rule already lists `arbitre-memory`); that script change is a `ci-change` PR, label by Quentin (arbitration minor M-1).

## Existing patterns to respect

| Pattern | Where | Notes |
|---|---|---|
| Pure rules in a crate, thin I/O in `wiring/` | agents, plan | same split for `arbitre-memory` |
| One atomic `apply_items` for item ops + own fields | ST-33, ST-44 | assert = one apply: item, edges, individuals, attestation records, knowledge record |
| Dispositions `arbitre/<name>` frozen per category, canonical JSON, field text empty = absent | ST-A1, ST-33 | new categories declared here, in a new file |
| Error ids stable `snake_case`, add-only, in `CONTRIBUTING.md` | ST-33 | `memory_*` list in the specs |
| `pilot_only` never derived in CLI/MCP | ST-A1 | `project set` |
| Conformance runs every non-pilot action with minimal input | ST-33 F-1 | `memory` actions must refuse deterministically on empty input |
| Git by argument vector, never a shell | ST-33 | fingerprints likewise |

## Decisions

1. **Storage (v2, DA F-1).** Knowledge = an `arbitre/item` (kind `knowledge`, title = statement, stored status always `active`) plus one record `arbitre/knowledge/<id>` holding the extension: `{scope:{project, environment}, kinds[], key?, withdrawn?: {by, at}}`. Core cannot carry withdraw/restore or typed edges: `Deleted` is final, `set_status` is creator/pilot only (`may_set_status`), `add_edge` accepts only `blocks` between work items. So withdraw/restore is the `withdrawn` field, history kept by the write log (`writes_of`), and typed edges are `arbitre/knowledge-edge/<H(name,from,to)>` records `{name, from, to, retired, attestation}`. Attestations: one record per attestation `arbitre/attestation/<id>` with `{knowledge_id, author, verified, tool, revision, fingerprints, at}`, never rewritten. Projects: `arbitre/project/<name>`. Core is untouched (no ST-A1 amendment). The index table carries a `withdrawn` column.
2. **Keyed individuals.** Item `knowledge` with `key` in the extension and id `H(scope, key)` (`sha2` already declared; or the existing id helper if one exists). Creation is idempotent: apply with the derived id finds it; withdrawn one is restored.
3. **Search and scope.** The frame's `search(module, category, query, limit)` has no scope, so a top-N by BM25 filtered afterwards would drop results and break pagination. The port takes a **partition** key (`scope` string) stored in the FTS table as an unindexed column and filtered inside the SQL query: `search(module, category, partition, query, limit, after) -> (hits, next)`. The adapter derives `(partition, text)` from the `arbitre/knowledge` record and the item title. The wiring still re-checks the scope of every returned id (defence in depth, INV-ST41-2).
4. **Tokenizer and long words.** FTS5 trigram, diacritics removed; query terms longer than 6 characters expanded with their 6-character stem (OR); terms of 1 to 2 characters answered by a `LIKE` scan restricted to the partition (D-6). `ponytail:` no stemming; embeddings after V1.
5. **Pagination.** Opaque cursor = `(score, id)` of the last hit; stable order `(bm25, id)`; page size 20 maximum.
6. **Index upkeep.** Same SQLite transaction as the write (no second source of truth); table is derived and rebuilt from the log when missing or when its stored schema version differs. Probe at open.
7. **Nearest neighbours at assert.** After the write, the same query with the statement's longest terms, limit 4, minus self, first 3; failure of this read never fails the assert (information only).
8. **Attestation assembly.** The wiring (I/O side) reads `Context.caller`, `Repo::head` and `Repo::fingerprints` of the caller's copy; `arbitre-memory` only validates the assembled attestation. Caller's copy = the caller's current directory's repository, if it is one of the project's repos; otherwise revision and fingerprints are absent. `verified` is false for any session, true for `Author::UiUser`/user-origin calls; the check of RG-21.10 plugs in at ST-38a through one function.
9. **Base vocabulary** is a `const` in `arbitre-memory`, version 1; `untyped` is a pure function over it. Stored `tbox-entry`/`tbox-version`/`compatible` formats are **not** declared here (arbitration A-3).
10. **`is_work`.** The frame says `Item::is_work()`; the code has a free function `core::item::is_work`. Use it; a regression test makes every stack/count/score entry point go through it (boy-scout: one grep-based inventory test of call sites, no source-text assertions, so a behaviour test with a 1,000-knowledge store instead).
11. **Display-time measurement** (`AC-5.2`): an `#[ignore]`-free test is wrong for timing (flaky); a measurement run in the ST doc (`docs/decisions/ST-41-memory.md`) records the numbers and the threshold; the test only asserts correctness on 1,000 items.

## DDD classification

| Component | Zone | Rigour |
|---|---|---|
| `arbitre-memory` rules (validation, vocabulary, untyped, key id, prefix, cursor) | Core | Full: mutation >= 85% (suspended in sprint v4.1, catch-up later) |
| `TextIndex` port and simulator | Supporting | Std |
| FTS5 adapter | Generic | Gen: contract tests against SQLite |
| `Git::fingerprints` | Generic | Gen: real temporary repository |
| Wiring `arbitre_memory.rs` | Supporting | Std |

## Dependencies

Internal: `arbitre-core` (items, edges, ports) <- `arbitre-memory`; `arbitre-sqlite` -> core; `arbitre` -> all. Edges forbidden by A-8 are respected (memory does not depend on sqlite or sources). External: git CLI (fingerprints), SQLite FTS5 (bundled).

## Constraints and limits

- **Frozen contract**: `Store` unchanged; `TextIndex` is new, so its signature is free now (decision 3), frozen when ST-41 merges. `arbitre/item` data unchanged.
- **Performance**: `records(module, category)` rereads a whole category on each call (known ceiling of the adapter): reads of knowledge go through the FTS table or by id, never through `records("arbitre","item")` per call. The measurement of AC-5.2 decides whether a derived projection is needed for the stack.
- **Concurrency**: SQLite serialises writes; the transaction covers item, extension, edges, attestation, index.
- **Migration**: none (no knowledge stored yet; FTS table created on open).
- **Wasm**: `arbitre-memory` and `text_index.rs` stay `no_std` (wasm32 check of CI); FTS and git live in native crates only.

## Anti-patterns and risks

| Item | Impact | Recommendation |
|---|---|---|
| `Git` stubs say `fingerprints` waits for ST-42 | immutable attestations need it now | implement now, amend the ST-33 stub comment (arbitration A-4) |
| Foundation wiring file already large (`arbitre.rs`) | review size | child file `arbitre_memory.rs` |
| FTS5 may be absent in the bundled build | blocks index | probe test first; fallback = foundation amendment (new feature flag), report and stop |
| Adapter decodes the `arbitre/knowledge` JSON | adapter knows a foundation format | one documented hook, tested by a contract test with a fixture record |
| Trigram tokenizer returns nothing for terms under 3 characters | surprising empty results | scan fallback (decision 4) |
