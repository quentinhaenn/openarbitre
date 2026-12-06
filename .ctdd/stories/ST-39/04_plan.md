# Implementation plan: ST-39, End of work item (enforced cycle and cleanup) (v2)

v2 folds DA iteration 1 (`05_da_review.md`): F-1 (gate on every work item a gesture is tied to), F-2 (every transition under the lock), F-3 (a failed launch leaves no record), F-4 (final work items), F-5 (accord against hard refusals), F-6 (`show` never calls the forge), F-7 to F-9 as notes.

Phase 4 applied by hand: the `planner` skill returned instructions only; its format and rules were followed.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST39-*, INV-ST39-*, PROP-ST39-*), `03_archi.md` (decisions 1 to 7, store layout); frame `.ctdd/cadre/04_plan.md` v4.1 § ST-39 (L, arbitrage moyenne, 419 min) and v4.2 (lane A, 3.5 h of session, PL-16).
- **Start condition**: ST-42 merged. It is still changing `crates/agents/` and `crates/memory/`; this plan adds new files there and small edits to `agents_*` wiring files ST-42 PR 3 may also touch (`agents_session.rs`: launch binding). Rebase on `main` before T-1 and re-read `agents_session.rs`.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; catch-up covers `crates/agents/src/{chantier,resource}.rs`. Every test asserts literal values and boundaries; each is tried against one broken variant and the PR says so ("wrong case tried").
- Estimates are human-scale. Sum of tasks: 640 min against 419 in the frame (+53%: forge and Docker injection, the gate in `grant` and `take`, the real `is_ancestor`, the session `released` mark and the foundation guard were not in the frame's count). Divided as agents work (≥ 3), the lane-A budget of v4.2 (3.5 h) holds only if arbitration answers come early: A-1 to A-4 are the ones that change code.
- **Task status**: `state.json` holds the `tasks` map; the implementing agent updates it at the start and end of each task (`AGENTS.md`).
- Three PRs, each green by itself: **PR 1** (T-1 to T-4: pure rules, adapter, `is_ancestor`; nothing wired), **PR 2** (T-5, T-6: records, cycle actions, gates), **PR 3** (T-7 to T-9: kinds, end, end to end, docs).

## Technical context
- **Codebase**: `arbitre-agents` (new `chantier.rs`, `resource.rs`, `adapters/docker.rs`), `arbitre-sources` (`git.rs`), wiring (`agents_chantier.rs` new; small edits to `agents.rs`, `agents_session.rs`, `agents_pilot.rs`, `agents_exec.rs`, `arbitre_pilot.rs`, `modules.rs`).
- **Stack**: Rust 2024, `proptest`, `git` and `docker` as subprocesses with fixed argument vectors, `SimRepo`, `SimForge`, `SimLauncher`; **no new dependency, no new crate**.
- **Patterns**: pure rules plus thin wiring; canonical-JSON field codecs; one `apply_items` per write; launch lock; `pilot_only` actions; reserved item ids behind the foundation guard.

## Pre-plan analysis

### Over-engineering detected
- A record per phase, a phase table, or a generic workflow engine: not built; one record with the list in a field (decision 1).
- A cached size per copy, a background size worker: not built; computed on demand (`ponytail:`).
- Force removal of a dirty copy, a `Repo` amendment: not built (A-2).
- An automatic end from the refresh loop: not built (A-3).
- Docker images, volumes, caches as kinds: not built (Q2 of iteration 3); the `Kind` port is what makes them cheap later.
- Per-phase timing and cost (RG-32.4), dormancy (RG-28.7): not built.
- A deletion of the leftover local branch after squash: not built.
- A trait per rule family: only `Kind` (three real implementations plus a test one).

### Under-engineering detected
- `Git::is_ancestor` is a stub answering "not implemented yet": T-3, or no copy is ever recoverable.
- `Repo::tracked_clean` ignores untracked files and the port is frozen: a copy with untracked work looks clean. The safeguard is git's own refusal (`worktree remove` without force); T-8 proves it with real git. If that test fails, **stop and report**: the port would need an amendment.
- The deposit's `copy` is free text as well: T-6 gates on the verified depositor's work item, the copy marker and the declared name together (RG-ST39-2.1), not on one resolved name.
- The grant check reads the copy but not the cycle; a go given then invalidated would still run: T-6 repeats the gate at the take and withdraws merge goes when a phase unvalidates.
- ST-38a's crash leftover (record without tool reference, copy left): T-7 returns them.
- `Extension` does not carry `scope`: T-6 adds the field (read from the gesture record).

### Risks
| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| R-1 | `git worktree remove` does not refuse an untracked-only copy as assumed | Low | Unsaved work lost: blocking | real-git test first in T-8 (row 50); red means stop |
| R-2 | `docker compose -p <name> down` cannot resolve a project without its compose file | Medium | Project kept `unreadable` | local `#[ignore]` test on the Mac; fallback is the file path from `compose ls` `ConfigFiles` (decided at T-4 if the test shows it) |
| R-3 | Squash fixture: forge head sha not in the local object database | Medium | Copy `unreadable`/`not_proven` instead of recovered | `is_ancestor` failing = kept (safe); T-3 test with a head unknown locally; the pilot fetches |
| R-4 | ST-42 PR 3 edits `agents_session.rs` at the same time | Medium | Conflict | start after ST-42 merges; edits there are four lines |
| R-5 | `Agents::new` signature change breaks many tests | High | Noise | helper in the test fixtures (`Fx`) built once; done in T-5 first step |
| R-6 | Size walk too slow on a `target/` directory | Medium | `resources` takes seconds | on demand only; T-9 measures; `ponytail:` named |
| R-7 | Pilot actions have no screen yet (ST-36, interface stories) | Medium | Not usable by Quentin before the UI | actions testable as `UiUser`; the fiche for the interface lists them (T-9) |
| R-8 | ST-52 needs a field the store lacks | Low | Rework | the layout of `03_archi.md` was written for that reader; T-9 asks ST-52's plan owner to confirm before merge |

## Tasks

### T-1 : Phases, cycle, state machine, gate, end (pure)
- **Zone**: Core / Full. **Refs**: RG-ST39-1.1 to 1.10 (rules only), 2.2, 2.3; INV-ST39-2, 3, 4, 5; PROP-ST39-1, 3.
- **Dependencies**: none.
- **Deliverable**: `crates/agents/src/chantier.rs`: `Cycle` and `Phase` with `validate` (RG-ST39-1.2, refusal `phase_invalid` naming the field), `builtin()`, `Chantier::create`, `current`, `all_validated`, `launch_allowed`, `submit`, `validate`, `resume`, `reopen`, `amend`, `gate`, `ended`; typed refusals; `encode`/`decode` of the record fields (`Malformed` for unreadable); history entries; the final state (`end` set) refuses every transition with `chantier_ended` (RG-ST39-1.11). Pure `no_std`-friendly values only (no store, no clock: `now` is an argument).
- **Completion**: literal tests for matrix rows 1 to 4, 8 to 22, 24, 25, 28 to 29, 34, 36 to 38 at rule level; proptest: any sequence of `submit`, `validate`, `resume`, `reopen`, `amend` keeps the shape (RG-ST39-1.3: validated prefix, one current, later closed) and a history that only grows (PROP-ST39-1); boundaries: 12 and 13 phases, 8 and 9 roles, names of 32 and 33 characters, empty list.
- **Effort**: L (90).

### T-2 : Markers, verdicts, return planning, the `Kind` port (pure)
- **Zone**: Core / Full. **Refs**: RG-ST39-3.1 to 3.3, 4.1, 4.2, 4.3 (verdict only), 4.4, 4.7, 4.8; INV-ST39-8 to 13; PROP-ST39-2, 6, 7.
- **Dependencies**: none (parallel to T-1).
- **Deliverable**: `crates/agents/src/resource.rs`: `Kind`, `Resource`, `Verdict`, `Reason`, `chantier_of_path(data, path)` (pinned against `session::copy_path` by a test), `copy_verdict(CopyFacts)` as the truth table, `session_verdict`, `shared`, `space`, and `release_pass(kind, resources, ended)` that for each resource reads the verdict now and releases or keeps it, never stopping on a failure, returning `(released, kept)`.
- **Completion**: truth table of `copy_verdict` with literal inputs (clean/dirty × merged/open/unreadable × head equal/ancestor/other × gesture none/authorized/executing × session live/stopped): matrix rows 46 to 49, 51 to 54, 60; a fake kind with no verdict function yields `NoRule` and no change to `release_pass` (row 45, PROP-ST39-6); a verdict that changes between two calls is judged at the return (PROP-ST39-2); a failing `release` keeps that resource and the loop continues (row 58); a shared resource kept until every work item ended (row 65); `chantier_of_path` compares canonicalised paths (a `/private/var` path equals its `/var` form, row 77) and rejects `..`, a sibling prefix (`worktrees/ab` vs `worktrees/abc`), and a path outside `<data>/worktrees` (rows 30, 32).
- **Effort**: M (80).

### T-3 : Real `Git::is_ancestor`
- **Zone**: Supporting / Std. **Refs**: RG-ST39-4.1 (c); PROP-ST39-7.
- **Dependencies**: none.
- **Deliverable**: `crates/sources/src/git.rs`: `is_ancestor` = `git merge-base --is-ancestor <a> <b>` (exit 0 true, 1 false, any other failure `Failed`), fixed argument vector, hashes validated hexadecimal before any call (no option injection).
- **Completion**: real-git tests in `crates/sources/tests/git.rs`: ancestor, equal, descendant, unrelated, commit unknown locally (error, not false), a non-hex argument refused; a **squash fixture** (`git merge --squash` in a temp repo, then the review head from a recorded commit): the copy's head is not an ancestor of the squash commit, and equals the PR head when the test passes that sha: both outcomes asserted.
- **Effort**: S (30).

### T-4 : Docker port, adapter and simulator
- **Zone**: Generic / Gen. **Refs**: RG-ST39-3.2, 4.3; INV-ST39-11; matrix rows 44, 57, 58.
- **Dependencies**: none.
- **Deliverable**: `crates/agents/src/adapters/docker.rs`: port `Docker`, CLI adapter (`projects()` = `docker compose ls -a --format json`, `down(name)` = `docker compose -p <name> down`; name validated `[a-z0-9_-]+` first; a spawn error means unavailable), `Docker::with_bin` for tests, `SimDocker` (projects, injected failure, recorded `down` calls); `refusal.rs` new ids (`phase_role_refused`, `phase_not_validated`, `phase_invalid`, `phase_transition_refused`, `chantier_unknown`, `chantier_not_ended`, `review_set`, `use_chantier_decide`, `phase_cycle_invalid` as a problem id).
- **Completion**: tests with a fake `docker` script: the argument vector of `down` is exactly `["compose","-p","<name>","down"]` (no `-v`, no `--volumes`, no `--rmi`: asserted on the recorded argv); an invalid name is refused before any process; `ls` JSON parsed (names, empty list, garbage = error, not empty); missing binary = unavailable, never "no projects".
- **Effort**: S (30).

### T-5 : Records, cycle actions, decision items, foundation guard
- **Zone**: Core / Full. **Refs**: RG-ST39-1.1 to 1.10, 2.3 (review), 2.4; INV-ST39-1, 2, 5, 6, 15; matrix rows 1, 5 to 27 (store level), 40, 41.
- **Dependencies**: T-1, T-4.
- **Deliverable**: first step, `Agents::new(repo, forge)` plus `forge`/`docker` fields and the test-fixture helper (R-5); `crates/cli/src/wiring/agents_chantier.rs`: descriptors and handlers of `show`, `list`, `submit`, `decide`, `reopen`, `amend`, `cycle-set`, `review`, `abandon` (the record layout of `03_archi.md`); each write is one `apply_items` (record, decision item create or close, history); `submit` proves the caller with `caller()`; every read-modify-write of a chantier record runs under the launch lock (RG-ST39-1.11), `show` and `list` without it and without any forge call; the resolution cycle (repository, default, built-in); `arbitre_pilot.rs` `guard` refuses ids `ph-` and `cl-`; `modules.rs` one line.
- **Completion**: matrix rows (including 72, 76) at store level with `UiUser` for pilot actions and a proven `SimLauncher` session for `submit`; a session calling a pilot-only action gets `pilot_only` and the action is absent from its catalogue (row 17); `item.choose/done/reopen` on a `ph-` item refused (row 23); a failed batch leaves the previous phases (no half transition: fault injected on the store); decoding a hand-corrupted `phases` field gives a problem, not a panic; the output schema of `show` documented for ST-52 and pinned by a test on its field names.
- **Effort**: L (120).

### T-6 : Launch gate, merge gate, withdrawal
- **Zone**: Core / Full. **Refs**: RG-ST39-1.4, 1.9, 2.1, 2.2; INV-ST39-3, 4, 7; matrix rows 1 to 4, 25 to 27, 30 to 35.
- **Dependencies**: T-1, T-5.
- **Deliverable**: `agents_session.rs` `reserve`, under the existing lock and before the cap: create the chantier record if absent, then `launch_allowed(role)` (`phase_role_refused`, `chantier_ended` on a final one); `undo` deletes a chantier record this launch created when no session references it (row 71); `Extension` gains `scope`; `agents_pilot.rs` `grant` and `agents_exec.rs` `checks` call one helper `merge_gate(gesture)` (the set `tied(g)`: the verified depositor's work item from the gesture's `session` and `verified` fields, the copy marker via `chantier_of_path`, the declared name; every one with a record must be all validated; none, no gate; scope `merge` only); every transition that leaves `¬all_validated` clears `authorized` of the active, not-executing merge gestures of the work item in the same batch.
- **Completion**: rows 2, 3, 4, 25, 26, 71, 74 through `launch` with `SimLauncher` and a real store; rows 28 to 35, 69, 70 through `grant` and the take (a go authorised before `reopen` is cleared; a take that raced is refused by the take-time gate); two concurrent first launches (two threads on one lock) create one record (row 27); a gesture of scope `preprod` and one without record are not gated (rows 32, 33); the existing `grant` and `take` tests stay green unchanged.
- **Effort**: M (70).

### T-7 : Kinds over facts, `resources`, `end`, `settle`
- **Zone**: Core / Full (never return unsaved work, blocking). **Refs**: RG-ST39-2.3, 3.1 to 3.3, 4.1 to 4.8; INV-ST39-8 to 14; PROP-ST39-2, 4, 5; matrix rows 42 to 68.
- **Dependencies**: T-2, T-3, T-5, T-6.
- **Deliverable**: in `agents_chantier.rs`: the kinds `copy` (inventory = `worktree_list(repo)` under the work item's directory plus session copies; verdict from `Repo`, `Forge`, gestures via the `copy_in_use` predicate, sessions; release = `worktree_remove`, a git refusal becomes `Changes`), `session` (verdict from the state and `tool_ref`; conversation never purged by OpenArbitre, Claude Code retention applies (A-1); release removes `<data>/sessions/<id>` and sets `released`), `compose` (inventory from `Docker`, attribution by name against the work item's copy ids; release = `down`); actions `resources`, `end`, `settle`; the end question item `cl-<c>-<n>` with detail by `resources`; `freed` stored; `end` under the launch lock; the review state read from `Forge` with the head (`end` is the only reader of the forge and the only writer of `end` and `alert`), `ended_outside_cycle` and the alert; a final state closes the open decision item; `settle` applies the split of RG-ST39-4.4 (hard refusals `changes`, `go_running`, `unreadable`, `session_live`, `shared`; covered `not_proven`, `go_authorized`, `no_rule`); `end` and `settle` run under the lock.
- **Completion**: matrix rows 42 to 68, 73, 75, 78 against a real store, `SimRepo`, `SimForge`, `SimDocker`, `SimLauncher`; `end` twice leaves one question and returns nothing twice (row 61); forge failure keeps and says `unreadable` (rows 39, 60); `settle release` never removes a dirty copy or a copy with a running go (rows 53, 62); `settle keep` closes the item (row 64); the order of release is compose, copy, session (recorded calls); the end question's detail lists each kept resource with its reason.
- **Effort**: L (120).

### T-8 : End to end with real git, and the untracked guard
- **Zone**: Core / Full. **Refs**: RG-ST39-4.1, 4.4; INV-ST39-10, 11; matrix rows 46, 48, 50, 59, 63.
- **Dependencies**: T-7.
- **Deliverable**: `crates/cli/tests/agents_chantier.rs` end to end: a real repository, real worktrees made by `launch` with `SimLauncher`, real `Git`, `SimForge`: squash fixture with the branch deleted (row 46, N-9), an unpushed commit (rows 48, 63: removed on the accord and the branch survives with the commit), an untracked-only copy (row 50, R-1), a push between decision and return (row 59), two spawned processes calling `end` at once (one question, no double removal).
- **Completion**: all green; the untracked case leaves the copy intact; the PR body states the wrong cases tried (invert the ancestor test, drop the `authorized` check).
- **Effort**: M (60).

### T-9 : Documents and local checks
- **Zone**: Generic. **Refs**: all (documentation).
- **Dependencies**: T-8.
- **Deliverable**: `docs/decisions/ST-39-chantier.md` (the why: store shape, marker over declaration, no force, per-resource return, ST-52 contract); `CONTRIBUTING.md` (error ids, records `agents/chantier` and `agents/cycle`, actions, glossary entries `chantier`, `phase`, `marker`, `end question`); the list of pilot actions for the interface fiche (`.ctdd/stories/ST-45/` or the interface story, as ST-42 did); a local `#[ignore = "ST-39: local, needs Docker"]` test of `compose down` on the Mac (R-2) and a timing of `resources` on a real copy (R-6), results pasted in the PR; the frame fiche amended (RG-32.2 (b), `scope merge`, rule (e) for live sessions).
- **Completion**: `scripts/ci.sh` green; the PR body lists trade-offs and where to find them; ST-52's owner has confirmed the layout (R-8).
- **Effort**: S (40).

## Execution order

```
PR 1:  T-1 ──┐
       T-2 ──┤ (parallel, pure)      T-3 (parallel)      T-4 (parallel)
PR 2:  T-1, T-4 → T-5 → T-6
PR 3:  T-2, T-3, T-5, T-6 → T-7 → T-8 → T-9
```

## C-TDD invariants to verify after implementation

| Invariant / Property | Tasks | Verification |
|---|---|---|
| INV-ST39-1 | T-1, T-5, T-6 | a changed cycle file in a copy changes nothing (row 5); no function of `chantier.rs` takes a path |
| INV-ST39-2 | T-1 | proptest over transitions |
| INV-ST39-3 | T-1, T-6 | launch rows 2 to 4, 25 |
| INV-ST39-4 | T-1, T-6 | go and take rows 28 to 35 |
| INV-ST39-5 | T-1, T-5 | reopen, amend, history rows 15, 18, 20 to 22, 24 |
| INV-ST39-6 | T-5 | catalogue test: session gets `pilot_only` |
| INV-ST39-7 | T-2, T-6 | rows 30, 31, 69, 70, 77 |
| INV-ST39-8 | T-2, T-7 | rows 42, 43, 66 |
| INV-ST39-9 | T-2, T-7 | rows 45, 60, 75 |
| INV-ST39-10 | T-2, T-7, T-8 | rows 52, 53 |
| INV-ST39-11 | T-3, T-4, T-8 | rows 50, 57, 62; argv asserted |
| INV-ST39-12 | T-2, T-7 | rows 65, 78 |
| INV-ST39-13 | T-7 | row 66 |
| INV-ST39-14 | T-7 | row 67 |
| INV-ST39-15 | T-5 | row 23 |
| INV-ST39-16 | T-1, T-5, T-7 | rows 72, 74, 76 |
| PROP-ST39-1 | T-1 | proptest, simulator: store |
| PROP-ST39-2 | T-2, T-7, T-8 | row 59, facts changing between calls |
| PROP-ST39-3 | T-1, T-7 | rows 36 to 39, `SimForge` |
| PROP-ST39-4 | T-7 | rows 42, 43, 67 |
| PROP-ST39-5 | T-7, T-8 | row 61, two processes |
| PROP-ST39-6 | T-2 | fake kind |
| PROP-ST39-7 | T-2, T-3 | truth table and real git |
