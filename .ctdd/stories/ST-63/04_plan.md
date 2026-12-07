# Implementation plan: ST-63, Epics and roadmap in the tool

Inputs: `01_story.md`, `02_specs.md` (RG-ST63-*, INV-ST63-*, PROP-ST63-*), `03_archi.md`. Frame: `.ctdd/cadre/04_plan.md` v4.3, epic 2, ≈ 3 h of session. Phase 4 applied by hand (the `planner` skill returns instructions only; its rules were followed).

## Start conditions
- PR 1 and PR 3 need nothing but `main`. **PR 2 needs ST-52 merged** (its reader). If ST-52 is late, PR 1 and PR 3 merge first: the roadmap then shows declared epics and stories with "no progress yet", which is already the first useful state.
- Mutation testing is suspended this sprint (`AGENTS.md`): no task runs it. Every test asserts literal values and boundaries; each PR names the wrong case tried.
- **Task status**: the implementing agent keeps `state.json` `tasks` up to date at the start and end of each task.
- **`crates/agents/` is not touched by any task.** The only edit in a shared file is three lines in `crates/cli/src/wiring/agents.rs` (T-2): rebase on `main` first, ST-50 and ST-52 may touch it.
- Only T-3 touches `CONTRIBUTING.md`; the rebase rule for `Cargo.lock` does not apply (no dependency, no crate).

## Pre-plan analysis

### Over-engineering avoided
- A new `ItemType::Epic`, an `epic` edge or a milestone entity: not built (A-1); a record and a text field cover it.
- A new store or crate, a trait for the progress reader, a `ProgressSource` port: not built; one forwarding function.
- A stored `project`, a stored story-to-work-item link, per-story ids that differ from the story id: not built (INV-ST63-2, A-2).
- Edit, reorder, add-story and close actions, an interface form: not built (no manual entry); re-declaring is the edit.
- A cache of progress, a refresh loop, history of declarations: not built (`ponytail:` ceilings in `03_archi.md`).

### Under-engineering to watch
- Two epic sessions declare at once: T-2 holds the launch lock.
- A re-declaration from another repository must not take the name: T-2 tests the refusal.
- The UI must not reshuffle: order is `(created_at, name)` from the server, grouping keeps it (T-5).
- `dist` out of date breaks CI: T-7 rebuilds and the PR runs `scripts/ci.d/63-st46-web-build.sh` locally.

## Tasks (grouped by PR; each PR is green by itself)

### PR 1: declare and read epics (backend, no ST-52 needed)

#### T-1 : Epic record, validation and story lines (pure)
- **Zone**: Std. **Refs**: RG-ST63-1.2, 1.3 (text only), 1.6; INV-ST63-6.
- **Dependencies**: none.
- **Deliverable**: in `agents_epic.rs`: `Epic` and `Story` values, `parse_stories(&[String])` (`ID=Title`), `validate` (limits, charset, duplicates case-insensitive, control characters), `encode` and `decode` of the record fields (canonical JSON, `Malformed` reason for a bad field). No store, no clock (`now` is an argument).
- **Completion**: tests of cases 5 to 10 at rule level with the exact boundaries (30/31, 120/121, 80/81, 40/41, 16/17); decode of a field of the wrong type names it (case 12 at codec level); property: `decode(encode(e)) == e` for any valid epic (PROP-ST63-2 order kept).
- **Effort**: S (30 min).

#### T-2 : Actions `open`, `list`, `drop` and plug-in
- **Zone**: Std. **Refs**: RG-ST63-1.1 to 1.7, 2.1 to 2.5, 4.1, 4.2, 5.1, 5.2; INV-ST63-1 to 5; PROP-ST63-1, 3.
- **Dependencies**: T-1.
- **Deliverable**: `descriptors()` (three actions; `drop` `pilot_only`; the `story` input as `lines`), `open` (lock, existing record read, repo rule via `session::caller` and `same_dir`, one `apply_local`), `list` (decode, `membership::owner` for the project, filters, order, `unreadable`; progress keys present with `source` `none` and the forwarding `story_progress` returning `none`), `drop`. Three lines in `agents.rs`: `#[path = "agents_epic.rs"] mod epic;`, `.chain(epic::descriptors())`, the dispatch arm. No change in `crates/agents/`, `mcp/`, `cli/`.
- **Completion**: cases 1 to 4, 11, 13 to 15 with literal values; conformance replays on the new descriptors green, check 7 shows `drop` absent from the tool server and `open`, `list` present; PROP-ST63-3 (generation unchanged by `list`); wrong cases tried: invert the repo comparison (case 3 must fail), return epics unsorted (case 11 must fail), let `drop` through the tool server (case 15 must fail).
- **Effort**: M (60 min).

#### T-3 : Frozen contract bullet, glossary, decision record
- **Zone**: docs. **Refs**: the amendment table of `02_specs.md`.
- **Dependencies**: T-2.
- **Deliverable**: `CONTRIBUTING.md`: one "ST-63 adds ..." bullet in the frozen contract list (error ids, actions, record; states that no type changes), glossary rows (epic, story entry, roadmap); `docs/decisions/ST-63-epics.md` (record not item and why, naming convention, ceilings, how an orchestrating session declares, with the exact CLI line); the `ponytail:` comments in `agents_epic.rs` point to it.
- **Completion**: `scripts/ci.sh` green; the CONTRIBUTING bullet matches the ids and actions in code (grep before commit).
- **Effort**: S (20 min).

**PR 1 gate**: `scripts/ci.sh` green; the tool server lists `agents_epic_open` and `agents_epic_list`; the roadmap data is already readable by CLI (`arbitre agents epic list --json`).

### PR 2: progress of each story (needs ST-52 merged)

#### T-4 : Join ST-52's progress reader
- **Zone**: Std. **Refs**: RG-ST63-3.1 to 3.5; cases 16 to 18.
- **Dependencies**: PR 1 merged, **ST-52 merged** (read its merged archi first: names and shape).
- **Deliverable**: `story_progress` forwards to ST-52's reader with `(repo, id, lower(id))`; `list` fills `work_item`, `source`, `current`, `phases`, `tasks`, `done`, `reason`; `stories_done`, `stories_total`, epic `done`; a reader error on one story degrades that story only. If ST-52's shape lacks `done`, derive it as "every phase validated".
- **Completion**: tests with a work item fixture (story with a record: phases and tasks pass through), a story-files fixture through ST-52's own fake, and no data; epic `done` for all, some, none, zero stories; a failing reader for one story leaves the others intact (cases 16 to 18); wrong case: count a `none` story as done (case 17 must fail).
- **Effort**: S to M (45 min).

**PR 2 gate**: `scripts/ci.sh` green; this repository's own epic-2 declaration shows ST-52 with its phases (manual check in the PR body).

### PR 3: the roadmap page (UI; rebuild `crates/web/dist`)

#### T-5 : Roadmap read model (pure, tested)
- **Zone**: UI (no Rust zone). **Refs**: RG-ST63-6.1 to 6.3, 6.6; case 19.
- **Dependencies**: T-2 (shape fixed in `03_archi.md`; works before PR 2 with `none` progress).
- **Deliverable**: `roadmap.ts`: `toRoadmap(epicList, projects)` groups epics by project in `arbitre.project.list` order then "No project", keeps the server order inside a group, drops empty projects; `foldTasks(tasks, 5)`; source and state to words. Uses `list`, `str`, `num` of `api.ts` and `toProjects` of `projects.ts`; nothing duplicated.
- **Completion**: `roadmap.test.ts` with literal inputs: grouping with two projects and an unowned epic, order kept, empty project dropped, 6 tasks fold to 5 plus "1 more", unknown state word shown as is. Wrong case tried: sort epics by name.
- **Effort**: S (30 min).

#### T-6 : Roadmap page
- **Zone**: UI. **Refs**: RG-ST63-6.1 to 6.6; AC-3.1 to 3.4.
- **Dependencies**: T-5.
- **Deliverable**: `Roadmap.tsx` (project headings, epic cards, story rows with steps and tasks, empty state, greyed state via `useStore().can`, re-read on `gen`); `App.tsx`: `progress` renders `<Roadmap />`, title "Roadmap". Same visual language as `Sessions` and `Project` (tokens, fonts, ids in the regular font); states in words; keyboard reachable folds.
- **Completion**: `npm test` green; manual check against the dev server with a store holding two epics (screenshots in the PR body); no input element on the page.
- **Effort**: M (50 min).

#### T-7 : Rebuild and check `dist`
- **Zone**: build output. **Refs**: `scripts/ci.d/63-st46-web-build.sh`.
- **Dependencies**: T-6.
- **Deliverable**: `npm run build` in `crates/web/ui`, `crates/web/dist` committed.
- **Completion**: `scripts/ci.sh` green including the web-build check; `git diff --exit-code` clean after a rebuild.
- **Effort**: S (10 min).

**PR 3 gate**: `scripts/ci.sh` green; the page shows declared epics before and after PR 2.

## Totals

| PR | Tasks | Human-scale | Notes |
|---|---|---|---|
| 1 | T-1 to T-3 | 110 min | no dependency |
| 2 | T-4 | 45 min | blocked on ST-52 |
| 3 | T-5 to T-7 | 90 min | one `dist` rebuild |
| | | 245 min | frame: 3 h; divided as agents work (≥ 3), well under the budget |

## Traceability

| Rule | Tasks | Cases |
|---|---|---|
| RG-ST63-1 | T-1, T-2 | 1 to 10 |
| RG-ST63-2 | T-2 | 11 to 13 |
| RG-ST63-3 | T-2 (3.1, 3.6), T-4 | 16 to 18 |
| RG-ST63-4 | T-2 | 14 |
| RG-ST63-5 | T-2 | 15 |
| RG-ST63-6 | T-5, T-6, T-7 | 19 |
| INV-ST63-1 to 6 | T-2, T-3 | review checklist of phase 8 |
