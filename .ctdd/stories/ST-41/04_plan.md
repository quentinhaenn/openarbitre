# Implementation plan: ST-41, Shared memory (assert, read, search) (v2)

v2 folds DA iteration 1 (`05_da_review.md`): F-1 (withdraw and typed edges in own records, A-5), F-2 to F-5 (locator validity, scope-checked read, bounded neighbour query, `withdrawn` column in the index).

Phase 4 applied by hand: the `planner` skill returned instructions only; its format and rules were followed.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST41-*, INV-ST41-*, PROP-ST41-*, D-1 to D-7), `03_archi.md` (decisions 1 to 11); frame `.ctdd/cadre/04_plan.md` v4.1 § ST-41 (L, arbitrage moyenne, 419 min).
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; catch-up on `crates/memory/src` (Full). Tests assert exact values and boundaries; each test is tried against one broken variant and the PR says so.
- Estimates are human-scale; agent time is lower. Sum of tasks: 440 min against 419 in the frame (+21: real fingerprints, partitioned index).
- Tasks marked **[A-n]** depend on an arbitration of `arbitrations.md`; the plan holds the recommended option.

## Technical context
- **Codebase**: new `arbitre-memory`; core `text_index.rs`; sqlite FTS table; `Git::fingerprints`; wiring child file.
- **Stack**: Rust 2024, `no_std` + alloc for memory and the port, `rusqlite` bundled FTS5, git CLI, `proptest`; **no new dependency** (probe in T-3).
- **Patterns**: pure rules + thin wiring; child wiring file by `#[path]`; one atomic `apply_items`; canonical JSON; error ids add-only.

## Pre-plan analysis

### Over-engineering detected
- Stored `tbox-entry`, `tbox-version`, `compatible` formats and `confirm`/`correct`: no consumer here; not built **[A-1, A-3]**.
- A projection table for the pilot's stack before measuring: not built; T-7 measures and fixes the threshold.
- A scope-aware ACL for reads beyond the explicit scope argument: not built (RG-26.7 is ST-42).
- A stemmer: not built (6-character truncation, `ponytail:`).

### Under-engineering detected
- `Git::fingerprints` is a stub; immutable attestations need it **[A-4]** (T-2).
- The frame's `TextIndex` signature lacks a partition; a post-filter would break pagination (archi 3): T-3 changes it while it is still free.
- Hash id of keyed individuals must be stable across devices (sync): derive from the canonical `(scope, key)` encoding, with a golden-value test.

### Risks
| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | FTS5 or `trigram` missing in the bundled SQLite | Low | Whole search | first step of T-3 is a 10-line probe test; red = stop and report |
| R-2 | Trigram ranking poor on short statements | Medium | Relevance | matrix rows 12, 13, 16 as tests; `ponytail:` ceiling documented |
| R-3 | Transactional index upkeep diverges from the log after a crash | Low | Wrong results | PROP-ST41-2 (rebuild equals incremental); rebuild at open if schema version differs |
| R-4 | Wiring file size and the conformance check (minimal input refusal) | Medium | Red CI | child file; minimal-input refusals written first in T-5 |
| R-5 | Real-git tests flaky on fsmonitor or global config | Low | Red CI | `git` helper already disables fsmonitor; temp repo with local config |
| R-6 | `ci-change` PR for the crate edge row waits for Quentin's label | Medium | Merge order | code PRs do not touch scripts; the row is listed in the PR body |
| R-7 | Display-time numbers depend on the Mac | Medium | Threshold | record machine and numbers in the decision file; no timing assertion |

## Tasks

Three PRs, in this order: **PR 1** (T-1, T-2, T-3: pure rules, fingerprints, index), **PR 2** (T-4, T-5, T-6: records, actions, surfaces), **PR 3** (T-7, T-8: measure, docs). Each PR green by itself.

### T-1 : `arbitre-memory` pure rules
- **Zone**: Core / Full. **Refs**: RG-ST41-1.1 (validation), 1.3 (key id), 2.3 (prefix), 2.5, 5.1; INV-ST41-1, 4, 8, 9.
- **Dependencies**: none.
- **Deliverable**: crate `crates/memory` (`vocab`, `validate`, `key`, `page`): base vocabulary v1 const; `untyped(kinds, edges)`; `validate_assert(...)` returning typed refusals; `key_id(scope, key)`; `path_matches(prefix, path)` (component-wise); cursor encode/decode; ordering of hits `(score, id)`. Workspace member, `Cargo.toml` of the crate.
- **Completion** (v2: also `validate_locator`, hostile paths of row 11b; `neighbour_terms` keeps the 8 longest distinct terms): unit and property tests with literal values: `src/auth` vs `src/authz`, empty prefix, key id golden value, statement of 2,000 and 2,001 characters, `blocks` edge to knowledge refused, kind `debt` untyped; wasm32 build of the crate.
- **Effort**: M (70).

### T-2 : Real `Git::fingerprints` **[A-4]**
- **Zone**: Generic. **Refs**: RG-ST41-1.2; INV-ST41-3.
- **Dependencies**: none (parallel to T-1).
- **Deliverable**: `crates/sources/src/git.rs`: `Place::Copy` (blob id by `git hash-object` for a file, tree id for a folder through a temporary index, uncommitted change included) and `Place::Default` (`ls-tree`); absent path -> `None`; stub comment updated.
- **Completion**: contract tests on a real temporary repository: same content gives same id in two copies, uncommitted edit changes it, deleted path is `None`, folder id changes when a file under it changes, squash leaves ids unchanged.
- **Effort**: M (60).

### T-3 : `TextIndex` port and the FTS adapter
- **Zone**: Supporting (port, simulator) / Generic (adapter). **Refs**: RG-ST41-2.2; PROP-ST41-2, 3, 4; INV-ST41-2.
- **Dependencies**: none (parallel).
- **Deliverable**: `crates/core/src/text_index.rs` (port with partition, cursor, simulator, one `mod` line); `crates/sqlite/src/index.rs`: probe, FTS5 table `trigram remove_diacritics 1` with unindexed `partition`, `id` and `withdrawn`, upkeep in the write transaction for records of `arbitre/knowledge` plus the item title, rebuild from the log, stem expansion (> 6 characters), short-term scan, BM25 order with `(score, id)` cursor.
- **Completion**: probe test first; "authentification" finds "authentifier"; accents folded; 45 matches paged 20/20/5 with no duplicate or gap (PROP-3); partition never leaks (row 15); crash mid-transaction leaves index and log in step; rebuild equals incremental (PROP-2); simulator and adapter pass the same contract test suite.
- **Effort**: L (110).

### T-4 : Record formats and the assert transaction
- **Zone**: Core / Full. **Refs**: RG-ST41-1.1 to 1.3, 3.1, 4.1; INV-ST41-1, 3, 4, 5, 6, 7; PROP-ST41-1.
- **Dependencies**: T-1.
- **Deliverable (v2)**: new dispositions `arbitre/knowledge` (with `withdrawn`), `arbitre/knowledge-edge`, `arbitre/attestation`, `arbitre/project` in a new file; the core item stays `active`, no `SetStatus`, no core edge (A-5); functions that build one `apply_items` batch (item, extension, keyed individuals, edges, attestation) and the withdraw/restore/withdraw-edge batches; project set with disjoint repos rule.
- **Completion**: matrix rows 1 to 11, 11b, 11c, 21, 23 to 25, 27 to 30 against a real store and `SimRepo`; row 11 by a simulated store failure (nothing visible); interleaved asserts of two sessions (PROP-1); `is_work` false for knowledge in stack, count, score with 1,000 items including withdrawn ones and edge-heavy ones (rows 31, 32; DA F-8).
- **Effort**: L (110).

### T-5 : Actions and surfaces
- **Zone**: Supporting / Std. **Refs**: RG-ST41-1.1 to 5.1, AC-5.3.
- **Dependencies**: T-2, T-3, T-4.
- **Deliverable**: `crates/cli/src/wiring/arbitre_memory.rs` and a `#[path]` line: `memory assert`, `classify`, `search`, `read`, `vocabulary`, `withdraw`, `restore`, `withdraw-edge`, `project list`, and `pilot_only` `project set`; attestation assembly (caller, `Repo::head`, fingerprints of the caller's copy); error ids; nearest neighbours at assert; reading shows the user-knowledge alert and `not_evaluated` states.
- **Completion**: acceptance tests through the real binary and the MCP tool list: same actions on CLI and MCP, `project set` absent from help and tools and refused by `pilot_only`; scope required (row 14); state filters refused (row 18); export includes withdrawn (row 26); conformance (minimal-input refusals) green.
- **Effort**: L (110).

### T-6 : Cross-surface end-to-end
- **Zone**: Supporting. **Refs**: US-1 to US-3 nominal paths; matrix row 1, 12.
- **Dependencies**: T-5.
- **Deliverable**: one test through the real binary: pilot declares a project (in-process, `UiUser`), session A asserts on a file in a real temp repository, session B searches and finds it with A's provenance, B withdraws, restore, read.
- **Completion**: the whole flow passes; fingerprints recorded for the file.
- **Effort**: S (30).

### T-7 : Measure display time on 1,000 pieces
- **Zone**: Generic. **Refs**: RG-ST41-5.2; AC-5.2.
- **Dependencies**: T-5.
- **Deliverable**: a measurement run (an `examples`-style test marked with a reason and story id, or a script kept in the test tree) producing stack-listing and search times for 1,000 pieces; numbers and the derived-projection threshold written in `docs/decisions/ST-41-memory.md`.
- **Completion**: numbers recorded with machine and date; threshold stated; correctness assertions (counts, ordering) pass.
- **Effort**: S (30).

### T-8 : Docs and plan bookkeeping
- **Zone**: Generic. **Refs**: all.
- **Dependencies**: T-7.
- **Deliverable**: decision file (tokenizer, partitioned port, formats declared here and those deferred), glossary and error ids in `CONTRIBUTING.md`, README line, ST-42 fiche amended (formats it declares, `confirm`/`correct`), zones file.
- **Completion**: docs link-check of the CI passes.
- **Effort**: S (20).

## Order

```
T-1 ──┐
T-2 ──┼─→ T-4 ─→ T-5 ─→ T-6 ─→ T-7 ─→ T-8
T-3 ──┘     (T-4 needs T-1; T-5 needs T-2, T-3, T-4)
PR 1 = T-1..T-3   PR 2 = T-4..T-6   PR 3 = T-7, T-8
```

## Invariants and properties by task

| Invariant/Property | Tasks | Verification |
|---|---|---|
| INV-ST41-1 all or nothing | T-4 | simulated store failure, row 11, row 4 |
| INV-ST41-2 scope | T-3, T-4, T-5 | partition test, rows 14, 15, 21 |
| INV-ST41-3 attestation | T-2, T-4 | immutability test, verified flag, row 9 |
| INV-ST41-4 keyed individual | T-1, T-4 | golden id, row 8 |
| INV-ST41-5 not work | T-4 | 1,000-item stack, count, score |
| INV-ST41-6 trace | T-4, T-5 | rows 23 to 26 |
| INV-ST41-7 pilot only | T-5 | help, tool list, refusal (row 29) |
| INV-ST41-8 derived states | T-1, T-5 | untyped, `not_evaluated` |
| INV-ST41-9 prefix | T-1 | row 17 |
| PROP-ST41-1 interleaving | T-4 | proptest with simulated sessions |
| PROP-ST41-2 rebuild | T-3 | proptest over assert/withdraw/restore |
| PROP-ST41-3 pagination | T-3 | proptest page sizes |
| PROP-ST41-4 word variants | T-3 | row 12 and 13 |

## Frame collisions

| File | Other stories | Rule |
|---|---|---|
| `crates/core/src/lib.rs` | ST-35, ST-36, ST-42 | one `mod` line at the end |
| `crates/cli/src/wiring/arbitre.rs` | ST-A1, ST-36 | one `#[path]` line only |
| `crates/sqlite/src/lib.rs` | ST-42 | one `mod` line; FTS in `index.rs` |
| `Cargo.toml` members | all | glob `crates/*` already |
| CI crate-edge script | ST-A1 CI-1 | `ci-change` PR, label by Quentin |
