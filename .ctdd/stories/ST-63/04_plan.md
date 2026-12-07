# Implementation plan: ST-63, Epics and roadmap in the tool

Inputs: `01_story.md`, `02_specs.md` (RG-ST63-*, INV-ST63-*, PROP-ST63-*), `03_archi.md`, `05_da_review.md` (iteration 1 applied). Frame: `.ctdd/cadre/04_plan.md` v4.3, epic 2, ≈ 3 h of session. Phase 4 applied by hand (the `planner` skill returns instructions only; its rules were followed).

## Start conditions
- PR 1 needs nothing but `main`. **PR 2 needs ST-52's server PR merged** (`agents.progress.list` core). **PR 3 needs ST-52's interface PR merged** (its `Progress.tsx`, story row component and `progress.ts`: one screen, no collision) and PR 1 (shape; works before PR 2 with no `progress`). If ST-52 is late, PR 1 ships alone: epics are declared and readable by CLI and tool server. No fallback screen is built.
- Mutation testing is suspended this sprint (`AGENTS.md`): no task runs it. Every test asserts literal values and boundaries; each PR names the wrong case tried.
- **Task status**: the implementing agent keeps `state.json` `tasks` up to date at the start and end of each task.
- **`crates/agents/` is not touched by any task.** The only edit in a shared file is three lines in `crates/cli/src/wiring/agents.rs` (T-2): rebase on `main` first, ST-50 and ST-52 may touch it.
- Only T-3 touches `CONTRIBUTING.md`; the rebase rule for `Cargo.lock` does not apply (no dependency, no crate).

## Pre-plan analysis

### Over-engineering avoided
- A new `ItemType::Epic`, an `epic` edge or a milestone entity: not built (A-1); a record and a text field cover it.
- A new store or crate, a trait for the progress reader, a `ProgressSource` port: not built; one forwarding function.
- A stored or server-side `project`, a stored story-to-work-item link, `by`/`verified` fields, a default `repo` from the calling session, a `project` filter, a second story row, a second page: not built (INV-ST63-2, A-2, DA F-1, F-3, F-8).
- Edit, reorder, add-story and close actions, an interface form: not built (no manual entry); re-declaring is the edit. The Drop button is the one gesture.
- A cache of progress, a refresh loop, history of declarations: not built (`ponytail:` ceilings in `03_archi.md`).

### Under-engineering to watch
- Two epic sessions declare at once: T-2 holds the launch lock.
- A re-declaration from another repository must not take the name: T-2 tests the refusal.
- The UI must not reshuffle: order is `(created_at, name)` from the server, grouping keeps it (T-5).
- `dist` out of date breaks CI: T-7 rebuilds and the PR runs `scripts/ci.d/63-st46-web-build.sh` locally.
- `drop` must be reachable: T-6 button, T-2 test that no CLI or tool server surface lists it.
- `repo` is a file-read selector: T-1 validates it, T-2 tests the refusals.

## Tasks (grouped by PR; each PR is green by itself)

### PR 1: declare and read epics (backend, no ST-52 needed)

#### T-1 : Epic record, validation and story lines (pure)
- **Zone**: Std. **Refs**: RG-ST63-1.2, 1.3; INV-ST63-6.
- **Dependencies**: none.
- **Deliverable**: in `agents_epic.rs`: `Epic` and `Story` values, `parse_stories(&[String])` (`ID=Title`), `validate` (limits, charset, duplicates case-insensitive, control characters, `repo`: absolute, no `..` component; the existing-directory check sits in `open`), `encode` and `decode` of the record fields (canonical JSON, `Malformed` reason for a bad field). No store, no clock (`now` is an argument).
- **Completion**: tests of cases 4 (text part), 5 to 10 at rule level with the exact boundaries (30/31, 120/121, 80/81, 40/41, 16/17); decode of a field of the wrong type names it (case 12 at codec level); property: `decode(encode(e)) == e` for any valid epic (PROP-ST63-2 order kept).
- **Effort**: S (30 min).

#### T-2 : Actions `open`, `list`, `drop` and plug-in
- **Zone**: Std. **Refs**: RG-ST63-1.1 to 1.7, 2.1 to 2.5, 4.1, 4.2, 5.1, 5.2; INV-ST63-1 to 5; PROP-ST63-1, 3.
- **Dependencies**: T-1.
- **Deliverable**: `descriptors()` (three actions; `drop` `pilot_only`; the `story` input as `lines`), `open` (existing-directory check, lock, stored record read inside the lock, repo rule via `same_dir` of `arbitre_memory.rs`, one `apply`), `list` (decode, `epic` filter, order, `unreadable`; no `progress` yet), `drop`. Three lines in `agents.rs`: `#[path = "agents_epic.rs"] mod epic;`, `.chain(epic::descriptors())`, the dispatch arm. No change in `crates/agents/`, `mcp/`, `cli/`.
- **Completion**: cases 1 to 4, 11 to 14 with literal values; conformance replays on the new descriptors green, check 7 shows `drop` absent from the tool server and `open`, `list` present, and a CLI listing test shows no `epic drop`; PROP-ST63-1 and 3 (generation unchanged by `list`); wrong cases tried: invert the repo comparison (case 3 must fail), return epics unsorted (case 11 must fail), let `drop` through the tool server or the CLI (case 14 must fail), accept a `..` repo (case 4 must fail).
- **Effort**: M (60 min).

#### T-3 : Frozen contract bullet, glossary, decision record
- **Zone**: docs. **Refs**: the amendment table of `02_specs.md`.
- **Dependencies**: T-2.
- **Deliverable**: `CONTRIBUTING.md`: one "ST-63 adds ..." bullet in the frozen contract list (error ids, actions, record; states that no type changes), `agents.epic.drop` in the pilot action list, glossary rows (epic, story entry, roadmap); `docs/decisions/ST-63-epics.md` (record not item and why, naming convention, ceilings, how an orchestrating session declares, with the exact CLI line); the `ponytail:` comments in `agents_epic.rs` point to it.
- **Completion**: `scripts/ci.sh` green; the CONTRIBUTING bullet matches the ids and actions in code (grep before commit).
- **Effort**: S (20 min).

**PR 1 gate**: `scripts/ci.sh` green; the tool server lists `agents_epic_open` and `agents_epic_list`; the roadmap data is already readable by CLI (`arbitre agents epic list --json`).

### PR 2: progress of each story (needs ST-52's server PR merged)

#### T-4 : Join ST-52's progress rows
- **Zone**: Std. **Refs**: RG-ST63-3.1 to 3.5; cases 15 to 18.
- **Dependencies**: PR 1 merged, **ST-52 PR 1 merged** (read its merged archi first: the core's name and signature; if it is not callable in process, stop and raise it with ST-52).
- **Deliverable**: `progress_rows(repos)` forwards to ST-52's core; `list` calls it once with the distinct epic repos, indexes rows by lowercase `story`, fills `progress` (verbatim), `finished` per story, `stories_finished`, `stories_total`, epic `finished`; a failure of the call gives `reason` and no `progress`.
- **Completion**: tests with ST-52's own fixtures (a store row and a repo row; no row); `finished` for all steps validated, one not, no steps, `unreadable`; epic for all, some, zero; case-insensitive match (`ST-63` and `st-63`); failing call leaves epics intact (cases 15 to 18); wrong case: count a story with no steps as finished, or match case-sensitively (cases 17, 15 must fail).
- **Effort**: S (40 min).

**PR 2 gate**: `scripts/ci.sh` green; this repository's own epic-2 declaration shows ST-52 with its steps (manual check in the PR body; story files in `<repo>/.claude/worktrees/*` are read by ST-52, A-7 (b)).

### PR 3: the epics on the Progress page (UI; needs ST-52's UI merged; rebuild `crates/web/dist`)

#### T-5 : Roadmap read model (pure, tested)
- **Zone**: UI (no Rust zone). **Refs**: RG-ST63-6.1 to 6.3, 6.6; case 19.
- **Dependencies**: T-2 (shape fixed in `03_archi.md`; works before PR 2 with no `progress`), ST-52's `progress.ts`.
- **Deliverable**: `roadmap.ts`: `toRoadmap(epicList, projects)` groups epics by project in `arbitre.project.list` order then `NO_PROJECT`; an epic's project is the one with exactly one `repos` entry equal to its `repo` after trimming and trailing `/` removal, else `NO_PROJECT`; server order kept inside a group; empty projects dropped; `outsideEpics(rows, epics)` drops from ST-52's flat list the stories an epic carries (lowercase compare). Story progress is parsed by ST-52's `progress.ts`; uses `list`, `str`, `num` of `api.ts` and `toProjects` of `projects.ts`; nothing duplicated.
- **Completion**: `roadmap.test.ts` with literal inputs: two projects and an unowned epic, order kept, empty project dropped, a repo claimed by two projects goes to "No project", trailing `/`, `outsideEpics` removes `ST-63` for row `st-63` and keeps `ST-70`. Wrong case tried: sort epics by name; match the project by prefix.
- **Effort**: S (30 min).

#### T-6 : Roadmap page
- **Zone**: UI. **Refs**: RG-ST63-6.1 to 6.6; AC-3.1 to 3.4.
- **Dependencies**: T-5.
- **Deliverable**: `screens/Roadmap.tsx` (project headings, epic cards, story rows through ST-52's story row component, empty state, greyed via `useStore().can`, re-read on `gen`, "Drop this epic" button with confirmation calling `pilot('agents.epic.drop', {epic})`, refusal shown); `screens/Progress.tsx` (ST-52's file): mounts `<Roadmap />` on top and lists only `outsideEpics`; `App.tsx` unchanged (route, title "Progress"). Same visual language as `Sessions` and `Project` (tokens, fonts, ids in the regular font); states in words; keyboard reachable.
- **Completion**: `npm test` green (a test for the Drop call and the shown refusal, case 20); manual check against the dev server with a store holding two epics (screenshots in the PR body); no input element on the page, the one control is the Drop button.
- **Effort**: M (50 min).

#### T-7 : Rebuild and check `dist`
- **Zone**: build output. **Refs**: `scripts/ci.d/63-st46-web-build.sh`.
- **Dependencies**: T-6.
- **Deliverable**: `npm run build` in `crates/web/ui`, `crates/web/dist` committed.
- **Completion**: `scripts/ci.sh` green including the web-build check; `git diff --exit-code` clean after a rebuild.
- **Effort**: S (10 min).

**PR 3 gate**: `scripts/ci.sh` green; the page shows declared epics before and after PR 2; no story appears twice.

## Totals

| PR | Tasks | Human-scale | Notes |
|---|---|---|---|
| 1 | T-1 to T-3 | 110 min | no dependency |
| 2 | T-4 | 40 min | blocked on ST-52 PR 1 |
| 3 | T-5 to T-7 | 100 min | blocked on ST-52 PR 2; one `dist` rebuild |
| | | 250 min | frame: 3 h; divided as agents work (≥ 3), well under the budget |

## Traceability

| Rule | Tasks | Cases |
|---|---|---|
| RG-ST63-1 | T-1, T-2 | 1 to 10 |
| RG-ST63-2 | T-2 | 11, 12 |
| RG-ST63-3 | T-2 (3.1 text, 3.5), T-4 | 15 to 18 |
| RG-ST63-4 | T-2, T-6 | 13, 20 |
| RG-ST63-5 | T-2 | 14 |
| RG-ST63-6 | T-5, T-6, T-7 | 19, 20 |
| INV-ST63-1 to 6 | T-2, T-3 | review checklist of phase 8 |
