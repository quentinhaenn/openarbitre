# Skeleton: ST-41, Shared memory (assert, read, search)

Phase 6 applied by hand (the `skeleton` skill returns instructions only). Arbitrations of `arbitrations.md` accepted by Quentin on 2026-12-06 (all recommendations); the plan (`04_plan.md` v2) is followed.

## Files and signatures

| File | Zone | Surface |
|---|---|---|
| `crates/memory/src/vocab.rs` | Core | `VERSION`, `KINDS`, `RELATIONS`, `untyped(kinds, &[EdgeEnds]) -> bool` |
| `crates/memory/src/validate.rs` | Core | `statement`, `kinds`, `edge_name` (typed refusals `memory_invalid`, `memory_edge_forbidden`) |
| `crates/memory/src/key.rs` | Core | `Locator::{parse, text, kind}`, `valid_path`, `key_id(partition, &Locator)`, `path_matches`, `neighbour_terms` |
| `crates/memory/src/page.rs` | Core | `PAGE = 20`, `encode_cursor`, `decode_cursor` (`memory_page_invalid`) |
| `crates/memory/src/record.rs` | Core | formats `arbitre/knowledge`, `knowledge-edge`, `attestation`, `project`; `decode_*`; `Out` (batch builder) |
| `crates/memory/src/ops.rs` | Core | `assert`, `classify`, `withdraw`, `withdraw_edge`, `read`, `search`, `neighbours`, `set_project`, `projects` |
| `crates/core/src/text_index.rs` | Supporting | port `TextIndex::search(&TextQuery) -> Vec<Hit>`, `Hit {id, score}` |
| `crates/sqlite/src/index.rs` | Generic | FTS5 table `index_knowledge_v1`, upkeep in the write transaction, rebuild, search |
| `crates/sources/src/git.rs` | Generic | `Git::fingerprints` real, `Git::toplevel` |
| `crates/cli/src/wiring/arbitre_memory.rs` | Supporting | `arbitre.memory.*` descriptors and `execute`; identity and evidence of the caller |

## Decisions taken while fixing the signatures (all small, all in the code)

1. **The port has no `module`/`category` arguments** (frame signature): the adapter indexes one category only; an argument that never varies is not added (YAGNI). `TextQuery` carries the partition, `include_withdrawn`, `limit` and `after`, so the index filters inside the SQL query and pages stay complete.
2. **Hits carry their `score`** and the cursor is `(score bits, id)`; the wiring fills a page from successive index rounds so kind and path filters never shorten a page.
3. **The index hook reads three fields** (`scope`, `kinds`, `withdrawn`) of `arbitre/knowledge/<id>` and the `title` of the item; `scope` is the canonical JSON of `[project, environment]`, used verbatim as the partition.
4. **Withdraw and restore are one field**, `withdrawn = [action, by, at]`; the log (`writes_of`) is the history (A-5, no core change).
5. **Index tables live outside the layout**: names start `index_`, the layout check ignores them (`sqlite/src/lib.rs`, one filter); the table name carries the version, an old one is dropped and the new one refilled from the log.
6. **No simulator of `TextIndex`**: no consumer needs a second implementation (AGENTS.md: no trait with a single implementation beyond the port the specs require); search is tested against SQLite.
7. **Identity**: caller `ARBITRE_SESSION` is the author, unverified; `UiUser` is `user`, verified; a call with no session is `cli` or `assistant`, unverified (D-3).
8. **Repository entries are names without `:`**; the caller's copy is the working copy of the current directory when its path or its folder name equals an entry of the project (DA F-6: otherwise revision and fingerprints are absent).

Next: phase 7 (`04_plan.md`), then phase 8 (`07_review.md`).
