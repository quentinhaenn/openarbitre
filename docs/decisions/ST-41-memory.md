# Decision ST-41: shared memory (assert, read, search)

- Date: 2026-12-06 · Story: ST-41 · Sources: `.ctdd/stories/ST-41/` (specs v2, archi v2, plan v2, arbitrations A-1 to A-5 accepted by Quentin on 2026-12-06).
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

`arbitre-memory` (no_std, depends on `arbitre-core` only) holds the rules, the stored formats and the store operations (`ops.rs`: `assert`, `classify`, `withdraw`, `withdraw_edge`, `read`, `search`, `set_project`). `core/text_index.rs` is the search port. `sqlite/index.rs` is its adapter. `sources/git.rs` gives real fingerprints. `cli/wiring/arbitre_memory.rs` derives the surfaces (`arbitre memory …`, same tools over MCP) and assembles the caller's identity and evidence.

## Stored formats (declared here)

Dispositions of module `arbitre`, canonical JSON per field, text empty = absent:

| Record | Fields |
|---|---|
| `knowledge/<id>` | `scope` (`[project, environment]`), `kinds`, `key` (keyed individuals), `withdrawn` (`[withdrawn\|restored, by, at]`) |
| `knowledge-edge/<edge id>` | `name`, `from`, `to`, `retired`, `retired_by`, `attestation` |
| `attestation/<id>` | `knowledge_id`, `author`, `verified`, `tool`, `revision`, `fingerprints` (path to git id), `at` |
| `project/<name>` | `environment`, `repos` |

The statement is the `title` of the core item (type `knowledge`, stored status always `active`). Not declared here, left to ST-42 (single consumer, the F-4 rule): `tbox-entry`, `tbox-version`, `compatible`, and the actions `confirm` and `correct` (RG-35.14).

## A-5: withdraw and typed edges in own records

Core `Deleted` is final, `set_status` is creator-only and core edges join work items. So withdrawal is the field `withdrawn` (the log keeps every trace, `writes_of`), and typed edges are their own records. Core is untouched. The wording of INV-167 ("active or deleted") is amended in `.ctdd/cadre/02_specs.md`: a knowledge is withdrawn or not, and a withdrawn one is restorable with its attestations and edges.

## Search

- **Tokenizer**: FTS5 `trigram remove_diacritics 1`, in table `index_knowledge_v2` (`text`, unindexed `id`, `partition`, `withdrawn`). Indexed text: the statement and the kind names.
- **Words**: OR-ed; a word of more than 6 characters is also searched cut to 6 ("authentification" finds "authentifier"). Words under 3 characters need a scan of the partition (`instr`), used only when the query has no longer word. `ponytail:` no stemmer; embeddings after V1.
- **Ranking**: BM25, order `(score, id)`; the cursor is the last hit's `(score bits, id)`. Page size 20.
- **Partition inside the query**: the frame's `search(module, category, query, limit)` had no scope, so a top-N filtered afterwards would drop results and break pages. The port takes the partition and `include_withdrawn`, and has no `module`/`category` (the adapter indexes one category). The wiring still re-reads the scope of every id returned (defence in depth).
- **Filters** (kinds, path prefix) run while a page is filled from successive index rounds: a page is never short of matches that exist.
- **Upkeep**: in the write transaction of `apply_local` and `apply`, after the clock moved, for the touched `knowledge` and `item` records. The table is derived; its name carries the layout version, and an older table is dropped and the new one filled from the log at open. Names starting `index_` are outside the store layout check.

## Identity and evidence

- `verified` is true only for the pilot's interface (author `user`) until ST-38a (D-3). A session is its `ARBITRE_SESSION`; without one a call is `cli` or `assistant`, unverified.
- Revision and fingerprints come from the working copy of the current directory when its path or folder name equals a repository of the project; otherwise absent, never guessed (DA F-6; an MCP server may not stand in the session's copy).
- **Fingerprints are per file** (blob id; tree id for a folder), uncommitted state included, unchanged by squash. Known ceiling (A-4): a change anywhere in a cited file will mark every knowledge citing it "to recheck" once ST-42 arrives. A finer grain (line range, symbol) is backlog BL-5 (`.ctdd/cadre/backlog.md`), to design once ST-42 shows how noisy file granularity is.

## Display time (T-7, AC-5.2)

Measured by `cargo test --release -p arbitre --all-features --test memory_cost -- --ignored --nocapture` (`crates/cli/tests/memory_cost.rs`): 1,000 pieces of knowledge (a third withdrawn, 2 attestations and 2 edges each) and 3 gestures. Apple M4 Pro, macOS 27.2, 2026-12-06, release build:

| Operation | Time |
|---|---|
| `plan list` (stack), warm | 14 ms |
| `plan now`, warm | 14 ms |
| search, first page of 20 | 68 ms |
| read of one piece | 66 ms |
| one more assertion | 25 ms |
| write of the 1,000 pieces, one batch | 349 ms |

The stack does not slow down: knowledge is not work (`is_work`), and `plan list`/`plan now` give the same output with or without the 1,000 pieces (non-ignored test). Search and read reread the whole `attestation` and `knowledge-edge` categories (`Pile::load`), so they grow with the number of pieces (about 68 ms per 1,000 here).

**Threshold for a derived projection** (attestations and edges per piece, last attestation, classes): add it when a search or a read exceeds 100 ms on the pilot's machine, about 1,500 pieces of this shape. Below, keep the plain reread. No timing is asserted in CI.

## Deviations from the plan

See `.ctdd/stories/ST-41/07_review.md`.
