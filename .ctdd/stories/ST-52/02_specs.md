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
- **The note**: PR 1 and PR 2 had no field to carry it (arbitrations A-3). PR 3 adds the optional `note` of `decide` and relays it to the session: RG-ST52-9 and 10 below.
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

# PR 3: the note of "Request changes" (follow-up slice, full cycle)

Sources: arbitrations A-3 (option b), A-9, A-10; frame 06 (`.ctdd/stories/ST-45/wireframe/README.md` journey 6, step 3: "Request changes (a note to the orchestrator)"); `crates/agents/src/chantier.rs` (`decide`, `Entry`, codec), `crates/agents/src/wake.rs` (`push_text`, `NOTE_MAX`), `crates/cli/src/wiring/agents_chantier.rs` (`transition`, `write_step`), `agents_wake.rs` (`new_push`, `push_tick`, `reserve_resume`), `docs/decisions/ST-38b-resume-push.md`. Zone: **Full** for `chantier.rs` and the wiring (pilot action, history codec, contract line); the screen stays Gen.

## Glossary (additions)
| Term | Definition |
|---|---|
| note | text the pilot adds when sending a plan back; stored in the `resumed` history entry and pushed to the session that handed the phase over. |
| submitter | `by` of the last `submitted` history entry of the phase being decided: a session id of the work item. |

## RG-ST52-9: The note on `decide` `@Invariant`
`agents.chantier.decide` gains an optional input `note` (string, add-only; absent = empty). Refusals are `phase_invalid` with field `note` (the existing id), raised after the existing ones (ended, nothing waiting, unknown option), before anything is written.
- **Cleaning** (one rule, `Chantier::decide_with`): every run of whitespace, line breaks included, becomes one space; control characters are stripped (`strip_control`); the result is trimmed. A note empty after cleaning is **no note**: no refusal, nothing stored, no push.
- **Cap**: 500 characters after cleaning (`wake::NOTE_MAX`, the number already used for the cut of a sent-back note and of a pushed body: one number for "a note"). More is refused, never cut: the pilot wrote it, and a silently shortened request changes what he asked for. The screen stops at 500 and shows the count.
- **Which options**: `resume` only. `validate` (Approve sends no note, frame 06) and `back-<phase>` with a non-empty note are refused. Why: a note has a reader only through the push, and the push wakes the submitter in the phase's roles (`reserve_resume` -> `launch_allowed`); after `back-<phase>` the phase's roles are not the submitter's, so the push would fail on every tick. Refused rather than ignored: a note that vanishes without a word is worse than an error (A-10).
- **Stored**: the `resumed` entry gains `note`. The history entry is add-only: the JSON key `note` is written only when non-empty, so a record without notes is byte-identical to one written before; an entry without the key decodes with an empty note. `agents.chantier.show` history rows gain `note` (empty when none).
- **Relayed** (the ST-38b path, no second one): in the same batch as the transition, one push record (`push`, origin `pilot`, kind `pilot`, state `pending`, text from `wake::push_text(PushKind::Pilot)`: `changes requested on the <phase> phase of <chantier>: <note>`) for the **recipient** (A-9, decided): the live orchestrator of the input `project` (`agents_orchestrator::of_project`: a non-released session whose `orchestrates` is that project; an empty `project` has none; an orchestrator of another project is never used), else the **submitter**, provided: the note is non-empty, the option is `resume`, and the launcher can push (`can_push`). The submitter counts only as a non-released session record of this work item with that id. Delivery, waiting for an idle session, retries, the alert after 10 minutes: the ST-38b rules (`push_tick`), unchanged. Push id = `push_key(chantier, "changes", <time ms>)`; a repeated call cannot queue twice since the second `decide` finds no phase waiting.
- **`project`** (optional input, add-only): the name of the project whose repositories hold the work item's repository. The server cannot derive it: the project list belongs to the memory module and the agents module reads its own namespace only (modules do not depend on each other). The screen derives it with the existing `projectOf` (`roadmap.ts`, ST-49 reading of `arbitre.project.list`) and sends it with a note; `decide` is pilot only. It is a lookup key and nothing else.
- **No session to reach**: no submitter entry, a released or unknown session, or a launcher that cannot push: the decision applies, the note is stored in the history, no push is queued. Never a refusal (the pilot's answer must not depend on a session's health).
- **Output** (add-only): `push` = the push id, empty when none was queued; `sent_to` = `orchestrator`, `submitter` (the project has no orchestrator, or no `project` was given) or empty. The screen says which.
- **Unchanged**: pilot only, presence window (A-6), the lock, the decision item closed in the same batch, `withdraw`.

## RG-ST52-10: The note on the screen `@Invariant`
"Request changes" shows a note field (textarea, 500 characters, count shown) in the plan review panel, only when `canReview`. Approve sends no `note` key. Request changes sends `note` only when non-empty after trimming; the screen never demands one. Before sending, a line under the field says where the note goes (`noteTarget`: the orchestrator of the project; or the session that wrote the plan because the project has no orchestrator or the repository is in no project). Request changes sends `project` (empty for no project) with a note. After a successful answer the line reads "Plan sent back. Your note went to the project's orchestrator." for `sent_to` `orchestrator`, "Plan sent back. Your note went to the session that wrote the plan, because the project has no orchestrator." for `submitter`, "Plan sent back. The note is kept in the history; no session could receive it." when a note was given and `sent_to` is empty, and the existing "Done." when no note was given. The note is kept when the answer is refused, emptied when it succeeds, and the field belongs to its story (switching story shows an empty field). A line under the field says sessions of the work item can read the note. The "note is not sent" sentence is removed. Pure helpers in `progress.ts`: `NOTE_MAX`, `decideInput`, `noteTarget`, `noteLine`.

## Cases (PR 3)
| # | Case | Expected | Rule |
|---|---|---|---|
| 33 | plan `to_validate`, submitted by `s-a`; `decide resume` with note `tighten T-2` | plan `in_progress`; the `resumed` entry has `note`; one push `pending` to `s-a`, text `OpenArbitre: message from the pilot: changes requested on the plan phase of c: tighten T-2 [push-...]`; output `push` = its id | 9 |
| 34 | the push of 33, tick on a stopped `s-a` | delivered by the existing delivery: the tool is resumed with that text | 9 |
| 35 | note `" \n\t "` or absent | as before: no `note` key stored, no push, `push` empty | 9 |
| 36 | note of 500 characters; of 501; of 501 spaces then `x` | accepted, and the text delivered to the tool contains all 500 characters; refused `phase_invalid` (plan still `to_validate`, no push, no entry); accepted (cleaned to `x`) | 9 |
| 37 | note `"a\r\n b\u{7}\tc"` | stored `a b c` | 9 |
| 38 | `validate` with a note; `back-specs` with a note | refused `phase_invalid`, plan still `to_validate`; `validate` with an empty note is the old behaviour | 9 |
| 39 | submitter session released, or its record absent, or no `submitted` entry | decision applied, note stored, `push` empty, no push record | 9 |
| 40 | launcher without `SendReply` | decision applied, note stored, no push record | 9 |
| 41 | a history written before this slice (no `note` key); an entry whose `note` is not a string | decodes with empty note; the second does not decode (`chantier_record_invalid`) | 9 |
| 42 | `show` after case 33 | the `resumed` history row has `note`; other rows `""` | 9 |
| 43 | `decide resume` twice with a note | the second is refused `phase_transition_refused`; one push only | 9 |
| 45 | orchestrator of the project `p1` present (and the submitter alive) | the push goes to the orchestrator only, `sent_to` `orchestrator`; delivered to its tool reference with the text of case 33 | 9 |
| 46 | no orchestrator; or `project` empty; or an orchestrator of `p2` only; or the orchestrator of `p1` released | the push goes to the submitter, `sent_to` `submitter` | 9 |
| 47 | orchestrator present and the submitter gone; neither | the orchestrator gets it; nobody: `sent_to` and `push` empty, decision applied | 9 |
| 48 | screen: `noteTarget` for a project with and without an orchestrator and for no project; the three `noteLine` wordings; `decideInput` carries `project` only with a note | `progress.test.ts` | 10 |
| 44 | screen: textarea only when `canReview`; Approve payload has no `note`; Request changes payload carries the trimmed note, none when empty; count and limit 500; the three result lines | `progress.test.ts` | 10 |
