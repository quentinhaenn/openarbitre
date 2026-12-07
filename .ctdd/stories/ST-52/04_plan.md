# Implementation plan: ST-52, C-TDD progress and task status

Phase 4 applied by hand (`planner` method). Eligible for the light cycle (`docs/decisions/light-cycle.md`: size M, zone Std, no contract, authorization, presence or executor change): phases 1 to 4 are written here at the pilot's request; implementation may run in one session.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST52-1 to 5, cases 1 to 15), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 2 (M, medium, 2.5 h).
- **`crates/agents/` is not touched.** If a task finds it must be (for example the note, A-3), stop and open a separate story.
- Mutation testing is suspended this sprint (`AGENTS.md`): no task runs it. Each behaviour has one test tried against one wrong variant; the PR body lists them (task status in `state.json`).
- Two PRs, each green on its own (`scripts/ci.sh`): the server read, then the interface. PR 2 starts from PR 1 merged (the screen needs the action).

## PR 2: the interface (T-5 to T-7, amended with the frame gaps)

| Task | Content | Files | AC |
|---|---|---|---|
| T-5 | Server add-only fields `kind`, `title`, `repo`, `plan` (RG-ST52-6) with tests; `progress.ts` pure rules (RG-ST52-7, RG-ST52-8) with tests, each tried against one wrong variant | `wiring/agents_progress.rs`, `agents_progress_tests.rs`, `progress.ts`, `progress.test.ts`, `AGENTS.md` | 4.1 to 4.5 |
| T-6 | `Progress.tsx`: Progress page (strip, table, plan review with buttons), `store.decide`, route and menu real | `screens/Progress.tsx`, `store.tsx`, `App.tsx`, `greyed.ts` | 3.x, 4.1 to 4.5 |
| T-7 | Project home: stories section and plan review entry in Needs you; real check on this repository; rebuilt `crates/web/dist` | `screens/Project.tsx`, `crates/web/dist/` | 4.4, 4.6, 4.7 |

## PR 1: the reader (server)

| Task | Content | Files | Min |
|---|---|---|---|
| T-1 | Pure `read_state(text)`: steps from `phases` (RG-3, recorded statuses, any `current_phase` type, no `phases` = unreadable), tasks sorted, unknown status, no `tasks`, not JSON, note cut; unit tests on cases 2, 3, 4, 7, 8, 9, 16, 17, 18, 20 (one commit with T-2: the module is dead code until registered, `-D warnings`) | `wiring/agents_progress.rs` | 35 |
| T-2 | Readers and merge: `repo` input checks (absolute, no `..`, 20 max: `input_invalid`), store records (`Chantier::decode`, `end`, `decision`, `waiting`), copies' `state.json` (name match only, mtime rule), repo directories (200 max, `symlink_metadata` regular files, 1 MiB), store wins, unreadable rows; descriptor and registration; tests on cases 1, 5, 6, 14, 15, 18 (symlink), 19, 22, 23; the cap and the symlink test each tried against the code without the check | `wiring/agents_progress.rs`, `wiring/agents.rs` | 45 |
| T-3 | Two tests files. (a) `crates/cli/tests/agents_progress.rs`, through the binary: `list` over a planted store and temp repos, `waiting` `plan`, merge, unreadable (the open read has a binary surface). (b) `wiring/agents_progress_tests.rs`, in-process like `agents_chantier_tests.rs` (pilot-only actions have no binary surface): `decide validate` then `list`, `decide resume`, refusal when nothing waits (cases 10, 11, 12). The window rule (case 21) is `gate::go`, already tested in `serve/tests_go.rs`: not re-tested here, the UI test (T-5) covers the message | `crates/cli/tests/agents_progress.rs`, `wiring/agents_progress_tests.rs` | 30 |
| T-4 | `AGENTS.md`: optional `pr` on a task, `to_validate` for a step awaiting the pilot, work item named after the story id lowercased | `AGENTS.md` | 5 |

**Amended 2026-12-07 (A-7, decided by Quentin; `skipped` step state):** T-1 also maps `skipped` to its own step state with a `reason` (case 24); T-2 also reads `<repo>/.claude/worktrees/*` with the latest-mtime rule and the one cap of 200 directories (cases 25 to 27: newer worktree wins, symlinked worktree file or root refused, cap counts worktrees); T-2 also exposes `agents_progress::rows(view, data, repos)` (`pub(super)`) for in-process callers (ST-63). `crates/cli/Cargo.toml` gains the `[[test]]` entry of `tests/agents_progress.rs` (`test-actions`); the action's `repo` list is required but may be empty (the catalog refuses optional lists).

## PR 2: the interface

| Task | Content | Files | Min |
|---|---|---|---|
| T-5 | `progress.ts`: rows from the action output, `counts` (done of total, blocked), `groupByPr`, `canAnswer` (source store, `waiting` plan, decision present), `answerError` (`presence_required` -> window message); Vitest on case 13, 21 (message), counts and grouping | `ui/src/progress.ts`, `progress.test.ts` | 25 |
| T-6 | `Progress.tsx` (stories with finished ones collapsed, step chips, tasks with status, plan review panel, Approve and Request changes through `pilot('agents.chantier.decide', {input: {chantier, option}})`, disabled with a message while the presence window is closed, refusal shown); section on `Project.tsx` filtered by the project's repos; `App.tsx` real when the catalogue has `agents.progress.list`; `greyed.ts` entry reduced to the stubs left (effort, kind of code), `overview` story text drops ST-52 | `screens/Progress.tsx`, `Project.tsx`, `App.tsx`, `greyed.ts` | 35 |
| T-7 | Rebuild `crates/web/dist` and commit it (CI is red until the dist matches the sources: T-6 and T-7 are one commit); `greyed.test.ts` adjusted; check the page against frames 06 and 09 by hand | `crates/web/dist/`, `ui/src/greyed.test.ts` | 15 |

Total 190 min.

## Order and risks
- T-1 to T-4 sequential (same file); T-5 can start from the output schema of RG-ST52-1 while PR 1 is in review, but PR 2 merges after it.
- Risk: a copy's `state.json` missing or large: tests use fixtures in a temp dir; a missing file is never an error.
- Risk: the pilot route needs the presence window (`gate.rs` `window`): Approve is disabled with a message while it is closed; a test run through the real route is not needed (existing gate tests).
- Risk: a finished story of this repository (25 stories, all steps done) clutters the page: the screen groups stories with `current` empty and no tasks left under a collapsed "finished" line (T-6).
- Risk: `decide validate` asked directly for a repo-only story: no record, the existing refusal (`chantier_unknown`) is shown; the buttons are absent (case 13).

## PR 3: the note (T-8 to T-10), full cycle

Phases 1 to 4 for this slice are this addendum (specs RG-ST52-9, 10, cases 33 to 44; archi decisions 14 to 18). Mutation testing stays suspended: each behaviour has one test tried against one wrong variant, listed in the PR body. `crates/agents` is touched on purpose (see archi): only `chantier.rs`.

| Task | Content | Files | Min |
|---|---|---|---|
| T-8 | Rules: `Entry.note`, codec (key only when non-empty, optional on decode, non-string refused), `decide_with` (clean, cap 500, resume only), `submitter`; tests of cases 35 to 38, 41 and `submitter`; each tried against one wrong variant | `crates/agents/src/chantier.rs`, `crates/agents/tests/chantier.rs` | 30 |
| T-9 | Wiring: descriptor (`note`, `push`, `show` history `note`), `decide` under the lock with the push in the same batch (`write_step_with`), `new_push` `pub(super)`; contract line; tests of cases 33, 34, 39, 40, 42, 43 | `wiring/agents_chantier.rs`, `agents_wake.rs`, `agents_wake_tests.rs`, `CONTRIBUTING.md` | 40 |
| T-10 | Screen: `NOTE_MAX`, `decideInput`, `noteLine` with tests (case 44); textarea on Request changes; `store.decide` takes the note and shows `noteLine`; "not sent" wording removed; rebuilt `crates/web/dist` | `progress.ts`, `progress.test.ts`, `store.tsx`, `screens/Progress.tsx`, `crates/web/dist/` | 25 |

| T-11 | A-9 decided: recipient = the project's orchestrator, else the submitter. `project` input and `sent_to` output; `of_project`; screen derives the project (`projectOf`), says where the note goes, sends `project`; contract line; tests of cases 45 to 48; dist rebuilt | `wiring/agents_chantier.rs`, `agents_orchestrator.rs`, `agents_wake_tests.rs`, `progress.ts`, `progress.test.ts`, `store.tsx`, `screens/Progress.tsx`, `CONTRIBUTING.md`, `crates/web/dist/` | 40 |

Order: T-8, T-9, T-10, T-11 sequential (each needs the previous output). Risks: `agents_wake.rs`, `agents_chantier.rs` may also be edited by other sessions (ST-70, ST-61): the diff here is small; whoever merges second rebases.
