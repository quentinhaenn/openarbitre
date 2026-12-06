# Implementation plan: ST-42, Shared memory (vocabulary, contradictions, freshness) (v2)

v2 folds DA iteration 1 (`05_da_review.md`): F-1 (question liveness, `mq-` ids, guard on `reopen`), F-2 (a failed question write never refuses the write), F-3 (well-formed names), F-4 (repository identity), F-5 (`proven` accessor, no `Rec` change), F-6 (rows assigned), F-7 to F-11.

Phase 4 applied by hand: the `planner` skill returned instructions only; its format and rules were followed.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST42-*, INV-ST42-*, PROP-ST42-*, D-1 to D-10), `03_archi.md` (decisions 1 to 11); frame `.ctdd/cadre/04_plan.md` v4.1 § ST-42 (L, arbitrage moyenne, 419 min).
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; catch-up on `crates/memory/src` (Full). Tests assert exact values and boundaries; each test is tried against one broken variant and the PR says so.
- Estimates are human-scale (agents are faster; the bottleneck is arbitration). Sum of tasks: 630 min against 419 in the frame (+50%: reconcile hook in every write, verified identity, session binding, `Capability::Memory` were not in the frame's count). Three PRs keep each reviewable; A-7 asks whether to split the story instead.
- Tasks marked **[A-n]** depend on an arbitration of `arbitrations.md`; the plan holds the recommended option.

## Technical context
- **Codebase**: `arbitre-memory` (new pure files, `record.rs`, `ops.rs`), `arbitre-agents` (`Capability`), wiring (`arbitre_memory.rs`, new child file, `agents_session.rs`, `arbitre_pilot.rs`).
- **Stack**: Rust 2024, `no_std` + alloc for the memory crate, `proptest`, git CLI through `Repo`; **no new dependency**, no new crate.
- **Patterns**: pure rules plus thin wiring; one `apply_items` per write; canonical JSON dispositions; `pilot_only` actions through `Actor::Pilot`; error ids add-only.

## Pre-plan analysis

### Over-engineering detected
- A parent question per TBox version (frame row 12) against Q-M2: not built, one question per pair **[A-4]**.
- A stored copy of examples, statements or authors in questions: not built (`authors_at_moot` is the only author data, ids only, for K-14).
- A derived projection of derived states: not built before T-9 measures (ST-41 threshold 100 ms).
- Alert records or a stack item for alerts: not built, derived from the trace **[A-8]**.
- A stemmer, a default-branch lookup in `arbitre-sources`: not built (`ponytail:` ceilings named).
- A stack item per alert or per question: not built (A-8 amended): one grouped item `mg-<generation>` whose title carries `N`.
- Re-opening a closed core item: not built; a new generation gives a new item (archi decision 2).

### Under-engineering detected
- `identity` still marks every session unverified (ST-41 D-3) while ST-38a is merged: T-5 plugs the proven caller, or no promotion can ever fire.
- `Rec` is private and the memory `Env` has no module `Context`: T-5 adds a `proven` accessor over a `ModuleStore` for `agents` (absent module: no session).
- Names written by sessions reach question titles and the vocabulary: T-1 adds `normal_form` and `well_formed` (specs RG-ST42-1.5).
- `withdraw`, `withdraw_edge` and `restore` use `apply_local`: T-4 moves them to the `apply_items` path to carry question ops.
- `apply_items` is not one transaction: duplicate-id retry and `reconcile` are planned (T-4), with a two-process test.
- Core `item.choose` would silently lose a question's effect: guard in T-6.
- Project repository entries are not checked to be directories: freshness reports `repo_unreadable` and `project list` shows `readable` (T-5) **[A-6]**.

### Risks
| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | Foundation `SetStatus`/`Create` of a question item refused by the core in a way the specs did not foresee | Low | Questions cannot close | first step of T-4 is a 20-line probe test (create, close, new generation as `Actor::Foundation`); red means stop and report |
| R-2 | Reconcile slows every write beyond the 100 ms threshold with 1,000 pieces | Medium | Projection needed | one `Pile::load` per call; T-9 measures; neighbourhood-only planning |
| R-3 | Two-process race produces a lost or duplicate question | Medium | Wrong stack | retry once, `reconcile`, test with two spawned processes (PROP-ST42-2) |
| R-4 | Trusted-author rule makes promotion unreachable until sessions are launched | Medium | Feature feels dead | A-1 answer; `question` is testable with simulated launched sessions; `memory_n_promo` setting |
| R-5 | Real-git tests flaky (fsmonitor, global config, squash fixtures) | Low | Red CI | `git` helper already disables fsmonitor; temp repos with local config; squash built by `git merge --squash` in the fixture |
| R-6 | Pilot-only actions need the interface (ST-36/ST-45) to be used by Quentin | Medium | Not usable before the UI | actions are testable in-process as `UiUser`; ST-45 lists them in its fiche |
| R-7 | Frame rows (12 and the `a_classe` names) differ from what is built | Low | Confusion | T-9 amends the ST-42 fiche and the frame wording (A-4, CONFLIT-ST42-1) |

## Tasks

Three PRs, in this order: **PR 1** (T-1 to T-3: pure rules), **PR 2** (T-4 to T-6: records, reconcile, identity, actions), **PR 3** (T-7 to T-9: launch binding, end to end, measure and docs). Each PR green by itself.

### T-1 : Vocabulary versions and `untyped` over the current vocabulary
- **Zone**: Core / Full. **Refs**: RG-ST42-1.1, 1.4; INV-ST42-1, 2.
- **Dependencies**: none.
- **Deliverable**: `crates/memory/src/tbox.rs`: `Entry`, `Change` (add, modify, remove, refuse), `Version`, `Tbox::fold(versions)`, `current()`, `at(n)`, refused names, validation (frozen, exists, unknown, unknown end) as typed refusals; `normal_form` and `well_formed` (specs RG-ST42-1.5), used by membership and `untyped`; `untyped` of `vocab.rs` re-expressed over a `Tbox` (the version 1 consts stay the base). Wasm32 build.
- **Completion**: rows 14, 15, 56, 57 at rule level; literal-value tests: version 1 equals the ST-41 consts; add, modify, remove produce versions 2, 3, 4 and the old versions read back unchanged; removing a name refuses it, adding it again un-refuses; frozen entries refuse modify and remove; `untyped` flips for a kind added by a version without touching knowledge; an unknown domain refuses.
- **Effort**: M (70).

### T-2 : `contradictions` and `candidate` pure
- **Zone**: Core / Full. **Refs**: RG-ST42-1.2, 2.1; INV-ST42-3, 4; PROP-ST42-5.
- **Dependencies**: T-1.
- **Deliverable**: `contradict.rs` (`contradictions(view, tbox, compatible) -> pairs with motif`, value normalisation) and `promote.rs` (`counting_authors`, `candidate`, the observed-ends proposal and single-valued rule, moot and `authors_at_moot` rule, `sort_of`). A plain view struct as input (knowledge, edges, attestations of one scope), no store.
- **Completion**: proptest: any permutation of the input gives the same set (PROP-5); rows 17 to 19, 21, 22 with literal pairs; "1.4" and "1.4" agree; "1.2" and "1.4" contradict; value normalisation (case, spaces); compatible pair excluded for its motif only; class of key excluded in motif (c); `candidate` false below N, true at N distinct trusted authors, unverified and withdrawn do not count, refused name not a candidate; moot then same authors not a candidate, a new author is.
- **Effort**: L (100).

### T-3 : Freshness, `confirmed`, alerts pure
- **Zone**: Core / Full. **Refs**: RG-ST42-3.1, 3.2, 3.4, 3.5; INV-ST42-8, 10; PROP-ST42-3.
- **Dependencies**: none (parallel).
- **Deliverable**: `fresh.rs`: `paths_of`, `to_recheck(att fingerprints, reader fingerprints)` with reasons, `confirmed(attestations)` over trusted authors, `alert(trace, attestations, edges)` with the three alert kinds, `states` filter predicate.
- **Completion**: literal tests: missing, absent, different, equal; no path never stale; one absent path among several makes it stale; folder-level change reflected through the given fingerprints; `confirmed` needs two distinct trusted authors (two unverified do not); alert only when a session withdrew and `user` attested, `corrected` when `derived_from` exists, none for the pilot's own act.
- **Effort**: S (40).

### T-4 : Dispositions, reconcile hook, confirm, correct, answer
- **Zone**: Core / Full. **Refs**: RG-ST42-1.2, 1.3, 2.2 to 2.5, 3.2, 3.3; INV-ST42-4, 5; PROP-ST42-1, 2, 4. **[A-3, A-4]**
- **Dependencies**: T-1, T-2, T-3.
- **Deliverable**: first step, the probe of R-1; `record.rs`: `tbox-version`, `compatible`, `memory-question` with decoders and `Out` writers; `ops.rs`: `withdraw`, `restore`, `withdraw_edge` move to the `apply_items` path, then the reconcile planner is appended to `assert`, `classify`, `withdraw`, `restore`, `withdraw_edge` (pre- and post-view of the touched neighbourhood, question ops in the same batch, item ids `mq-<record>-<generation>`, record open only with an active item, retry once on `id taken`, then the write is applied without question ops and reports `reconcile: pending`); `reconcile(scope)` whole scope; `confirm`, `correct`, vocabulary `set`/`remove`, `answer` (promotion accept/refuse, contradiction keep_first/keep_second/both) each one batch; the grouped item `mg-<generation>` (RG-ST42-2.6: create, title `Update`, done at 0; `N` = open questions + alerts of the pilot's knowledge) planned in the same reconcile step; the R-1 probe also decides whether question items can be kept off the stack (archi decision 12, F-12: decide "taken" by reading item state, not the message).
- **Completion**: matrix rows 1 to 11, 17 to 26, 32, 37, 42, 55 (liveness at store level), 56, 57, 58, 59, 60 against a real store and `SimRepo`; row 20 by two real processes asserting the opposite statements then `reconcile`; open questions equal current contradictions after any sequence of asserts, withdrawals, corrections and vocabulary changes (PROP-2, proptest); a refused write leaves no question; a lifted question is closed `lifted` with the writer's author and its item done; a reappearing contradiction opens generation 2 with a new item; `correct` is one batch (crash simulation: nothing visible); 200 open questions leave `plan list` consistent with the gestures plus questions.
- **Effort**: L (130).

### T-5 : Verified identity, reader place, binding rules, derived states in results
- **Zone**: Supporting / Std (wiring) with Core rules already in T-3. **Refs**: RG-ST42-3.1, 3.5, 4.3; INV-ST42-6, 8; PROP-ST42-3. **[A-1, A-6]**
- **Dependencies**: T-3, T-4.
- **Deliverable**: `agents_session.rs`: `pub(super) proven(view, caller) -> Option<Proven {id, tool, repo, copy}>` on the existing `caller`; `arbitre_memory.rs`: `identity` builds a `ModuleStore` for `agents` (none when the module is not in the build) and takes the proven session, verified plus the session id; `summary_row` and `read` carry string fields `freshness` (`up_to_date|to_recheck|no_path`), `contradicted` (`yes|no`), plus `freshness_reason`, `question`, `confirmed`, `alert`, replacing `not_evaluated`; the ST-41 tests that assert `not_evaluated` and `memory_state_unavailable` for the three states (row 18) are rewritten in this task; the `states` filter accepts the five names (`memory_state_unavailable` only for unknown names); freshness by one `Repo::fingerprints` call per repository per page, reader place per RG-ST42-3.1; `project list` shows `readable`.
- **Completion**: rows 29 to 36, 38, 39, 40, 41, 43 through the real binary and `SimRepo`; the adapter contract on a real temporary repository: squash merge, deleted branch, removed copy, uncommitted edit, folder change (row 30, 31); 45 knowledge with 30 stale give pages of 20 and 10; an unreadable repository gives `to_recheck` with the reason; the ST-41 rows 2 and 9 still pass (pilot verified, unlaunched session unverified).
- **Effort**: L (110).

### T-6 : Surfaces: vocabulary edits, answer, questions, guard
- **Zone**: Supporting / Std. **Refs**: RG-ST42-1.3, 1.4, 2.3, 2.5, 3.2, 3.3; INV-ST42-5, 9; AC-35.6, 35.7. **[A-2, A-3]**
- **Dependencies**: T-4, T-5.
- **Deliverable**: `crates/cli/src/wiring/arbitre_memory_vocab.rs` and one `#[path]` line: `pilot_only` `memory vocabulary set`, `memory vocabulary remove`, `memory answer`, `memory question show` (with `environment`; both take the question **item id** `mq-...`); readers `memory confirm`, `memory correct`, `memory reconcile`, `memory vocabulary` extended (current, `--version n`, refused names, stored entries marked frozen or not); setting `arbitre.memory_n_promo` read at reconcile; the guard in `arbitre_pilot.rs` on `item.choose`, `item.done` and `item.reopen` (`use_memory_answer`, ids `mq-` and `mg-`, row 61); 13 error ids in `CONTRIBUTING.md`.
- **Completion**: rows 4, 5, 7, 12 to 16, 24, 27 through the real binary and the tool list: the four pilot actions absent from help and tools and refused by `pilot_only`, accepted as `UiUser`; minimal-input refusals for the readers (conformance green); `question show` for an employer-only name from the personal environment gives no example (row 7); `item.choose`, `item.done` and `item.reopen` on a question refused, and a record left open on a non-active item repaired by the next write (rows 27, 55).
- **Effort**: L (110).

### T-7 : Launch: binding, no-project signal, `Capability::Memory`
- **Zone**: Supporting / Std. **Refs**: RG-ST42-4.1, 4.2; INV-ST42-7; AC-26.6. **[A-5]**
- **Dependencies**: T-5.
- **Deliverable**: `project_of` binds a proven session (`proven`, T-5) by canonical repository path (default project, `memory_scope_forbidden`, `memory_no_project`); `evidence` uses the session's copy (absent when removed); `project list` filtered; `session_launch` result field `memory`; one fixed line in the launch message (`LaunchSpec.prompt`) saying the memory tools exist, only for a launcher with `Capability::Memory` (A-5 amended); `Capability::Memory` in `launcher.rs`, `watched_rules` row in `session.rs`, declared by the claude adapter and `SimLauncher`.
- **Note (A-9)**: the `memory` field of the launch result cannot name the project (the `agents` namespace cannot read it): `tools` or `none: launcher without memory capability`; the project is resolved at each memory call.
- **Completion**: rows 44 to 54 (and the launch-message line: present with the capability, absent without, no memory content) with simulated sessions (the ST-38a tests that assert the watched list or the `SimLauncher` capability set are updated for the new row) (real session records, tokens, `SimLauncher` with and without the capability): one session binds to its project and cannot read or write the other; a wrong token is refused by ST-38a; a repository of no project launches with `memory: none`; the attestation carries the session copy's head and fingerprints whatever the tool server's current directory.
- **Effort**: M (70).

### T-10 : A "seen" action on alerts (Quentin, 2026-12-06)
- **Zone**: Core / Full (record, `unseen`, `ops::seen`) and Supporting (wiring). **Refs**: RG-ST42-3.6, 2.6; INV-ST42-10; rows 62 to 65. Done first in PR 3 because T-8 shows it.
- **Dependencies**: T-4, T-6.
- **Deliverable**: `record.rs` category `alert-seen`, `Out::seen`, `Ev::Seen`, `Pile.seen`; `fresh::unseen`; `Pile::knowledge_alert` and `Pile::edge_alert` (one place for the alert, used by `summary`, the reconcile count and `seen`); `ops::seen`; `Summary.alert_seen`; wiring `arbitre.memory.seen` (`pilot_only`), row field `alert_seen`; `memory_no_alert` in `CONTRIBUTING.md`.
- **Completion**: rows 62 to 65 (rule-level, store-level and through the binary); a new withdrawal counts again; the knowledge, its trace and its `alerted` match unchanged.
- **Effort**: S (40).

### T-8 : Cross-surface end to end
- **Zone**: Supporting. **Refs**: US-1 to US-4 nominal paths; rows 1, 4, 17, 24, 29, 32, 44.
- **Dependencies**: T-6, T-7.
- **Deliverable**: one test through the real binary on a real temporary repository: pilot declares a project (in-process `UiUser`), three simulated launched sessions write `debt`, the pilot accepts the question, two sessions state opposite versions, the pilot keeps one, a file changes, a sibling reads `to_recheck` and confirms, a session corrects a convention of the pilot and the alert shows.
- **Completion**: the whole flow passes; the open-question stack equals the derived contradictions at the end; row 20 by **two real processes** asserting opposite statements then `reconcile`; the alert is marked seen and N falls.
- **Effort**: M (50).

### T-9 : Measure, docs, plan bookkeeping
- **Zone**: Generic. **Refs**: all; AC-35.6 to 35.9, AC-26.6.
- **Dependencies**: T-8.
- **Deliverable**: extend `crates/cli/tests/memory_cost.rs` (an `#[ignore]` run with a reason and story id): assertion, search page with freshness, a write that adds a single-valued constraint over 1,000 pieces; numbers and verdict on the projection threshold in `docs/decisions/ST-42-memory-vocabulary.md` (shape, formats declared, alerts, race handling, ceilings); error ids and glossary in `CONTRIBUTING.md`; frame ST-42 fiche amended (row 12, names `kind_of`, `Capability::Memory`); zones file; README line.
- **Completion**: numbers recorded with machine and date; threshold restated; docs link-check of the CI passes.
- **Effort**: S (40).

## Order

```
T-1 ──→ T-2 ──┐
T-3 ──────────┼─→ T-4 ─→ T-5 ─→ T-6 ──┐
              │            └──→ T-7 ──┼─→ T-8 ─→ T-9
PR 1 = T-1..T-3   PR 2 = T-4..T-6   PR 3 = T-7..T-9
```
(T-3 parallel to T-1 and T-2; T-4 needs all three; T-7 needs T-5 and can run beside T-6.)

## Invariants and properties by task

| Invariant/Property | Tasks | Verification |
|---|---|---|
| INV-ST42-1 versions | T-1, T-6 | literal versions, frozen refusals, rows 12, 13, 15 |
| INV-ST42-2 derived states | T-1, T-3, T-5 | no stored state; rows 4, 29 to 35 |
| INV-ST42-3 pure contradictions | T-2 | proptest permutation, rows 17 to 19, 21 |
| INV-ST42-4 one question per key, no copy | T-2, T-4 | rows 1, 6, 9; stored record inspected for statements |
| INV-ST42-5 answers through memory | T-4, T-6 | row 27, `use_memory_answer` |
| INV-ST42-6 trusted authors | T-3, T-5 | rows 3, 43, 50, 51 |
| INV-ST42-7 binding | T-7 | rows 44 to 46, 49, 52 |
| INV-ST42-8 freshness by content | T-3, T-5 | rows 29 to 31, real git contract |
| INV-ST42-9 pilot only | T-6 | help, tool list, refusal, `UiUser` acceptance (rows 16, 29-style) |
| INV-ST42-10 alert | T-3, T-5 | rows 38, 39 |
| PROP-ST42-1 promotion | T-2, T-4 | proptest with simulated launched sessions |
| PROP-ST42-2 questions equal contradictions | T-4 | proptest over write sequences; two-process test |
| PROP-ST42-3 freshness | T-3, T-5 | `SimRepo` property plus real repository |
| PROP-ST42-4 confirm, correct, alert | T-4, T-5 | rows 32, 37, 38, 42 |
| PROP-ST42-5 permutation | T-2 | proptest |

## Frame collisions

| File | Other stories | Rule |
|---|---|---|
| `crates/cli/src/wiring/arbitre.rs` | ST-A1, ST-36, ST-41 | one `#[path]` line and `descriptors`/`execute` arms for the new child file |
| `crates/cli/src/wiring/arbitre_memory.rs` | ST-41 | edits to `identity`, `evidence`, `summary_row`, `project_of` only |
| `crates/cli/src/wiring/agents_session.rs` | ST-38a, ST-39 | the `proven` accessor and the launch result field only |
| `crates/cli/src/wiring/arbitre_pilot.rs` | ST-36, ST-44 | one guard in `choose`, `done` and `reopen` |
| `crates/agents/src/{launcher,session}.rs` | ST-38b, ST-39 | one enum variant and one table row |
| `crates/core/src/lib.rs`, `crates/sqlite/src/lib.rs` | ST-35, ST-36 | not touched |
| CI crate-edge script | ST-A1 CI-1 | not touched (no new crate) |
