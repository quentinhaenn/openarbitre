# Specifications: ST-63, Epics and roadmap in the tool

Inputs: `01_story.md`; `.ctdd/stories/ST-39/`; ST-52 as specified on `st-52/story` (`agents.progress.list`, rows: consumed, not re-specified); `arbitrations.md` A-1 to A-8 assumed at their recommendation. Written in English. Revised after the devil's advocate (`05_da_review.md`, iteration 1).

## Terms

| Term | Meaning |
|---|---|
| epic | declared grouping of stories with a milestone; record `agents/epic/<name>`; **not an item** (A-1) |
| epic name | `[a-z0-9-]+`, 1 to 40 characters |
| story entry | `{id, title}`; `id` is `[A-Za-z0-9-]+`, 1 to 16 characters (`ST-63`, `ST-38a`), title 1 to 120 characters |
| epic repo | absolute path of a directory (the repository checkout the epic lands in), 1 to 300 characters; display, grouping and the one path handed to ST-52's reader |
| progress row | one row of ST-52's `agents.progress.list` (`story`, `source` `store`/`repo`, `current`, `review`, `steps`, `tasks`, `done`/`total`/`blocked` (task counts), `decision`, `unreadable`): passed through unchanged |
| finished (story) | its progress row has at least one step and every step is `validated`; derived here, never stored (ST-52's `done` counts tasks, not the story) |
| project of an epic | derived **in the interface** from `arbitre.project.list` (`repos`); never stored, never computed by the `agents` module (a module cannot read another module's records: `crates/core/src/module.rs` `ModuleStore`) |

## Rules

### RG-ST63-1 Declaring
- **1.1** `agents.epic.open` takes `name`, `title`, `milestone`, `repo`, repeatable `story` (`ID=Title`, in order). Result: `name`, `created` (false on a re-declaration), `stories` (count), `repo`, `next` (one line: a story's progress is read from the work item named `lower(id)` and from `<repo>/.ctdd/stories/<id>/`, RG-ST63-3.1).
- **1.2** Limits: title 1 to 120 characters, milestone 1 to 80, 1 to 30 stories, no duplicate story id (case-insensitive), a `story` line has one `=`. Text is trimmed; control characters are refused. **`repo` must be an absolute path with no `..` component and name an existing directory.** Otherwise `epic_invalid`, message naming the field. Nothing is written.
- **1.3** `repo` is always given (no default from the calling session: `claude --bg` epic sessions are never proven sessions, and a proven one is not the usual caller; PL-22).
- **1.4** Same `name` again: title, milestone and stories are replaced as given; `created_at` stays, `updated_at` moves. If `repo` differs from the stored one (`same_dir` of `arbitre_memory.rs`: canonical paths when both exist, else equal text) it is refused with `epic_repo_mismatch`; only the pilot's drop lets another repository take the name.
- **1.5** One write per call (one `apply` of the record), held under the launch lock (`<data>/sessions.lock`), the read of the stored record inside the lock.
- **1.6** Offered to any caller (CLI, tool server); not `pilot_only`; `mutating`. The record holds no author field: the store's own write log names the author.

### RG-ST63-2 Reading
- **2.1** `agents.epic.list` (read only) takes optional `epic` (one name). Result: `epics`, `unreadable`.
- **2.2** Each epic: `name`, `title`, `milestone`, `repo`, `created_at`, `updated_at`, `stories_finished`, `stories_total`, `finished`, `stories` (RG-ST63-3). No `project` (derived by the interface, RG-ST63-6.2).
- **2.3** Order `(created_at, name)`.
- **2.4** A stored epic that does not decode is listed in `unreadable` (`record`, `reason`) and never fails the call.
- **2.5** Reading never writes, never calls the forge, starts no process. Its only file reads are ST-52's reader's (INV-ST63-4). The agents module disabled: the action is absent.

### RG-ST63-3 Progress of a story (joins ST-52's contract)
- **3.1** One call to ST-52's reader per `list`, not per story: `repo` = the distinct repos of the epics returned. A story's progress row is the one whose `story` equals `id` compared lowercase (the same comparison ST-52 uses to let a store row win over a repo row). Link by naming convention (A-2): a work item named `st-63` or story files in `<repo>/.ctdd/stories/ST-63/`.
- **3.2** Each story: `id`, `title`, `finished`, and `progress` = the matching row verbatim (ST-52's names: `source`, `current`, `review`, `steps`, `tasks`, `done`, `total`, `blocked`, `decision`, `unreadable`), absent when no row matches.
- **3.3** `finished` per the Terms; a row with `unreadable` is not finished. `finished` of an epic: at least one story and all `finished`; `stories_finished` counts them.
- **3.4** A reader failure for the whole call (not a row) leaves every `progress` absent and adds `reason` to the result; epics and stories are still returned.
- **3.5** PR 1 ships RG-ST63-3.1 text and story entries only (no `progress`); PR 2 adds 3.1 to 3.4 once ST-52's server PR is merged (`04_plan.md`).

### RG-ST63-4 Dropping
- **4.1** `agents.epic.drop` (`pilot_only`, `mutating`) takes `epic`; deletes `agents/epic/<name>`; result `epic`, `dropped` true. Work items, sessions, story files and items are untouched.
- **4.2** Unknown name: `epic_unknown`.
- **4.3** Reachable **only through the interface** (`POST /api/pilot/agents.epic.drop`): the CLI and the tool server list only actions that are not `pilot_only` (`crates/cli/src/cli/mod.rs:20`, `mcp/tools.rs:12`). The roadmap offers it (RG-ST63-6.5).

### RG-ST63-5 Surfaces
- **5.1** CLI and tool server are derived from the catalogue: `arbitre agents epic open`, `list`; tools `agents_epic_open`, `agents_epic_list`. No code in `mcp/` or `cli/`.
- **5.2** `drop` is in neither (conformance check 7 unchanged; a CLI listing test is added, T-2).

### RG-ST63-6 The page
- **6.1** One screen: the `progress` route. ST-52's `Progress.tsx` is the page and stays "Progress" (A-6); this story adds, above ST-52's flat list, the epics section, and the flat list shows only the stories that no epic carries. No second screen, no second story row: epic stories render with ST-52's story row component.
- **6.2** The epics section reads `agents.epic.list` and `arbitre.project.list`; re-read on every store generation. Groups: one per project in the order of `arbitre.project.list`, then "No project" (`NO_PROJECT` of `projects.ts`), a project with no epic not shown. An epic belongs to the project that has exactly one `repos` entry equal to the epic `repo` after trimming and removing trailing `/`; zero or several: "No project" (never guessed). Ceiling: no symlink resolution in the browser (`ponytail:`).
- **6.3** Epic card: title, milestone, "n of m stories finished", a "finished" mark. Under it each story: its title, id in the regular font and ST-52's row (steps in words, tasks, plan review) when `progress` is present; "no progress yet" otherwise (stays in place, never hidden); an `unreadable` row says so.
- **6.4** Empty state: "No epic yet. The session that orchestrates an epic declares it." No form.
- **6.5** The one pilot gesture: a "Drop this epic" button per card, with a confirmation naming the epic and saying files and work items stay; a refusal is shown and the page re-reads. No other control for epics.
- **6.6** Greyed with the existing `can` rule when `agents.epic.list` is absent; the epics section is simply absent then and ST-52's list is shown as ST-52 defines it. Plain words (no "chantier", no "record").

## Invariants
- **INV-ST63-1** No frozen Rust type changes: `Item`, `ItemType`, `Edge`, `ItemOp`, `Recipient`, `Creator`, `Context` and the `ModuleStore` methods are untouched; `crates/agents/` and `crates/core/` untouched.
- **INV-ST63-2** The project of an epic is never stored (ST-49 RG-ST49-4.1).
- **INV-ST63-3** Writes go only to `agents/epic/<name>`; no item, no edge, no other record.
- **INV-ST63-4** `list` writes nothing and starts nothing; the only paths read are `<epic repo>/.ctdd/stories/*/state.json` through ST-52's reader, and each epic repo was validated at `open` (RG-ST63-1.2).
- **INV-ST63-5** What a session declares (`repo`, titles) is display, grouping and the path handed to ST-52's reader; it is never an input of an authorization, a gate, a launch or a go.
- **INV-ST63-6** Record fields are add-only.

## Errors (refusals, add-only ids)
`epic_invalid`, `epic_repo_mismatch`, `epic_unknown`. Unwritable or unreadable record: the store's own mapping, no new id. A record that does not decode: `unreadable`, not an error.

## Frozen contract: what is amended and why

Read against `CONTRIBUTING.md` "Frozen contract (ST-04)". **Add-only; no frozen type, no frozen record layout and no port changes.**

| Frozen item | Change |
|---|---|
| Error ids | add `epic_invalid`, `epic_repo_mismatch`, `epic_unknown` |
| Actions | add `agents.epic.open`, `agents.epic.list`, `agents.epic.drop` (`pilot_only`; added to the pilot action list of `CONTRIBUTING.md`) |
| Records | add `agents/epic/<name>` in the `agents` namespace (like `agents/chantier/<name>`, ST-39) |
| Rust types, ports, `ItemType`, `Item`, reserved words, `arbitre/item`, `arbitre/edge` | **unchanged** |

Why an amendment: the contract freezes the catalogue and error ids; earlier stories recorded additions there (ST-37, ST-38a, ST-39). Why not `ItemType::Epic` (the plan's "parent item"): `is_work` is "not knowledge" (`item.rs:278`), so an epic item would join the plan stack, `playable`, the `blocks` graph (`edge_invalid` only admits work items) and the ranking, and `Item.parent` carries neither milestone nor story order (A-1). The story stays in the full cycle: it touches the frozen contract list, add-only.

## Cases and boundaries (each becomes a test with literal values)

| # | Case | Expected |
|---|---|---|
| 1 | open `epic-2-orchestration`, "Cockpit", 4 stories, existing absolute repo | created true, stories 4 |
| 2 | open again with 3 stories | created false, 3 stories, `created_at` unchanged |
| 3 | open again, other repo | `epic_repo_mismatch`, record unchanged |
| 4 | repo missing, relative, containing `..`, not an existing directory | `epic_invalid` naming `repo`, nothing written |
| 5 | 30 stories accepted, 31 refused | `epic_invalid` naming `story` |
| 6 | title 120 accepted, 121 refused; empty and spaces only | `epic_invalid` naming `title` |
| 7 | milestone 80 accepted, 81 refused | `epic_invalid` naming `milestone` |
| 8 | story ids `ST-1` and `st-1` | `epic_invalid` (duplicate) |
| 9 | line without `=`, empty id, id with space or slash, id of 17 | `epic_invalid` |
| 10 | name of 40 accepted, 41, uppercase, `a_b` refused | `epic_invalid` naming `name` |
| 11 | list with three epics, filter `epic` | the matching ones, `(created_at, name)` order |
| 12 | stored epic with a field of the wrong type | in `unreadable`, others returned |
| 13 | drop unknown / known | `epic_unknown` / record gone, work items unchanged |
| 14 | catalogue: tool server lists `agents_epic_open`, `agents_epic_list`; neither CLI nor tool server lists `drop` | conformance check 7 plus a CLI listing test |
| 15 | progress rows `st-63` (store) and `ST-50` (repo) for stories `ST-63`, `ST-50` | each story gets its row; `ST-63` matched lowercase (PR 2) |
| 16 | story with no row | `progress` absent, `finished` false, still listed (PR 2) |
| 17 | rows: all steps validated / one not / no steps / `unreadable`; epic with all / some / zero stories finished | story finished true/false/false/false; epic true/false/false (PR 2) |
| 18 | reader fails for the call | `progress` absent everywhere, `reason` set, epics intact (PR 2) |
| 19 | page: no epic; one epic of a project; one of "No project" (repo matches two projects too); 2 epics, flat list holds only stories outside them | empty-state text; grouped per RG-ST63-6.2; no story twice |
| 20 | drop button: confirm, refusal shown | `pilot('agents.epic.drop')` called once with the name; message displayed |

## Properties
- **PROP-ST63-1** Declaring the same epic twice with the same arguments leaves one record equal to the first except `updated_at`.
- **PROP-ST63-2** For any accepted declaration, `list` returns the stories in the declared order with the declared ids.
- **PROP-ST63-3** `list` never writes: the store generation is the same before and after.
