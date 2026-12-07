# Functional specifications: ST-52, C-TDD progress and task status

Sources: `01_story.md`; code read at `368db29`: `crates/agents/src/chantier.rs` (`Chantier`, `State`, `decide`, `reopen`), `crates/cli/src/wiring/agents_chantier.rs` (`show_of`, `list_chantiers`, `DECIDE`), `crates/cli/src/serve/routes.rs` (`pilot_route`), the React app `crates/web/ui/src` (`greyed.ts`, `Project.tsx`, `App.tsx`). Written in English. Phase 2 applied by hand (`specificateur` method).

## Glossary
| Term | Definition |
|---|---|
| story | a unit of work followed through steps: a work item of the store (`agents/chantier/<name>`, source `store`) or a `.ctdd/stories/<ID>/state.json` (source `repo`). |
| step | one phase: `name` and `state` in `closed`, `in_progress`, `to_validate`, `validated`. |
| task | an entry of the `tasks` map of a `state.json`: `{status: todo|in_progress|done|blocked, note, at}`, key `T-<n>`, optional `pr` (whole number, the pull request it lands in). |
| waiting for plan review | the step named `plan` is `to_validate`; the row field is `waiting = plan`. |
| data dir | `<data>`, where work copies live at `<data>/worktrees/<work item>/<session>/`. |

## RG-ST52-1: One reader, two sources `@Invariant`
`agents.progress.list` (open read, new, add-only) -> `{stories: [row]}`; input: `repo` (list of repository paths, optional, at most 20, each absolute with no `..` component; a path that breaks this is a usage refusal `input_invalid`, not a silent skip).

Row: `{story, source, current, waiting, end, steps: [{name, state, reason}], tasks: [{id, status, note, at, pr}], decision, unreadable}`. `waiting` is `plan` or empty (not the main review locator `review` of `show`). `end` = the record's `end` (store source, else empty). No counts: the screen counts `tasks` (one place, AC-2.2).
- **Store source**: one row per work item record that decodes (`Chantier::decode`): `steps` = its phases in order with their stored state; `current` = the current phase or empty; `decision` = the open decision item id (as `agents.chantier.show` gives it). Tasks come from RG-ST52-2. A record that does not decode gives a row `{story, unreadable: true}` and no steps.
- **Repo source**: for each `repo` given, every `<repo>/.ctdd/stories/<dir>/state.json` and, alike, every `<repo>/.claude/worktrees/<w>/.ctdd/stories/<dir>/state.json` (A-7; a worktree that is a symlink is skipped; at most 200 worktrees). **One cap of 200 story directories per repo, worktrees counted in it, the checkout first**, each root in name order. When a story is in several places, the file with the latest modification time wins (an unreadable one loses to any readable one): `story` = the directory name; `steps` per RG-ST52-3; tasks from the same file. Only that one fixed leaf is ever opened: it must be a regular file (checked with `symlink_metadata`, a symlink at `.ctdd`, `stories`, `<dir>` or the file is skipped as unreadable), at most 1 MiB; `note` is cut at 200 characters. Output carries only the row fields, never raw file text.
- **Merge**: a repo row whose story name equals a store row's, compared lowercase, is dropped (the store wins: phases live in the store, never in the branch, PL-16). Convention this relies on: a work item is named after its story id lowercased (`st-52`); a work item named otherwise shows twice and its tasks are not found (stated in `AGENTS.md`, T-4). Rows are sorted by `story`, lowercase text.
- **Errors**: a missing `repo` directory or `.ctdd/stories` gives no rows; an unreadable or malformed `state.json` gives `{story, unreadable: true}`. Never a refusal.
- Nothing written. Never calls the forge.

## RG-ST52-2: Where the tasks of a store story are read `@Invariant`
- Directory `<data>/worktrees/<work item>/*/` (the work item's copies; the work item name is a stored `valid_name` key, never caller input); in each, `.ctdd/stories/<dir>/state.json` where `<dir>` lowercase = the work item name; else none (a copy holds every story of the repository, so "the only directory" never holds). Same file checks as RG-ST52-1 (regular file, 1 MiB).
- Several copies: the file with the latest modification time. None found: `tasks: []`.
- A task with an unknown status reports status `todo`.
- Tasks sort by the number in the id (`T-2` before `T-10`); an id that is not `T-<n>` sorts last, by text.

## RG-ST52-3: Steps of a repo story `@Invariant`
`phases` keys are `<n>_<name>` (`1_story`, `5_da`; recorded variants exist: `7_impl`, `8_review_done_awaiting_pr`). `name` = the key without its numeric prefix, shown as written (no attempt to clean a suffix); order = the number, then the key. A key without a numeric prefix is skipped. A file with no `phases` object is `unreadable`; `current_phase` of any type (string, number, absent, `"done"`) is accepted and only compared as text.
- Statuses recorded in this repository: `done`, `done_pr1`, `done_pr2`, `skipped` (with or without a trailing reason), `passe_avec_reserves`, `pending`. Rule: `pending` and a missing status -> not validated; `to_validate` -> `to_validate`; `in_progress` -> `in_progress`; a status starting with `skipped` -> `skipped`, its `reason` being the rest of the text without the separators `(`, `)`, `:`, `-` and spaces at its ends (empty when none), cut at 200 characters; any other text -> `validated`. Every step carries `reason`, empty unless skipped. A not validated step whose key equals `current_phase` -> `in_progress`, else `closed`.
- `current` = the first step neither `validated` nor `skipped`, empty when none: a story whose only open steps are skipped is finished.
- `waiting` = `plan` when the step named `plan` (key `4_plan`) is `to_validate`, else empty (same for both sources).

## RG-ST52-4: Waiting for plan review `@Invariant`
A story is waiting for plan review when `waiting = plan`. The row carries its planned tasks; `pr` groups them (a task without `pr` goes to group 1). Store source only: the pilot answers with existing actions (RG-ST52-5).

## RG-ST52-5: Approve and request changes, existing actions only
- **Approve** = `agents.chantier.decide {chantier, option: "validate"}` (pilot only, `POST /api/pilot/agents.chantier.decide`, body `{input: {chantier, option}}`, `pilotRoute` -> `gate::go`). The phase becomes `validated`, the next one starts (ST-39 RG-ST39-1.x). `gate::go` requires the open presence window for every pilot action (`window(ctx)`, `gate.rs`): without it the answer is the refusal `presence_required`, shown with its message and a pointer to open the window. No go gesture, no confirmation, no new action, no presence rule change (A-6).
- **Request changes** = `agents.chantier.decide {chantier, option: "resume"}`: the plan step returns to `in_progress`, later steps stay closed, a `resumed` history entry is written. `back-<phase>` is the other answer, to an earlier step; the screen offers none by default (A-4).
- **The note**: `decide` takes `chantier` and `option` only, and a `ph-` decision item refuses `choose`. **No existing field carries a note**: gap, see arbitrations A-3. Until answered, "Request changes" sends `resume` without a note, and the screen says so.
- The screen offers both buttons (enabled only while the presence window is open, else the message) only when the row's `source` is `store`, `waiting = plan` and `decision` is not empty. A refusal (`phase_transition_refused`, e.g. someone answered first) shows its message and re-reads.

## RG-ST52-6: Frame fields added in PR 2 (add-only) `@Invariant`
Row gains `kind` (`full`, `std`, `gen` or empty: strongest zone with at least one path in the story directory's `zones.toml`, read next to the chosen `state.json`, same regular-file and 1 MiB rules), `title` (`feature` of the file, cut at 200), `repo` (store source: the work item's `repo`, else empty) and `plan: {effort, delivery, watch}` (optional top-level `plan` object of `state.json`, strings cut at 200, empty when absent). A story with no `zones.toml` has an empty kind. Cases: 28 `Std` + `Gen` lists -> `std`; 29 only `Gen` -> `gen`; 30 empty arrays or commented lines -> empty; 31 `plan` keys reach the row, a file without them gives empty strings; 32 `feature` becomes `title`.

## RG-ST52-7: Columns and states of the screen (`progress.ts`) `@Invariant`
Step names fill columns 1 to 8 (story, specs, archi, plan, da, skeleton, impl*, review*); the store step `code` fills 6 and 7. A column no step fills is "not required". `validated` -> done, `in_progress` -> in progress, `to_validate` -> waiting, `closed` -> not started, `skipped` -> "not required" when the reason says so, else skipped. Story state: unreadable, ended (`end` set), waiting (plan waits or any step `to_validate`), done (steps and none open), in progress, not started. Tasks group by `pr` (none = 1), header `Planned PR <rank> of <groups>: <first id> to <last id>` (one task: its id alone). The waiting strip is the rows with `waiting = plan`; the Needs you entry is `Review the plan: <title>`.

## RG-ST52-8: Buttons and the window `@Invariant`
Approve (`validate`) and Request changes (`resume`) exist when `canReview` (store source, `waiting = plan`, open decision, not ended) and are disabled while `presence.open` is false, with the message to open the Touch ID window. They call `agents.chantier.decide` through the pilot route; the screen reads again afterwards.

## Cases
| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | store record, phases story validated, plan to_validate | row source store, `waiting` `plan`, current `plan` | 1, 4 |
| 2 | state.json `tasks` T-1 done, T-2 todo, T-10 blocked | order T-1, T-2, T-10 (the screen counts done 1 of 3, blocked 1: tested in `progress.ts`) | 2 |
| 3 | no `tasks` key | tasks `[]`, no `unreadable` | 2 |
| 4 | state.json is not JSON | row `{story, unreadable: true}`, other rows present | 1 |
| 5 | `ST-39` in repo and `st-39` in store | one row, source store | 1 |
| 6 | store copy with two state.json, one story dir | the later mtime wins | 2 |
| 7 | repo `4_plan` status `to_validate` | step `to_validate`, `waiting` `plan` | 3, 4 |
| 8 | `5_da` pending, `current_phase` `5_da` | `in_progress` | 3 |
| 9 | task status `"weird"` | status `todo`, counted in total | 2 |
| 10 | `decide validate` on a plan to_validate | plan `validated`, next `in_progress`; the next `list` shows it | 5 |
| 11 | `decide resume` on a plan to_validate | plan `in_progress`, `waiting` empty | 5 |
| 12 | `decide validate` when no step waits (window open) | refusal `phase_transition_refused`, message shown | 5 |
| 13 | repo story waiting for plan review | `waiting` shown, no buttons | 5 |
| 14 | `repo` path does not exist | no rows from it, no refusal | 1 |
| 15 | work item with no record (before ST-39) | no store row; a row only if a repo `state.json` matches | 1 |
| 16 | repo `state.json` with `8_review` `done_pr1`, `3_archi` `passe_avec_reserves` | both `validated`; story not stuck on them | 3 |
| 24 | `5_da` status `skipped (not required)`, all else done | step `skipped`, reason `not required`, `current` empty | 3 |
| 25 | the same story in the checkout and in `<repo>/.claude/worktrees/w1`, the worktree file newer (then older) | the newer file's tasks (checkout's when it is newer) | 1 |
| 26 | worktree `state.json` a symlink to another JSON file, or the worktree itself a symlink | refused: the checkout's row stays, the target is never read | 1 |
| 27 | checkout holds 200 story dirs and a worktree one more | 200 rows, the extra one absent | 1 |
| 17 | `current_phase` is `"done"`, or the number `4`, or absent | accepted, no `unreadable`; all done -> `current` empty | 3 |
| 18 | no `phases` object, or a `state.json` that is a symlink to another file | `{story, unreadable: true}`, target never read | 1, 3 |
| 19 | `repo` relative, containing `..`, or 21 entries | refusal `input_invalid`; nothing read | 1 |
| 20 | `state.json` over 1 MiB or a `note` of 500 characters | unreadable / note cut at 200 | 1 |
| 21 | pilot route `decide validate` with the presence window closed | refusal `presence_required`, plan still `to_validate` | 5 |
| 22 | store story, work item `st-52`, copy holds 25 story directories | tasks of `ST-52/state.json` only; work item `epic-x` finds none | 2 |
| 23 | store record with `end` `abandoned` | row `end` abandoned, `decision` empty, no buttons | 1, 5 |
