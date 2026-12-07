# Implementation plan: ST-52, C-TDD progress and task status

Phase 4 applied by hand (`planner` method). Eligible for the light cycle (`docs/decisions/light-cycle.md`: size M, zone Std, no contract, authorization, presence or executor change): phases 1 to 4 are written here at the pilot's request; implementation may run in one session.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST52-1 to 5, cases 1 to 15), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 2 (M, medium, 2.5 h).
- **`crates/agents/` is not touched.** If a task finds it must be (for example the note, A-3), stop and open a separate story.
- Mutation testing is suspended this sprint (`AGENTS.md`): no task runs it. Each behaviour has one test tried against one wrong variant; the PR body lists them (task status in `state.json`).
- Two PRs, each green on its own (`scripts/ci.sh`): the server read, then the interface. PR 2 starts from PR 1 merged (the screen needs the action).

## PR 1: the reader (server)

| Task | Content | Files | Min |
|---|---|---|---|
| T-1 | Pure `read_state(text)`: steps from `phases` (RG-3), tasks sorted, counts, unknown status, no `tasks`, not JSON; unit tests on cases 2, 3, 4, 7, 8, 9 | `wiring/agents_progress.rs` | 30 |
| T-2 | Readers and merge: store records (`Chantier::decode`), copies' `state.json` (mtime rule), repo directories, store wins, unreadable rows; descriptor and registration; tests on cases 1, 5, 6, 14, 15 | `wiring/agents_progress.rs`, `wiring/agents.rs` | 35 |
| T-3 | End to end through the binary: open a work item, hand over `plan`, `list` shows review `plan`, `decide validate` through the pilot route (no presence window) then `list`, `decide resume`, refusal when nothing waits (cases 10, 11, 12) | `crates/cli/tests/agents_progress.rs` | 20 |
| T-4 | `AGENTS.md`: optional `pr` on a task, `to_validate` for a step awaiting the pilot | `AGENTS.md` | 5 |

## PR 2: the interface

| Task | Content | Files | Min |
|---|---|---|---|
| T-5 | `progress.ts`: rows from the action output, `groupByPr`, `canAnswer` (source store, review plan, decision present); Vitest on case 13 and grouping | `ui/src/progress.ts`, `progress.test.ts` | 20 |
| T-6 | `Progress.tsx` (stories, step chips, tasks with status, plan review panel, Approve and Request changes through `pilot('agents.chantier.decide', ...)`, refusal shown); section on `Project.tsx` filtered by the project's repos; `App.tsx` real when the catalogue has `agents.progress.list`; `greyed.ts` entry reduced to the stubs left (effort, kind of code), `overview` story text drops ST-52 | `screens/Progress.tsx`, `Project.tsx`, `App.tsx`, `greyed.ts` | 35 |
| T-7 | Rebuild `crates/web/dist` and commit it; `greyed.test.ts` adjusted; check the page against frames 06 and 09 by hand | `crates/web/dist/`, `ui/src/greyed.test.ts` | 15 |

Total 160 min (about 2.7 h of raw typing, 2.5 h with the estimate's slack).

## Order and risks
- T-1 to T-4 sequential (same file); T-5 can start from the output schema of RG-ST52-1 while PR 1 is in review, but PR 2 merges after it.
- Risk: a copy's `state.json` missing or large: tests use fixtures in a temp dir; a missing file is never an error.
- Risk: `decide validate` asked directly for a repo-only story: no record, the existing refusal (`chantier_unknown`) is shown; the buttons are absent (case 13).
