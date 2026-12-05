# Implementation Plan — ST-06: The sorted stack, the score, one gesture at a time

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md`, `03_archi.md` (this story); cadre `04_plan.md` v4.1 § ST-06, § "Règles partagées", § Collisions, § "Protocole d'intégration".
- Date: 2026-12-05 · Status: v2 (folds DA F-1 to F-8, `05_da_review.md`; v1 in `history/04_plan_v1.md`) · Branch `st-06/story`.
- Cadre budget: size L, arbitration medium (default weights: Q1), duration 419 min. This plan: 430 min (+3 %), see Tasks.
- Lane P. Dependencies: ST-A1 PR 1 and ST-05, both merged on `main` (`f1d0816`). Nothing else gates it. Lane U (ST-36, the stack view in the PWA) and lane A (ST-33 on the stack of J0) consume it.

## Technical context
- **Codebase**: `arbitre-plan` (ST-05: `lib.rs` 564 lines, `item.rs` 329), `arbitre-core` consumed only (`playable`, `unblocks`, `ModuleStore`), CLI derived from the catalogue (no wiring file), `arbitre-sqlite` unchanged.
- **Stack**: Rust 2024, `no_std` + alloc for `arbitre-plan`, whole-number arithmetic, no new dependency.
- **Patterns**: catalogue as the single source of the surfaces; pure functions on values, one `Pile::load` per call, one atomic `apply_items` per write; `ActionError` with snake_case ids; test-pinned time with `ARBITRE_TEST_NOW`.

## Decisions taken by this plan (within the specs' latitude)
- **P-1**: two PRs, cut where the user value cuts: **PR 1 = US-1, US-2, US-3** (stack, score, weights, insertion, move, apply: "J0 stack") and **PR 2 = US-4, US-5** (`plan now`, pinned question, announcement, measurement). PR 2 starts from `main` once PR 1 is merged; if PR 1 waits, PR 2 is stacked on it (skill `pr-empilee`: retarget before merging).
- **P-2**: the skeleton (phase 6) is task T-1 of PR 1 and covers both PRs' signatures and red tests; the red tests of PR 2 are `#[cfg]`-free but live in `crates/plan/tests/current.rs`, which PR 1 does not run (a separate test target, so PR 1 stays green).
- **P-3**: no mutation run anywhere (suspended for the sprint). Each task's proof that a test can fail is the "wrong case tried" (AGENTS.md): break one condition, watch the test fail, say so in the PR body. The three new pure files are listed in `state.json` as the catch-up target.
- **P-4**: default weights by the recommendation of Q1 (urgency 30, priority 30, unblocks 20, short 10, fits 10); one constant in `score.rs`, changed in one line if Quentin chooses otherwise. Pinned question by Q2 (b), the first open question in stack order (arbitrated); one function in `current.rs`.
- **P-5**: the performance gate is a deterministic test (number of store reads independent of the stack size) plus a one-off local measurement on 1,000 items recorded in the PR 2 body; no wall-clock assertion in CI (flaky). Threshold stated in the specs (500 ms): exceeding it opens a follow-up ticket, it does not fail ST-06.
- **P-6**: a surface reading nothing but rank keys is unchanged: `ports.rs.bak` and other debt in `core` are not touched.

## Decisions folding the DA review (v2)
- **P-7 (F-1)**: a call with a session identity (`Context.caller` set) prints the view but neither consumes the announcement nor writes `shown`. T-8 adds the CLI row (specs US-5 #15) with `ARBITRE_SESSION` set.
- **P-8 (F-2)**: `plan.reopen` re-inserts the item by the insertion rule (old rank dropped by overwriting it in the same apply). Row US-3 #15 rewritten; T-4 tests it against a current gesture, T-5 wires it in the `reopen` path of `set_status`.
- **P-9 (F-3)**: control characters of titles become spaces inside `announcement`; `hint` holds the id prefix only (specs US-5 #16). The wider hole (the generic renderer prints strings verbatim, so `items.title` has it too) is not fixed here: it is lane F's renderer, noted in the PR 2 body and offered as a follow-up.
- **P-10 (F-4)**: a key over 64 characters triggers a re-spread in the same apply (specs US-3 #16); the `ponytail:` ceiling comment is dropped, T-2 tests the trigger.
- **P-11 (F-5, F-7)**: `planned` is always `not planned` in ST-06 (stated in the specs and the PR); unknown-status marking waits for ST-34 (stated in the specs).
- **P-12 (F-6)**: specs say second transaction for `add`; UX-8 amended.
- **P-13 (F-8)**: reason `left your stack` added to `announce` (specs US-5 #17).

## Pre-plan analysis

### Over-engineering detected
- **A stored "current gesture" or "pinned question"**: not stored, derived (the cadre already says so); only `shown` per device is stored for the announcement.
- **A fractional-index crate**: skipped (A-2), ~40 lines.
- **A separate rebalancing job**: skipped; the re-spread runs inside the apply that needs it (P-10).
- **A daily-capacity setting** to give `fits` a value before the agenda module exists: skipped (N-16 says 0, "capacity unknown").
- **A compact table renderer** (UX option B): skipped, generic renderer kept.
- **`Weights` as a trait or a settings framework**: one struct, one record.

### Under-engineering detected
- **`plan list` today is creation order and writes nothing**: it gains an ordering and a first-sight write; its ST-05 tests assert creation order and must be updated in the same PR (not silently deleted): listed in T-5.
- **ST-05 handlers `done`, `delete`, `edit` know nothing about the view record**: one helper added to each (A-7), covered by matrix row US-5/5.
- **`unblocks` is O(n + e) per call and called for every item**: measured in T-10; a batch function would be a core amendment (lane F), not done here.
- **Generic conformance reads actions' `mutating`**: `plan.now` is declared mutating (A-5); verified in T-5 (conformance with the five new actions, unchanged files).

### Risks
| # | Risk | Probability | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | `unblocks` for 1,000 items too slow (O(n²)) | Medium | display over 500 ms | measure first (T-10); fallback = follow-up for a batch function in core, an item for lane F; not blocking |
| R-2 | Conformance objects to reads that write (A-4, A-5) | Low | `list`/`show` fail checks 3-5 | T-5 runs conformance first; fallback in the specs' Dependencies (first sight on mutating calls only; reads list unranked last) |
| R-3 | Replica merge test needs two simulated stores | Low | PROP-ST06-2 unwritable in `plan` tests | core `sim` provides `SimStore` and merge (ST-A1 criteria); else test at the log level in `crates/plan/tests` with two stores and `merge` |
| R-4 | Rank tie after merge breaks a move | Medium | wrong position | explicit rows (matrix US-1 #11), tie handling in `move_to` (RG-ST06-1.3), property test with forced equal keys |
| R-5 | Announcement semantics disputed (a pilot's move of another item announced) | Medium | noisy `now` | recorded as CONFLIT-ST06-2; one function `announce`, reversible; flagged in the PR |
| R-6 | `shown` clearing missed on one ST-05 path (`edit`) | Medium | false announcement after the pilot's own edit | T-8 test per handler; helper used by all four |
| R-7 | Q1/Q2 answered differently after code | Medium | two constants/functions to change | P-4: isolated; tests assert literal values written once in the test file for the chosen defaults |
| R-8 | `lib.rs` conflicts with another lane (ST-33 touches `modules.rs`, not `plan`) | Low | rebase | one owner of `crates/plan` (lane P), per cadre § Collisions |

## Tasks

**Convention.** T-1 (phase 6) lays down every type, signature and **all red tests** for both PRs; later tasks turn their tests green in their own files. "Green" = `scripts/ci.sh` (tests, wasm32 check, crate graph, lint); mutation is not run (P-3). Each task ends with its "wrong case tried" in the commit message.

### PR 1 — the stack and its score (US-1, US-2, US-3)

#### T-0: Gate and facts (10 min)
- **Zone**: —. **Dependencies**: human go on this plan.
- **Description**: branch `st-06/story` from `main`; check the foundation names the archi consumes (`playable`, `unblocks`, `ModuleStore::{items, edges, records, state}`, `Recipient::Pilot`, `Item.created`); check conformance accepts a read action that writes (R-2); confirm `Q1`/`Q2` status.
- **Deliverable**: a short note appended to `03_archi.md` § "Consumed" if a name differs; no code.
- **Completion**: names verified or archi note fixed; R-2 answered by running the conformance on a throwaway read action.

#### T-1: Skeleton: crate layout, signatures, red tests (50 min)
- **Zone**: Core / Full. **Réf**: all INV-ST06, PROP-ST06.
- **Description**: create `score.rs`, `stack.rs`, `current.rs`, `actions.rs` with types and `todo!`-free signatures returning the wrong answer, descriptors for the five actions, red tests for every row of the specs' matrices (literal expected values), `crates/plan/tests/current.rs` for PR 2, `zones.toml`.
- **Deliverable**: the tree of `03_archi.md`; red tests counted in `06_skeleton.md`.
- **Completion**: crate compiles on wasm32 and `no_std`; every matrix row has a named test; all new tests red for the right reason (value mismatch, not compile error).
- **Effort**: M.

#### T-2: Rank keys and stack order (35 min)
- **Zone**: Core / Full. **Réf**: RG-ST06-1.1, INV-ST06-1; R-4.
- **Dependencies**: T-1.
- **Description**: `between`, `spread`, `stack_order`, with ties on rank broken by id; keys never the minimal one.
- **Deliverable**: `stack.rs` (first half).
- **Completion**: property tests on random key sequences (strictly between; order total; 200 successive insertions at one end and at one point all succeed and stay strictly ordered), tie rows 11 and 14 of the US-1 matrix.
- **Effort**: S.

#### T-3: Score, weights, breakdown, proposed order (35 min)
- **Zone**: Core / Full. **Réf**: RG-ST06-2.1 to 2.4, INV-ST06-4, 5, 7, 14.
- **Dependencies**: T-1.
- **Description**: factors in thousandths, contributions by integer division, `Σ contribution = score`, `score_max`, default weights constant (P-4), weights decode with `bad_weight`, proposed order.
- **Deliverable**: `score.rs`.
- **Completion**: matrix US-2 rows 1 to 11 with the literal numbers of row 1 (score 34); property: sum of contributions equals score, score ≤ score_max, every factor in 0..=1000.
- **Effort**: S.

#### T-4: Insertion, first sight, move, apply (50 min)
- **Zone**: Core / Full. **Réf**: RG-ST06-1.3, 2.5, 3.1, 3.2, INV-ST06-2, 8, 9, 10.
- **Dependencies**: T-2, T-3.
- **Description**: `first_sight` (one by one, each seeing the previous, current gesture recomputed after each), `move_to` (position bounds, tie repair), `apply` (spread, `moved`).
- **Deliverable**: `stack.rs` (second half).
- **Completion**: matrix US-3 rows 1 to 9, 15, 16 and US-1 rows 1 to 5; idempotence property; "urgent never below the current, other never above it", reopen included (P-8); key-length re-spread (P-10).
- **Effort**: M.

#### T-5: Wiring of PR 1 (80 min)
- **Zone**: Core / Full (thin). **Réf**: RG-ST06-1.2, 2.2, 2.3, 2.5, 3.2, G.1, G.3, G.4.
- **Dependencies**: T-4.
- **Description**: `Extension.rank` (decode, `bad_rank`, write-all-fields rule); `Pile` loads edges and `settings`; `list` in stack order with `position`, `planned`, `--scores`, `--order proposed` (`moves`); `show` with `position`, `breakdown`, `score`, `score_max`; `plan.move`, `plan.apply`, `plan.weights.show`, `plan.weights.set`; first sight at the start of the reading actions and after `add`'s write; `revalidate` for `rank` and weights; update the ST-05 tests that assumed creation order; one CONTRIBUTING line for the new records.
- **Deliverable**: `lib.rs`, `item.rs`, `actions.rs`, `crates/cli/tests/plan.rs`, `crates/plan/tests/plan.rs`.
- **Completion**: US-1, US-2, US-3 matrices green through the CLI and the simulators; UX-1 (for list), 4 to 9, 11 verified; generic conformance and parity pass with no edit of a lane F file; `--order proposed` followed by `apply` gives exactly the preview.
- **Effort**: L.

#### T-6: Properties and PR 1 close (30 min)
- **Zone**: Core / Full. **Réf**: PROP-ST06-1, PROP-ST06-2, RG-ST06-1.4, 3.3.
- **Dependencies**: T-5.
- **Description**: property test on a simulated stream of item events with a varying clock and capacity (no rank changes outside insertion, move, apply); two-replica merge test (total order, no item lost, same order both sides); `07_review` notes, PR 1 body.
- **Completion**: both properties pass; each tried once with a wrong case (rank rewritten on a score change; tie left unseparated) and seen failing. **PR 1 opened as draft, marked ready when green.**
- **Effort**: M.

### PR 2 — one gesture at a time (US-4, US-5)

#### T-7: Current gesture, pinned question, announcement (35 min)
- **Zone**: Core / Full. **Réf**: RG-ST06-4.1, 4.2, 5.1, 5.2, 5.3, INV-ST06-11 to 13.
- **Dependencies**: PR 1 merged (or stacked), T-1.
- **Description**: `current`, `pinned_question`, `urgent_question`, `announce` with the reason order of the specs.
- **Deliverable**: `current.rs`.
- **Completion**: matrices US-4 and US-5 pure rows (US-4 1 to 7; US-5 1, 2, 3, 7, 8, 10, 12, 13, 14, 16, 17); literal announcement sentences asserted once; a title with a newline gives one line (P-9).
- **Effort**: S.

#### T-8: `plan now`, `shown` clearing (45 min)
- **Zone**: Core / Full (thin). **Réf**: RG-ST06-4.3, 5.3, G.1, UX-1 to 3, 10.
- **Dependencies**: T-7.
- **Description**: `plan.now` handler (first sight, current, question, urgent, waiting, hint, announcement, then write `shown`); the `shown`-clearing helper in `done`, `delete`, `edit`, `move`; `now`'s `hint` with the unique id prefix.
- **Deliverable**: `actions.rs`, `lib.rs`, CLI tests.
- **Completion**: matrix US-4 rows 5, 8; US-5 rows 5, 9, 11, 15 (session identity) through two CLI invocations (announcement once, second call silent); one test per clearing handler (R-6).
- **Effort**: M.

#### T-9: Properties of US-34 (30 min)
- **Zone**: Core / Full. **Réf**: PROP-ST06-3, INV-ST06-12, 13.
- **Dependencies**: T-8.
- **Description**: stream test with arrivals, urgent arrivals, edges, closures, moves, and a clock: the current gesture changes exactly when the specs say, each change announced once per device, and score-only variations (14:00 to 14:05) never; the view never has more than one `current` and one `question`.
- **Completion**: property passes; one wrong case tried (announcement skipped on a blocker; current moved by a score change) and seen failing.
- **Effort**: M.

#### T-10: Display cost, measurement, PR 2 close (30 min)
- **Zone**: Core / Full. **Réf**: RG-ST06-G.2, PROP-ST06-4, 1,000-item AC.
- **Dependencies**: T-8.
- **Description**: counting store test (reads constant for 10, 100, 1,000 items); a local run of `plan list` and `plan now` on 1,000 generated items through the SQLite adapter, times written in the PR 2 body next to the 500 ms threshold; if over, open the follow-up; `07_review` notes.
- **Completion**: count test green; measurement recorded (a number, not "fast"); **PR 2 as draft, ready when green**.
- **Effort**: S.

## Execution order

```
T-0 → T-1 → T-2 ┐
          └ T-3 ┴→ T-4 → T-5 → T-6 ──► PR 1
                                         │ merged (or stacked)
                              T-7 → T-8 → T-9 ┐
                                         └→ T-10 ┴──► PR 2
```
No implicit parallelism: T-2 and T-3 are independent but sequential here (one agent, one worktree). Total 430 min.

## Invariants and properties mapped to tasks

| Id | Task(s) | Verification |
|---|---|---|
| INV-ST06-1 | T-2, T-5 | key and order properties; matrix US-1 11, 14 |
| INV-ST06-2, 3 | T-4, T-5 | matrix US-1 1 to 8 through the CLI |
| INV-ST06-4, 5, 14 | T-3 | literal breakdown (score 34); sum property; weight refusals |
| INV-ST06-6 | T-5 | the same document renders and serialises; test compares human lines and JSON values |
| INV-ST06-7, 8 | T-3, T-4, T-5 | preview then apply equal |
| INV-ST06-9, 10 | T-4 | insertion rows; idempotence |
| INV-ST06-11 to 13 | T-7, T-8 | pure rows and CLI rows |
| PROP-ST06-1 | T-6 | simulated stream, clock, capacity |
| PROP-ST06-2 | T-6 | two replicas, merge |
| PROP-ST06-3 | T-9 | stream with announcements counted |
| PROP-ST06-4 | T-10 | counting store |

## Out of the plan
No mutation run; no agenda; no GUI; no change to `arbitre-core`, to lane F files, to `modules.rs`; no new dependency.

## Arbitrations (Quentin, 2026-12-05)

- **Q1: (a)** default weights: urgency 30, priority 30, unblocks 20, short 10, fits 10.
- **Q2: (b)** the pinned question is the first open question in stack order (the stack is already sorted by score and the pilot's manual order).
