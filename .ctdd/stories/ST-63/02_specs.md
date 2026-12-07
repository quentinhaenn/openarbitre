# Specifications: ST-63, Epics and roadmap in the tool

Inputs: `01_story.md`; `.ctdd/stories/ST-39/` (work item record, `agents.chantier.show`, naming `[a-z0-9-]+`); ST-49 (project owner rule, derived at reading); ST-52 (progress reader, consumed). Answers to `arbitrations.md` A-1 to A-6 are assumed at their recommendation. Written in English.

## Terms

| Term | Meaning |
|---|---|
| epic | declared grouping of stories with a milestone; record `agents/epic/<name>`; **not an item** (A-1) |
| epic name | `[a-z0-9-]+`, 1 to 40 characters (the same alphabet as a work item name) |
| story entry | `{id, title}`; `id` is `[A-Za-z0-9-]+`, 1 to 16 characters (`ST-63`, `ST-38a`, `ST-A1`), title 1 to 120 characters |
| work item of a story | the work item named `lower(id)`, if it has a record (A-2); never stored |
| progress | ST-52's reading of one story: `source` (`work_item`, `story_files`, `none`), `current`, `phases`, `tasks`, `done` |
| project of an epic | derived at reading by the ST-49 owner rule over the epic's `repo`; `unassigned` otherwise; never stored |

## Rules

### RG-ST63-1 Declaring
- **1.1** `agents.epic.open` takes `name`, `title`, `milestone`, optional `repo`, repeatable `story` (`ID=Title`, in order). Result: `name`, `created` (false on a re-declaration), `stories` (count), `repo`, `next` (one line: how the work item of a story is named, RG-ST63-3.1).
- **1.2** Limits: title 1 to 120 characters, milestone 1 to 80, 1 to 30 stories, no duplicate story id (compared case-insensitively), no `=` missing in a `story` line. Text is trimmed; control characters are refused. Otherwise `epic_invalid`, message naming the field. Nothing is written.
- **1.3** `repo`: the given text (1 to 300 characters); when absent, the repository of the calling session if its token proves it (`session::caller`); else `epic_repo_required`.
- **1.4** Same `name` again: title, milestone and stories are replaced as given; `created_at` stays, `updated_at` moves. If `repo` differs from the stored one (equal text, or the same directory as `same_dir` decides) it is refused with `epic_repo_mismatch`; only the pilot's drop (RG-ST63-4) lets another repository take the name.
- **1.5** One write per call (one `apply_local` for the record). Held under the launch lock (`<data>/sessions.lock`) like work item writes, since two epic sessions may declare at once.
- **1.6** The record keeps `by` (the caller's session id, `user` for the CLI pilot, `arbitre` otherwise) and `verified` (`1` only when a token proved the caller; else `0`). Both are display only: nothing reads them for an authorization (INV-ST63-5).
- **1.7** Offered to any caller (CLI, tool server); not `pilot_only`. `mutating`.

### RG-ST63-2 Reading
- **2.1** `agents.epic.list` (read only) takes optional `epic` (one name) and `project` (project name or `unassigned`). Result: `epics`, `unreadable`.
- **2.2** Each epic: `name`, `title`, `milestone`, `repo`, `project` (name or empty), `by`, `verified`, `created_at`, `updated_at`, `stories_done`, `stories_total`, `done`, `stories` (RG-ST63-3).
- **2.3** Order: `(created_at, name)`, so the roadmap does not reshuffle. A project filter keeps that order.
- **2.4** A stored epic that does not decode is listed in `unreadable` (`record`, `reason`) and never fails the call; the other epics are returned.
- **2.5** Reading never writes, never calls the forge and never starts a process (INV-ST63-4). The agents module disabled: the action is absent (catalogue), as for every module action.

### RG-ST63-3 Progress of a story
- **3.1** The work item of story `ID` is named `lower(ID)`. The tool says so in the `next` line of `open` and in the action summary, which is all a session reads.
- **3.2** Each story of `list` carries `id`, `title`, `work_item` (the name, or empty when it has no record) and the progress of ST-52: `source`, `current`, `phases` (`name`, `state`), `tasks` (`id`, `status`, `note`), `done`. Word sets are ST-52's, passed through.
- **3.3** Progress comes from one call per story to ST-52's reader with `(repo, story id, work item name)`. The reader decides between the work item (a record exists) and the story files of `repo`; this story does not read either itself (DRY, A-4).
- **3.4** No data: `source` `none`, empty phases and tasks, `done` false. A reader failure on one story (unreadable file) gives `source` `none` for that story with `reason`; the other stories and epics are unaffected.
- **3.5** `done` of an epic: at least one story and every story `done`. `stories_done` counts them.
- **3.6** PR 1 ships RG-ST63-3.1 and the story entries only (`source` `none` everywhere); PR 2 adds 3.2 to 3.5 once ST-52 is merged (`04_plan.md`).

### RG-ST63-4 Dropping
- **4.1** `agents.epic.drop` (`pilot_only`, `mutating`) takes `epic`; deletes `agents/epic/<name>`; result `epic`, `dropped` true.
- **4.2** Unknown name: `epic_unknown`. Nothing else is touched: work items, sessions, story files, items.

### RG-ST63-5 Surfaces
- **5.1** CLI and tool server are derived from the catalogue (ST-03, ST-07): `arbitre agents epic open`, `list`; tools `agents_epic_open`, `agents_epic_list`. No code in `crates/cli/src/mcp/` or `crates/cli/src/cli/`.
- **5.2** `drop` follows the pilot-only rule: interface and CLI, never the tool server (conformance check 7 unchanged). The interface offers no button for it in this story (RG-ST63-6.5); it is reachable by CLI.

### RG-ST63-6 The roadmap page
- **6.1** The Progress page (`#/progress`) replaces its placeholder; the title becomes "Roadmap". It reads `agents.epic.list` and `arbitre.project.list` and re-reads on every generation of the store.
- **6.2** Groups: one per project, in the order of `arbitre.project.list`, then "No project" last; a project with no epic is not shown. Each epic card: title, milestone, "n of m stories done", and a "done" mark when `done`.
- **6.3** A story row: title, id in the regular font, current phase in words, its phases as steps (state in words, not only colour), source label ("work item", "story files", "no progress yet"). Tasks of the story are listed under it with status words and the note; folded when more than 5, never cut silently.
- **6.4** Empty state: "No epic yet. The session that orchestrates an epic declares it." No form, no input.
- **6.5** No action button in this story (no manual entry). Screen greyed with the existing `can` rule when `agents.epic.list` is not in the catalogue.
- **6.6** Plain words everywhere (stories named, id in the secondary position); no jargon such as "chantier" or "record" on screen.

## Invariants
- **INV-ST63-1** No frozen Rust type changes: `Item`, `ItemType`, `Edge`, `ItemOp`, `Recipient`, `Creator`, `Context` and the `ModuleStore` methods are untouched.
- **INV-ST63-2** The project of an epic is never stored (ST-49 RG-ST49-4.1): derived at reading.
- **INV-ST63-3** Writes go only to `agents/epic/<name>`; no item, no edge, no other record.
- **INV-ST63-4** `list` has no side effect and no network or process call (ST-52's reader aside, which carries the same rule for its own part: A-4).
- **INV-ST63-5** What a session declares (`repo`, titles, `by`) is display and grouping only; it is never an input of an authorization, a gate, a launch or a go.
- **INV-ST63-6** Record fields are add-only, as the work item's.

## Errors (refusals, add-only ids)
`epic_invalid`, `epic_repo_required`, `epic_repo_mismatch`, `epic_unknown`. A record that cannot be written or read fails as every module write does today (the store's own error mapping); no tool error id is added. A stored epic that does not decode is `unreadable` in `list` (RG-ST63-2.4), not an error.

## Frozen contract: what is amended and why

Read against `CONTRIBUTING.md` "Frozen contract (ST-04)". **Add-only; no frozen type, no frozen record layout and no port changes.**

| Frozen item | Change |
|---|---|
| Error ids | add `epic_invalid`, `epic_repo_required`, `epic_repo_mismatch`, `epic_unknown` |
| Actions | add `agents.epic.open`, `agents.epic.list`, `agents.epic.drop` (`pilot_only`) of the existing `agents` module; the catalogue and its conformance replay see three more descriptors |
| Records | add `agents/epic/<name>` in the `agents` module's own namespace (the same kind of addition as `agents/chantier/<name>`, ST-39) |
| Rust types, ports, `ItemType`, `Item`, reserved words, `arbitre/item` and `arbitre/edge` layouts | **unchanged** |

Why an amendment at all: the CONTRIBUTING list freezes the action catalogue contract and the error ids, and every earlier story that added actions or records recorded them there (ST-37, ST-38a, ST-39). Why not the larger one (a new `ItemType::Epic`): it would change a frozen enum and make every epic a "work item" (`is_work`: type is not `knowledge`), so epics would enter the plan stack, `playable`, the `blocks` graph and the stack ranking, and the item's `parent` field would still not carry a milestone or an ordered list of stories. A record of the module costs none of that (A-1). The same story therefore stays outside the light cycle: it touches the frozen contract list, even add-only.

## Cases and boundaries (each becomes a test with literal values)

| # | Case | Expected |
|---|---|---|
| 1 | open `epic-2-orchestration`, "Cockpit", 4 stories, proven session repo | created true, stories 4, repo = the session's |
| 2 | open again with 3 stories | created false, 3 stories, `created_at` unchanged |
| 3 | open again, other repo | `epic_repo_mismatch`, record unchanged |
| 4 | open, no `repo`, caller not proven | `epic_repo_required`, nothing written |
| 5 | 30 stories accepted, 31 refused | `epic_invalid` naming `story` |
| 6 | title of 120 accepted, 121 refused; empty and spaces only refused | `epic_invalid` naming `title` |
| 7 | milestone of 80 accepted, 81 refused | `epic_invalid` naming `milestone` |
| 8 | story ids `ST-1` and `st-1` | `epic_invalid` (duplicate, case-insensitive) |
| 9 | story line without `=`, empty id, id with a space or a slash, id of 17 characters | `epic_invalid` |
| 10 | name of 40 accepted, 41 and uppercase and `a_b` refused | `epic_invalid` naming `name` |
| 11 | list with three epics, filter `epic` / `project` / `unassigned` | the matching ones, in `(created_at, name)` order |
| 12 | stored epic with a field of the wrong type | in `unreadable`, others returned |
| 13 | project of an epic whose repo two projects claim | project empty (the owner rule never guesses) |
| 14 | drop unknown / known | `epic_unknown` / record gone, work items unchanged |
| 15 | tool server lists `agents_epic_open` and `agents_epic_list`, not `agents_epic_drop` | conformance, existing check 7 |
| 16 | story with a work item `st-63` having a record / with none | `work_item` `st-63` / empty (PR 2) |
| 17 | all stories done / one not / zero stories read | epic `done` true / false / false (PR 2) |
| 18 | reader fails for one story | that story `none` with a reason, the rest intact (PR 2) |
| 19 | page: no epic, one epic in a project, one in "No project", a task list of 6 | empty-state text; grouped as RG-ST63-6.2; folded list with its count |

## Properties
- **PROP-ST63-1** Declaring the same epic twice with the same arguments leaves one record equal to the first except `updated_at`.
- **PROP-ST63-2** For any accepted declaration, `list` returns the stories in the declared order with the declared ids.
- **PROP-ST63-3** `list` never writes: the store generation is the same before and after.
