# Architectural framing: ST-42, Shared memory (vocabulary, contradictions, freshness)

Sources: `02_specs.md` (RG-ST42-*), `.ctdd/cadre/03_archi.md` "Memoire" (contradictions incremental, same transaction, examples at display) and A-5, plan v4.1 § ST-42, ST-41 `03_archi.md` and `docs/decisions/ST-41-memory.md`, code at `71ed474`. Descriptive: the plan decides the how. Phase 3 applied by hand: the `architecte` skill returned instructions only.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/memory` (`arbitre-memory`, `no_std` + alloc, core only) | rules, formats, store ops of ST-41; `vocab.rs` holds version 1 as consts, `untyped` over it | new pure files `tbox.rs` (versions, entries, fold, `untyped` over the current vocabulary), `contradict.rs` (`contradictions`), `promote.rs` (`candidate`, proposal), `fresh.rs` (`to_recheck`, `confirmed`, `alert`); `record.rs` gains three dispositions; `ops.rs` gains `confirm`, `correct`, `answer`, `reconcile`, vocabulary edits and a **reconcile step inside each existing write** | extension (new files + one hook per write) |
| `crates/core` | frozen contract; `apply_items` (read, plan, one `apply_local`), `ItemOp::{Create, SetStatus, Choose}`, `PendingDecision`, `may_set_status` (foundation may close its own items) | none: questions are ordinary `pending_decision` items created by `Actor::Foundation` | none |
| `crates/sources` `Git` | real `fingerprints` (blob, folder tree; `Place::Copy` and `Place::Default`) since ST-41 | none; `Place::Default` falls back to `HEAD` when `origin/HEAD` is unset (known ceiling, spec hypothesis) | none |
| `crates/sqlite` | store and FTS index of ST-41 | none: no new text to index (questions are not knowledge; the index keys on `arbitre/knowledge` and its item title) | none |
| `crates/agents` | `Capability`, `watched_rules`, `SimLauncher`, claude adapter | one variant `Capability::Memory`, one row in `watched_rules`, the simulator and the claude adapter declare it | extension (small) |
| `crates/cli/src/wiring/arbitre_memory.rs` | derived actions `arbitre memory ...`; `identity` (every session unverified), `evidence` (current directory), `summary_row` (`not_evaluated`) | new child file `arbitre_memory_vocab.rs` (pilot-only: `vocabulary set/remove`, `answer`; readers: `question show`, `reconcile`, `confirm`, `correct`); `identity` and `evidence` take the launched session when proven; `summary_row` gets the derived states; scope binding applied in `project_of` | extension + new child file |
| `crates/cli/src/wiring/agents_session.rs` | session records, `caller()` (ST-38a `identify`), launch | `pub(super) proven(...)` accessor (id, tool, repo, copy); `session_launch` result gains `memory` | extension (2 small edits) |
| `crates/cli/src/wiring/arbitre_pilot.rs` | foundation pilot actions (`item.choose`, `item.done`, `item.reopen`) | guard: refuse a memory question with `use_memory_answer` (item id `mq-...`, one record read) | extension (one check) |
| `crates/plan`, `crates/web` | stack, score; interface | none; the stack shows questions as ordinary pending decisions | none |

```
crates/memory/src/{tbox,contradict,promote,fresh}.rs   pure rules (Full)
crates/memory/src/{record,ops}.rs                      4 dispositions, reconcile hook, confirm/correct/answer
crates/agents/src/{launcher,session}.rs                Capability::Memory, watched row
crates/cli/src/wiring/arbitre_memory_vocab.rs          vocabulary edits, answer, question show, reconcile
crates/cli/src/wiring/{arbitre_memory,agents_session,arbitre_pilot}.rs   small edits (see above)
crates/cli/tests/memory_vocab.rs, memory_fresh.rs, memory_launch.rs   acceptance through the real binary
```
New dependency: none. CI crate-edge rows: none (no new crate).

## Existing patterns to respect

| Pattern | Where | Notes |
|---|---|---|
| Pure rules in `arbitre-memory`, I/O in `wiring/` | ST-41 | contradictions, candidates, freshness comparison are pure functions over plain views |
| One `apply_items` per write, own records plus item ops, records "all or nothing" | ST-41 `ops.rs` | the question writes ride in the same batch as the write that raised them |
| `pilot_only` actions never derived in CLI or MCP, `Actor::Pilot` | ST-36, ST-44 | `vocabulary set/remove`, `answer` |
| Dispositions `arbitre/<name>`, canonical JSON, empty text = absent | ST-A1, ST-41 | `tbox-version`, `tbox-entry`, `compatible`, `memory-question` declared here (ST-41 A-3) |
| Verified caller from the session record and its token | ST-38a `caller()` / `identify` | reused for `verified` and the binding; no new identity mechanism |
| `Repo` port for git, argument vectors, never a shell | ST-33 | freshness uses `Repo::fingerprints` only |
| Settings in `arbitre/settings/pilot`, key `<owner>.<name>` | `arbitre_pilot.rs` | `arbitre.memory_n_promo` |
| Error ids `snake_case`, add-only, listed in `CONTRIBUTING.md` | ST-33, ST-41 | 14 new ids (specs D-10) |
| Conformance: every non-pilot action refuses deterministically on minimal input | ST-33 F-1 | new reader actions (`confirm`, `correct`, `question show`, `reconcile`) refuse on empty input |

## Decisions

1. **Vocabulary = base consts + stored versions (v2, DA F-9: one record kind).** `vocab.rs` stays the frozen version 1. Stored `arbitre/tbox-version/<n>` (fields `at`, `by`, `change` = `add(entry)`, `modify(entry)`, `remove(name)` or `refuse(name)`) are the only source; entries and refused names are folded from them, so no second record repeats a fact. `current` is a pure fold; reading version `n` folds the first `n` versions. `tbox-version` ids are the zero-padded number; two concurrent edits (one pilot, so rare) collide on `id taken` and the second retries with the next number. No version read goes through the index. Names compare in normal form (specs RG-ST42-1.5).
2. **Questions are items plus a record.** `arbitre/memory-question/<H(kind, key)>` holds `kind`, `key`, `state` (`open | answered | lifted | moot`), `by`, `generation`, `item` (item id), the proposal (promotion) or the pair and motif (contradiction), `authors_at_moot`. The item is a `pending_decision` created by `Actor::Foundation` for the pilot, with the explicit id `mq-<record id>-<generation>` (parsable: the interface passes the item id, the record is resolved from it and confirmed by a read), options set at creation. A record is open only while its item is active (specs liveness rule): reconcile reads the item state with the record and writes a new generation when they disagree. Closing a question writes the record and `SetStatus done` (lifted, moot) or `Choose` (answer) in one batch. A reappearing contradiction writes a new generation and a new item, so no closed core item is ever reopened. The title carries ids and names only (D-6).
3. **Reconcile hook.** Each write of `ops.rs` builds the pre- and post-write view of the neighbourhood of the subjects it touches (the knowledge, its edge endpoints, the keyed individuals), runs the pure functions on both, and appends the question ops to its own batch. Whole-scope recomputation happens only for a vocabulary change (every pair of the scopes whose edges use the changed name) and for `memory reconcile`. `ponytail:` `Pile::load` still rereads the whole `attestation` and `knowledge-edge` categories (ST-41 measured ceiling, about 68 ms per 1,000 pieces); the view for reconcile is built from the same load, so a write costs one extra pass, not a second reread. The derived projection of ST-41's threshold is the answer if the new measurement (T-8) crosses 100 ms.
4. **Race handling.** `apply_items` is read, validate, write, not one SQLite transaction (its `ponytail:` comment). Two writers can both plan the same deterministic question id; the second is refused by the core (`id taken`). The write loop catches that one refusal, rereads and plans again once. If the batch with its question ops still fails after the retry, the write is applied without them and reports `reconcile: pending` (never refused for it, INV-ST41-1). The ST-41 operations `withdraw`, `withdraw_edge` and `restore` use `apply_local` today: they move to the `apply_items` path (read, plan, one batch) so they can carry question ops. A pair of simultaneous writes that each saw the other missing leaves a contradiction without question: `memory reconcile` (idempotent, whole scope) and the next write touching a subject repair it; `contradicted` is derived and never waits for the question.
5. **Freshness at read.** A search page collects the `paths(k)` of its results, groups them by repository and calls `Repo::fingerprints` once per repository with the reader's place; results get `freshness` from the pure comparison. The reader's place comes from the call: a proven session gives `Copy(its copy)` for its repository and `Default` for the others; any other caller gives `Default`. Repository entries are paths of clones; a non-directory entry is unreadable (spec A-6). A `states` filter on `to_recheck` runs while the page is filled, one fingerprint call per round of 40 hits (ST-41 `ROUND`). `ponytail:` folder fingerprints in a copy run `git add` on a scratch index (ST-41), slow on large folders; measured in T-8.
6. **Identity and binding (v2, DA F-5).** The memory `Env` holds a `SqliteStore`, not a module `Context`. The wiring builds `ModuleStore::new(store, "agents", author, clock)` (public constructor) and calls a new `pub(super)` accessor of `agents_session.rs`, `proven(view, caller) -> Option<Proven { id, tool, repo, copy }>`, built on the existing `caller` (`identify`, token digest); `Rec` keeps its private fields and gains none. When the `agents` module is not in the build (`Env.modules`), there is no session: unverified and unbound as today. A proven session is `verified`. Repository identity is by canonical path (specs RG-ST42-4.1), done once per call. `project_of` becomes: bound session -> its project or `memory_no_project`, an explicit other project -> `memory_scope_forbidden`; otherwise as in ST-41. `evidence` reads the session's copy when bound, else the current directory (ST-41). Trusted authors are `user` and verified session ids; the author text keeps the ST-44 stripping of control characters.
7. **Answers and guard.** `arbitre.memory.answer(question, option, adjustments?)` is `pilot_only`, `Actor::Pilot`, writes the effect and the `Choose` in one `apply_items`. `arbitre.item.choose`, `arbitre.item.done` and `arbitre.item.reopen` refuse with `use_memory_answer` when the item id starts `mq-` and the record resolved from it exists (parse the id, one `state` read; no category scan). `answer` and `question show` take the item id. Core stays untouched.
8. **Launch.** `session_launch` looks up the project of `ask.repo` among `ops::projects`, adds `memory` to the result, and never refuses for a missing project. The launch message gains one fixed line saying the memory tools exist (A-5 amended; no content, no project name). `Capability::Memory` is declared by the Claude adapter (its tool-server config already exposes the whole catalogue) and by `SimLauncher`; a launcher without it adds a watched row.
9. **Settings.** `arbitre.memory_n_promo` is read from `arbitre/settings/pilot` at reconcile time, default 3, values below 2 treated as 3 (as `SessionSettings`: a missing or invalid value gives the default).
10. **Examples at display.** `question show(id, environment)` reads the question record, then at most 3 statements per scope of the given environment through the existing search (`partition` filter, kind or edge name `n`); nothing is stored or indexed. Pilot callers only see the examples; a bound session is refused (`pilot_only` action) so statements of another environment never reach a session.
11. **`is_work` stays the single exclusion.** Questions are work (pending decisions); knowledge is not. The 1,000-knowledge regression of ST-41 gains open questions among its fixtures (one stack with 200 open questions).
12. **Grouped stack item (A-8 amended).** A record `arbitre/memory-question/group` (`generation`, `item`) and one item `mg-<generation>`, title `Knowledge to arbitrate (N)`, `N` = open questions + alerts on the pilot's knowledge. Reconcile appends its ops (`Create`, `Update` of the title, `SetStatus done`) to the batch of each write, same liveness rule as questions; the count of alerts is derived from the withdrawal trace (no record). Questions are **records only** (A-8 amended: no stack slot of their own, so no item): `arbitre/memory-question/<H(kind, key)>` with `kind`, `key`, `state`, `generation`, `by`, proposal or pair and motif. The question id the interface and `memory answer` use is the record id (`mq-<H>`); a reappearing contradiction reopens the record with `generation + 1`. This supersedes decision 2 (item per question, `mq-<record>-<generation>` ids) and the `mq-` guard of decision 7: only the group item `mg-` exists on the core side, guarded `use_memory_answer`. The group item carries no option; the interface opens the list (`memory question list`).

## DDD classification

| Component | Zone | Rigour |
|---|---|---|
| `tbox.rs`, `contradict.rs`, `promote.rs`, `fresh.rs`, reconcile planning, `confirm`/`correct`/`answer` in `ops.rs`, new dispositions in `record.rs` | Core | Full: mutation >= 85% (suspended in sprint v4.1, catch-up later) |
| `Capability::Memory` and watched row | Supporting | Std |
| Wiring (`arbitre_memory_vocab.rs`, edits to `arbitre_memory.rs`, `agents_session.rs`, `arbitre_pilot.rs`) | Supporting | Std |
| `Git::fingerprints` contract tests (squash, deleted branch, removed copy) | Generic | Gen: real temporary repository |

## Dependencies

Internal: `arbitre-core` <- `arbitre-memory`; `arbitre-agents` -> core (Capability only; memory and agents do not depend on each other, the wiring joins them); `arbitre` -> all. No edge forbidden by the CI crate-edge script is introduced. External: git CLI.

## Constraints and limits

- **Frozen contract**: ST-04 contract and ST-41's `TextIndex` untouched; three new dispositions are declared here (`tbox-version`, `compatible`, `memory-question`) and frozen when ST-42 merges. `arbitre/item` data unchanged.
- **Compatibility with ST-41 data**: knowledge written by ST-41 has attestations with `verified = false` and per-file fingerprints: it reads as `to_recheck` only if the content changed; authors not verified do not count for promotion (an early flood is not possible from old data). No migration.
- **Performance**: freshness costs one `fingerprints` call per repository per page (file: one `hash-object` or `ls-tree` each, folder in a copy: a scratch index); contradictions are planned on a neighbourhood. To measure in T-8: one assertion with 1,000 pieces (ST-41: 25 ms), a search page with freshness, and a write that adds a constraint over 1,000 pieces.
- **Concurrency**: SQLite serialises each `apply_local`; read-plan-write is not one transaction (retry once, repair by `reconcile`, decision 4).
- **Wasm**: new `arbitre-memory` files stay `no_std` (the wasm32 check of CI); git, settings read and wiring live in native crates.
- **Bounded context**: the memory knows sessions only through the proven caller (`identity`, `repo`, `copy`); it never reads a session record itself.

## Anti-patterns and risks

| Item | Impact | Recommendation |
|---|---|---|
| `apply_items` read/validate/write is not atomic | duplicate or missing questions under two processes | retry once plus `memory reconcile`; test with two real processes |
| `Pile::load` rereads whole categories on every read and write | reconcile and freshness add passes | reuse one load per call; measure; projection if > 100 ms |
| `Rec` is private to `agents_session.rs`; the memory `Env` has no module `Context` | binding and verified identity cannot be written as a one-liner | `proven(...)` accessor over a `ModuleStore` for `agents` (decision 6) |
| Project repository entries accept any name without `:` | freshness unreadable for names | A-6: directory entries; `project list` shows `readable` |
| `Place::Default` falls back to `HEAD` when the clone has no `origin/HEAD` | a clone on a feature branch reads that branch as "default" | documented ceiling; a real default-branch lookup is a follow-up in `arbitre-sources` |
| Core `item.choose`, `item.done`, `item.reopen` act on any decision without memory effect | effect lost, or a question and its record disagree | guard on the three (decision 7) plus the liveness rule (decision 2) |
| Question titles and the vocabulary use names written by sessions | hostile or oversized text reaches the pilot's stack and other agents' `item list` | well-formed names only (specs RG-ST42-1.5) |
| Folder fingerprints in a copy count untracked files | folder-level statements may read `to_recheck` from debris | `ponytail:` ceiling (specs D-12) |
| One name used as kind and as relation | two sorts, one question | sort rule of specs D-3 |
| Wiring file `arbitre_memory.rs` is 751 lines | review size | new child file for the pilot-only and question actions |

## Decisions added in PR 3

13. **Alerts marked seen (Quentin, 2026-12-06).** One category `alert-seen`, record id = knowledge or edge id, field `at` (the trace time of the alert acknowledged, `0` for an edge). `Pile` loads it with the other categories; one pure predicate `fresh::unseen(alert_at, seen_at)` decides whether an alert counts; the alert of a knowledge or an edge is computed in one place (`Pile::knowledge_alert`, `Pile::edge_alert`) for `summary`, the reconcile count and `seen`. `ops::seen` is one `commit` (record plus the reconcile step in the same batch), so the grouped title follows N at once. Wiring: `arbitre.memory.seen`, `pilot_only`, input `id`, no project needed (the pilot sees every scope).
14. **Launch result and project (A-9).** `ModuleStore` is namespaced: `session_launch` (module `agents`) cannot read the memory's `project` records, and the frozen core stays untouched. The result `memory` therefore says whether the launcher offers the memory (`tools` or `none: launcher without memory capability`); the project is resolved from the session's repository at each memory call (`project_of`), as RG-ST42-4.1 already requires. The launch line is added in `make_copy` when the launcher has `Capability::Memory`.
