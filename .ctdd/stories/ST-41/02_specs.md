# Functional specifications: ST-41, Shared memory (assert, read, search)

## Traceability
- Source: `01_story.md` (this folder); frame `.ctdd/cadre/02_specs.md` SPEC-US-35 (RG-35.1 to 35.7, 35.9, 35.15; INV-167 to 173, 175, 177; matrix rows 1 to 5, 18 to 20, 22, 24, 33); `05b_da_specs_v4.md` memory reservations; `03_archi.md` "Memoire".
- Code read at `7d54ff7`: `crates/core/src/item.rs` (`ItemType::Knowledge`, free function `is_work`, `Edge`), `ports.rs` (`Repo::fingerprints`), `crates/sources/src/git.rs` (`fingerprints` stub), `crates/cli/src/mcp`, `wiring/arbitre_item.rs`.
- Date: 2026-12-06. Status: DRAFT v1. Written in English. Phase 2 applied by hand: the `specificateur` skill returned instructions only; its format and classification rule were followed.

## Glossary

| Term | Definition |
|---|---|
| knowledge | Item of type `knowledge`: kinds (classes), statement, scope, at least one attestation, core status stays `active`; withdrawal is the `withdrawn` field of the knowledge record (RG-ST41-3.1, A-5). Never work. |
| scope | `(project, environment)`; the environment is copied from the project at creation and never changes. |
| attestation | Immutable record of one assertion: `{author, verified, tool?, revision?, fingerprints, at}`. |
| keyed individual | Knowledge standing for a file/component `(repo, path)` or a session; at most one active per key and scope; its id is derived from `(scope, key)`. |
| base vocabulary | Built-in TBox version 1 (RG-35.8): kinds `finding, decision, trap, convention, file/component, session`; relations `kind_of, concerns, contradicts, confirms, derived_from, provenance`; frozen. Stored versions and edits: ST-42. |
| untyped | Derived (never stored): a kind or relation used by the knowledge is not in the base vocabulary, or its endpoints are outside the relation's domain or codomain. |
| project | `{name, environment in {employer, personal}, repos[]}`, declared by the pilot only. |

Stored kind names are the English forms above; the French names of the frame (`constat`, `decision`, `piege`, `convention`, `fichier/composant`) are display names (decision D-1).

## SPEC-US-1: Record knowledge

#### RG-ST41-1.1 : Assert `@Invariant`
- **Ref:** US-1/AC-1.1 to 1.5; RG-35.1, 35.2, 35.4, 35.9
- **Pre:** project declared; kinds non-empty; statement non-empty and at most 2,000 characters after trimming (D-2); every link target exists in the same scope or is a locator (RG-ST41-1.3).
- **Post:** knowledge, its edges, its locators' keyed individuals and its first attestation are written **in one transaction**; the search index (RG-ST41-2.2) is updated in it; the answer carries the id, the three nearest pieces of knowledge (RG-ST41-2.4) and the derived `untyped`.
- **Formal:** `assert(scope, kinds+, statement, concerns*, links*) -> id` with `concerns` resolved to edges `concerns(k, x)` toward keyed individuals; `links` = typed edges `(name, to)` with free name. Typed edges are **memory edges** (own category `arbitre/knowledge-edge`, fields `name, from, to, retired, attestation`), not core `Edge` records: core `add_edge` accepts only `blocks` between work items (DA F-1, D-8). The core item of a knowledge never carries an edge, so `blocks`/`part_of` toward it are refused by core itself and the explicit `memory_edge_forbidden` covers a memory edge named `blocks` or `part_of` (row 5).
- **Errors:** empty statement / no kind / statement too long -> `memory_invalid`; unknown project -> `memory_project_unknown` listing the projects; unknown target or target of another scope -> `memory_target_unknown` / `memory_scope_mismatch`, **nothing written**; edge named `blocks` or `part_of` from or to knowledge -> `memory_edge_forbidden`; repo outside the project's repos in a locator -> `memory_repo_outside_project`. No error is ever raised for typing.

#### RG-ST41-1.2 : Attestation `@Invariant`
- **Ref:** US-1/AC-1.2, 1.3; RG-35.3
- **Formal:** `attestation = {author, verified, tool?, revision?, fingerprints, at}`; never modified. `author` = caller identity (`Context.caller`), `user` for the pilot's own calls, or a declared `(tool, id)` pair; `verified` is **false for every session** in this story (the check of RG-21.10 arrives with ST-38a; the field exists now, D-3), true only for the pilot (author `user`). `revision` = head of the caller's working copy read by OpenArbitre through `Repo::head` when the caller is inside a known repository of the project, otherwise declared by the caller and marked `declared`, or absent. `fingerprints` = `Repo::fingerprints(repo, Copy(path), paths)` for every `concerns` path (D-4); absent (not "absent file") when the caller is in no copy. `at` = machine clock.
- **Errors:** an author claiming another launched session's identity: not detectable before ST-38a; recorded as unverified (no refusal here, documented).

#### RG-ST41-1.3 : Keyed individuals and labels `@Invariant`
- **Ref:** US-1/AC-1.1, 1.7; RG-35.5; INV-171
- **Formal:** locator `(repo, path)` (empty path = repository) or `session:<id>`; `id = H(scope, key)`; naming a locator finds the active individual or creates it (statement = key, attestation = that of the write). `classify(scope, locator, C)` writes an edge `kind_of(individual, C)` with its own attestation; `kinds(individual) = {key kind} ∪ {C : kind_of active}`. Edges are retired by `retire_edge`, traced. An individual withdrawn then named again is **restored**, not duplicated.
- **Locator validity (DA F-8):** `path` is relative, uses `/`, has no `..`, no empty or `.` component, no NUL or control character, does not start with `-`; git is always called with `--` before paths. A repo is named by its declared project entry, never by a free path from the caller.
- **Errors:** repo outside the project -> `memory_repo_outside_project`; invalid path -> `memory_locator_invalid`.

#### Case matrix: US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Finding on a file, found by a sibling | Nominal | assert finding concerns `src/auth.rs`; sibling searches | same project | found, attestation shown unverified | 1.1, 1.2 |
| 2 | Pilot convention on the whole repo | Nominal | concerns `(repo, "")` | | found by every session, attestation `verified` (user) | 1.1, 1.2 |
| 3 | Kind outside the vocabulary | Edge | kinds = {`debt`} | `debt` unknown | accepted, `untyped` | 1.1 |
| 4 | Link to another project | Error | `concerns` target of project B | | `memory_scope_mismatch`, nothing written | 1.1 |
| 5 | `blocks` toward knowledge | Error | edge `blocks(gesture, k)` | | `memory_edge_forbidden` | 1.1 |
| 6 | Unknown project / empty statement | Error | | | refused, nothing written | 1.1 |
| 7 | Writer outside any repository | Edge | no copy | | accepted, `revision` and fingerprints absent | 1.2 |
| 8 | Same file named twice | Edge | two asserts on `src/auth.rs` | | one keyed individual, two edges | 1.3 |
| 9 | Session claims an identity | Edge | `ARBITRE_SESSION=s1` | no launch record | accepted, `verified=false` | 1.2 |
| 10 | Two folders labelled differently | Edge | `classify(src/db, trap)` then `classify(src/db, convention)` | | one individual, two `kind_of` edges, no contradiction (ST-42) | 1.3 |
| 11 | Failure mid-write | Error | store failure after the edges | simulated crash | nothing visible, index unchanged | 1.1 |
| 11b | Hostile locator | Error | path `../x`, `/etc`, `-rf`, `a/./b` | | `memory_locator_invalid`, no git call | 1.3 |
| 11c | Withdrawn by another session | Edge | session B withdraws A's knowledge | | allowed, traced, B named | 3.1 |

## SPEC-US-2: Find and read

#### RG-ST41-2.1 : Search `@Invariant`
- **Ref:** US-2/AC-2.1, 2.5, 2.6; RG-35.6; INV-172
- **Formal:** `search(scope, words?, kinds?, concerns?, include_withdrawn?, page?) -> {results[<=20], next?}` with `results ⊆ {k : scope(k) = scope}`; scope required; no AI. Each result: `id, kinds, statement, last attestation {author, verified}, untyped, withdrawn?, freshness = not_evaluated, contradicted = not_evaluated`. Filtering on `to_recheck`, `contradicted` or `confirmed` -> `memory_state_unavailable` (D-5).
- **Errors:** scope absent -> `memory_scope_required` listing projects; no match -> empty result (never an error); malformed page token -> `memory_page_invalid`.

#### RG-ST41-2.2 : Text search `@Property`
- **Ref:** US-2/AC-2.2; frame DA reservation (tokenizer, BM25, limit)
- **External state:** the store with its text index.
- **Simulator:** `TextIndex` simulator (naive substring scoring) for module logic; the SQLite adapter against a real database.
- **Formal:** index over statements (and kind names); tokenizer `trigram remove_diacritics 1`; each query term longer than 6 characters is also searched truncated to 6 (so "authentification" finds "authentifier"); ranking BM25; default limit 20, paged by an opaque cursor; the filter on scope is applied by the caller's query, never trusted from the index. The index is derived and rebuildable from the store. Terms shorter than 3 characters match by prefix over the statement scan (D-6).
- **Errors:** index missing or stale -> rebuilt from the store, then answered.

#### RG-ST41-2.3 : Concerns by path prefix `@Invariant`
- **Ref:** US-2/AC-2.3; DA reservation
- **Formal:** `concerns = p` matches knowledge with an edge to a keyed individual whose path equals `p` or lies under `p/` (component-wise prefix; `src/auth` does not match `src/authz`); empty `p` = every path of the repo.

#### RG-ST41-2.4 : Read and nearest neighbours `@Invariant`
- **Ref:** US-2/AC-2.4, US-1/AC-1.6
- **Formal:** `read(id)` returns knowledge, **all** attestations (oldest first), edges (active and retired, marked), withdrawal trace. A knowledge of another scope than the caller's declared one is readable only when the scope is given and equal (no id-guessing across scopes: `memory_not_found`). `assert` returns the 3 best text matches of the scope, excluding the new item, for information.

#### RG-ST41-2.5 : Vocabulary `@Invariant`
- **Ref:** US-2/AC-2.7; RG-35.7, 35.9
- **Nearest neighbours bound (DA F-4):** the query is built from at most the 8 longest distinct terms of the statement, so a 2,000-character statement never builds an unbounded query.
- **Formal:** `vocabulary() -> {version, kinds, relations (name, domain, codomain, constraints), frozen flags, refused: []}`; no scope; read-only. `untyped(k)` = RG-35.9 evaluated against version 1.

#### Case matrix: US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 12 | "authentification" finds "authentifier" | Nominal | words | one statement with "authentifier" | found | 2.2 |
| 13 | Accent-insensitive | Edge | "securite" | "sécurité" stored | found | 2.2 |
| 14 | No scope in CLI | Error | search without project | 2 projects | refused, projects listed | 2.1 |
| 15 | Other project | Error | scope B | knowledge only in A | empty, never A's | 2.1 |
| 16 | More than 20 matches | Edge | common word, 45 matches | | 20 + cursor; next pages 20, 5; no duplicate, no gap | 2.2 |
| 17 | Folder prefix | Edge | concerns `src/auth` | edges to `src/auth/jwt.rs`, `src/authz.rs` | only `jwt.rs` | 2.3 |
| 18 | State filter not available | Error | filter `to_recheck` | | `memory_state_unavailable` | 2.1 |
| 19 | Withdrawn hidden unless asked | Nominal | | one withdrawn | absent, then present with `include_withdrawn` | 2.1 |
| 20 | One-letter term | Edge | "a" | | answered (prefix scan), bounded by 20 | 2.2 |
| 21 | Read by id from another scope | Error | id of A, scope B | | `memory_not_found` | 2.4 |
| 22 | Vocabulary | Nominal | none | | version 1, frozen entries, no refused name | 2.5 |

## SPEC-US-3: Withdraw and restore

#### RG-ST41-3.1 : Withdraw, restore `@Invariant`
- **Ref:** US-3/AC-3.1 to 3.3; RG-35.15; INV-177
- **Formal:** `withdraw(id)` writes the `withdrawn` field `{by, at}` of the knowledge record (the core item stays `active`: core `Deleted` is final and `set_status` is creator-only, so neither fits "restore" or "any author", DA F-1, D-8); `restore(id)` clears it, traced; attestations and edges kept; both idempotent in effect (second call refused `memory_state_unchanged`). A trace is one record, never overwritten (history kept). When `by` is a session and any attestation of the knowledge has author `user`, the reading shows `alert: user_knowledge_withdrawn` (derived from the trace; no stored alert). `withdraw_edge` likewise for typed edges.
- **Errors:** unknown id -> `memory_not_found`; already withdrawn -> `memory_state_unchanged`; withdrawing a keyed individual that still has active incoming `concerns` edges: allowed (edges stay, marked dangling in the reading, D-7).

#### Case matrix: US-3

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 23 | Withdraw then restore | Nominal | withdraw, restore | | readable both times, two traces | 3.1 |
| 24 | Session withdraws user knowledge | Edge | | attestation `user` | alert shown in reading | 3.1 |
| 25 | Withdraw twice | Error | | withdrawn | `memory_state_unchanged` | 3.1 |
| 26 | Export | Nominal | export of the scope | one withdrawn | withdrawn included | 3.1 |

## SPEC-US-4: Projects

#### RG-ST41-4.1 : Declare a project `@Invariant`
- **Ref:** US-4/AC-4.1 to 4.3; RG-35.2, 25.12 (amended, CONFLIT-30)
- **Formal:** `project set(name, environment, repos+)` is `pilot_only`, mutating; name unique; `repos` disjoint from every other project's repos; `project list` is an ordinary read. A project record is replaced by a new write (history kept); the environment of existing knowledge is a copy and does not follow a change (AC-4.3).
- **Errors:** repo already in another project -> `memory_repo_taken` naming it; invalid environment -> `memory_invalid`; call from CLI/MCP -> `pilot_only` refusal (core).

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 27 | Declare | Nominal | project A, employer, repo r1 | | listed | 4.1 |
| 28 | Repo in two projects | Error | project B with r1 | A has r1 | refused | 4.1 |
| 29 | Session declares | Error | CLI / MCP call | | refused `pilot_only`, absent from help and tool list | 4.1 |
| 30 | Environment changed after | Edge | A employer -> personal | knowledge exists | old knowledge keeps `employer` | 4.1 |

## SPEC-US-5: Knowledge is not work

#### RG-ST41-5.1 : Exclusion `@Invariant`
- **Ref:** US-5/AC-5.1; RG-35.1; INV-167
- **Formal:** one predicate `is_work` (existing, `core::item`) is false for knowledge and is the **only** filter used by stack, counts, score, "where were we"; `unblocks`/`playable`/`cycles` never see knowledge; edges `blocks`/`part_of` with a knowledge endpoint are refused (RG-ST41-1.1).

#### RG-ST41-5.2 : Display time `@Property`
- **Ref:** US-5/AC-5.2
- **External state:** store with 1,000 knowledge items.
- **Formal:** time to list the pilot's stack and to answer a search is **measured** on 1,000 pieces; the result fixes the threshold at which a derived projection is added (ST-06 coupling). No target is invented here.

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 31 | Stack ignores knowledge | Nominal | stack, count, score | 3 gestures, 1,000 knowledge | identical to 3 gestures alone | 5.1 |
| 32 | Gesture blocked by knowledge | Error | `blocks` edge | | refused | 1.1, 5.1 |

## Dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-A1 item/edge/store, `pilot_only`, `Context.caller` | Internal | knowledge items and typed edges, pilot-only action | Blocking, merged |
| ST-07 MCP | Internal | tool surface | Blocking, merged |
| `Repo::head`, `Repo::fingerprints` | Internal/external (git) | revision and fingerprints at write | `fingerprints` real adapter needed here (D-4) |
| SQLite FTS5 via bundled `rusqlite` | External | text index in the write transaction | Blocking; no new dependency (bundled build), to be checked |
| ST-38a identity, ST-42 | Internal | verified flag, derived states | Non-blocking (deferred) |

## Conflicts and ambiguities

| # | Rules | Description | Proposed resolution |
|---|---|---|---|
| [CONFLIT-1] | RG-35.7 vs the plan's "Couvre" | RG-35.7 lists `confirm` and `correct` among the surfaces, the plan assigns RG-35.14 to ST-42 | Arbitration A-1 (recommendation: ST-42) |
| [CONFLIT-2] | RG-35.6 vs "Couvre" | results expose `contradicted`, `to recheck`, `confirmed` whose rules are ST-42 | Arbitration A-2: `not_evaluated`, never "up to date" |
| [CONFLIT-3] | plan line vs F-4 gel rule | `tbox-entry`, `tbox-version`, `compatible` have no consumer in ST-41 | Arbitration A-3 |
| [CONFLIT-4] | RG-35.3 vs `Git::fingerprints` stub (ST-33 note: "ST-42") | immutable attestations need fingerprints at write | Arbitration A-4 |
| [CONFLIT-5] | frame matrix row 3 vs ST-41 scope | "search from another project refused" depends on session binding (RG-26.7, ST-42/ST-38a) | not tested here; explicit scope only |

## Candidate invariants

### @Invariant
- `INV-ST41-1` : assert writes knowledge, edges, individuals, first attestation and index entry all or nothing; never refused for typing.
- `INV-ST41-2` : a search result and an edge never leave their scope; scope required.
- `INV-ST41-3` : attestations immutable; `verified` true only for author `user` until ST-38a.
- `INV-ST41-4` : at most one active keyed individual per `(scope, key)`; id derived from the pair.
- `INV-ST41-5` : knowledge is not work (`is_work` false), never in a stack, count, score; no `blocks`/`part_of` edge to it.
- `INV-ST41-6` : withdraw and restore are traced; nothing physically erased.
- `INV-ST41-7` : `project set` is pilot-only, absent from CLI help and MCP; repos disjoint across projects.
- `INV-ST41-8` : `untyped` is derived from the base vocabulary, never stored; derived states of ST-42 are never reported as "up to date".
- `INV-ST41-9` : path match is component-wise prefix.

### @Property
- `PROP-ST41-1` : for any interleaving of asserts by two sessions, every acknowledged knowledge is found by a search of its scope; no result of another scope (simulated sessions, real SQLite).
- `PROP-ST41-2` : index equals the rebuild from the store after any sequence of assert, withdraw, restore (reconstructibility).
- `PROP-ST41-3` : pagination returns every match exactly once, in stable order, for any page size <= 20.
- `PROP-ST41-4` : "authentification" finds "authentifier" (matrix row 12), accents folded.

## Decisions taken by default (details in `arbitrations.md` when they need Quentin)

- D-8 (arbitration A-5): withdrawn flag and typed edges in own records, core contract untouched.
- D-1 English stored names, French display names. D-2 statement bound 2,000 characters. D-3 `verified` false for sessions. D-4 real fingerprints now (A-4). D-5 `not_evaluated`. D-6 short terms by scan. D-7 dangling edges allowed, marked.
