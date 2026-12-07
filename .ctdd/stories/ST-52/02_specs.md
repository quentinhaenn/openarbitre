# Functional specifications: ST-52, C-TDD progress and task status

Sources: `01_story.md`; code read at `368db29`: `crates/agents/src/chantier.rs` (`Chantier`, `State`, `decide`, `reopen`), `crates/cli/src/wiring/agents_chantier.rs` (`show_of`, `list_chantiers`, `DECIDE`), `crates/cli/src/serve/routes.rs` (`pilot_route`), the React app `crates/web/ui/src` (`greyed.ts`, `Project.tsx`, `App.tsx`). Written in English. Phase 2 applied by hand (`specificateur` method).

## Glossary
| Term | Definition |
|---|---|
| story | a unit of work followed through steps: a work item of the store (`agents/chantier/<name>`, source `store`) or a `.ctdd/stories/<ID>/state.json` (source `repo`). |
| step | one phase: `name` and `state` in `closed`, `in_progress`, `to_validate`, `validated`. |
| task | an entry of the `tasks` map of a `state.json`: `{status: todo|in_progress|done|blocked, note, at}`, key `T-<n>`, optional `pr` (whole number, the pull request it lands in). |
| waiting for plan review | the step named `plan` is `to_validate`. |
| data dir | `<data>`, where work copies live at `<data>/worktrees/<work item>/<session>/`. |

## RG-ST52-1: One reader, two sources `@Invariant`
`agents.progress.list` (open read, new, add-only) -> `{stories: [row]}`; input: `repo` (list of repository paths, optional).

Row: `{story, source, current, review, steps: [{name, state}], tasks: [{id, status, note, at, pr}], done, total, blocked, decision, unreadable}`.
- **Store source**: one row per work item record that decodes (`Chantier::decode`): `steps` = its phases in order with their stored state; `current` = the current phase or empty; `decision` = the open decision item id (as `agents.chantier.show` gives it). Tasks come from RG-ST52-2. A record that does not decode gives a row `{story, unreadable: true}` and no steps.
- **Repo source**: for each `repo` given, every `<repo>/.ctdd/stories/*/state.json`: `story` = the directory name; `steps` per RG-ST52-3; tasks from the same file.
- **Merge**: a repo row whose story name equals a store row's, compared lowercase, is dropped (the store wins: phases live in the store, never in the branch, PL-16). Rows are sorted by `story`.
- **Errors**: a missing `repo` directory or `.ctdd/stories` gives no rows; an unreadable or malformed `state.json` gives `{story, unreadable: true}`. Never a refusal.
- Nothing written. Never calls the forge.

## RG-ST52-2: Where the tasks of a store story are read `@Invariant`
- Directory `<data>/worktrees/<work item>/*/` (the work item's copies); in each, `.ctdd/stories/<dir>/state.json` where `<dir>` lowercase = the work item name, else the only story directory if there is exactly one, else none.
- Several copies: the file with the latest modification time. None found: `tasks: []`, `done 0`, `total 0`.
- `done` counts tasks `done`, `total` all tasks, `blocked` those `blocked`. A task with an unknown status counts in `total` only and reports status `todo`.
- Tasks sort by the number in the id (`T-2` before `T-10`); an id that is not `T-<n>` sorts last, by text.

## RG-ST52-3: Steps of a repo story `@Invariant`
`phases` keys are `<n>_<name>` (`1_story`, `5_da`). `name` = the key without its numeric prefix; order = the number.
- `status: "done"` -> `validated`; `"to_validate"` -> `to_validate`; `"in_progress"` -> `in_progress`; the key equal to `current_phase`, if not done -> `in_progress`; anything else -> `closed`.
- `current` = the first step not `validated`, empty when all are.
- `review` = `plan` when the step named `plan` (key `4_plan`) is `to_validate`, else empty (same for both sources).

## RG-ST52-4: Waiting for plan review `@Invariant`
A story is waiting for plan review when `review = plan`. The row carries its planned tasks; `pr` groups them (a task without `pr` goes to group 1). Store source only: the pilot answers with existing actions (RG-ST52-5).

## RG-ST52-5: Approve and request changes, existing actions only
- **Approve** = `agents.chantier.decide {chantier, option: "validate"}` (pilot only, `POST /api/pilot/...`). The phase becomes `validated`, the next one starts (ST-39 RG-ST39-1.x). No presence window, no go, no new action.
- **Request changes** = `agents.chantier.decide {chantier, option: "resume"}`: the plan step returns to `in_progress`, later steps stay closed, a `resumed` history entry is written. `back-<phase>` is the other answer, to an earlier step; the screen offers none by default (A-4).
- **The note**: `decide` takes `chantier` and `option` only, and a `ph-` decision item refuses `choose`. **No existing field carries a note**: gap, see arbitrations A-3. Until answered, "Request changes" sends `resume` without a note, and the screen says so.
- The screen offers both buttons only when the row's `source` is `store`, `review = plan` and `decision` is not empty. A refusal (`phase_transition_refused`, e.g. someone answered first) shows its message and re-reads.

## Cases
| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | store record, phases story validated, plan to_validate | row source store, review `plan`, current `plan` | 1, 4 |
| 2 | state.json `tasks` T-1 done, T-2 todo, T-10 blocked | order T-1, T-2, T-10; done 1, total 3, blocked 1 | 2 |
| 3 | no `tasks` key | tasks `[]`, no `unreadable` | 2 |
| 4 | state.json is not JSON | row `{story, unreadable: true}`, other rows present | 1 |
| 5 | `ST-39` in repo and `st-39` in store | one row, source store | 1 |
| 6 | store copy with two state.json, one story dir | the later mtime wins | 2 |
| 7 | repo `4_plan` status `to_validate` | step `to_validate`, review `plan` | 3, 4 |
| 8 | `5_da` pending, `current_phase` `5_da` | `in_progress` | 3 |
| 9 | task status `"weird"` | status `todo`, counted in total | 2 |
| 10 | `decide validate` on a plan to_validate | plan `validated`, next `in_progress`; the next `list` shows it | 5 |
| 11 | `decide resume` on a plan to_validate | plan `in_progress`, review empty | 5 |
| 12 | `decide validate` when no step waits | refusal `phase_transition_refused`, message shown | 5 |
| 13 | repo story waiting for plan review | review shown, no buttons | 5 |
| 14 | `repo` path does not exist | no rows from it, no refusal | 1 |
| 15 | work item with no record (before ST-39) | no store row; a row only if a repo `state.json` matches | 1 |
