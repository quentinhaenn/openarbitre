# Devil's Advocate review: ST-63, Epics and roadmap in the tool

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed, by a reader who did not write the specs. Code read to check the claims (at `368db29`): `crates/core/src/{item,module}.rs`, `crates/cli/src/wiring/{agents,agents_chantier,agents_session,arbitre_project,arbitre_memory}.rs`, `crates/cli/src/{cli/mod,mcp/tools,serve/routes}.rs`, `crates/memory/src/{ops,membership}.rs`, `crates/web/ui/src/{route,App,greyed,projects,api}`, and the sibling story as specified on `st-52/story` (`02_specs.md`, `03_archi.md`, `04_plan.md`; `st-52/da` holds no review yet).

## Iteration 1 (specs, archi, plan v1): BLOCKED

### [BLOCKING] F-1 : The `agents` module cannot derive the project of an epic
- **Axis**: Cohérence. **Source**: `03_archi.md` decision 5, `02_specs.md` RG-ST63-2.2 and the `project` filter of 2.1; `crates/core/src/module.rs:72-130` (`ModuleStore` fields private, `records(category)` reads only its own namespace, DA F-4 `compile_fail`); `crates/memory/src/ops.rs:98` (`projects` takes the raw `Store` and reads module `arbitre`); `arbitre_project.rs:158-165` (reads through `Env`, not `Context`; narrows to the caller's own project for a bound session); AGENTS.md ("modules depend on the foundation only, never on each other"). **Tasks**: T-2.
- **Description**: the plan says `list` calls `membership::owner` "over `arbitre/project/*`, the same call `arbitre.project.list` makes". An action of the `agents` module receives `Context.store: ModuleStore<'_, S>` and cannot read `arbitre/project/*`.
- **Proof**: no code path gives T-2 the project records; the task cannot be executed without breaking the foundation rule or a frozen port.

### [BLOCKING] F-2 : Progress is consumed through a function and a shape ST-52 does not have
- **Axis**: Cohérence, Complétude. **Source**: `01_story.md` Assumptions, `02_specs.md` RG-ST63-3.2, 3.3, 3.5; ST-52 `02_specs.md` RG-ST52-1 (`agents.progress.list`, input `repo` list, rows `{story, source (store|repo), current, review, steps, tasks, done, total, blocked, decision, unreadable}`), `03_archi.md` (reader in `wiring/agents_progress.rs`). **Tasks**: T-2, T-4.
- **Description**: (a) ST-63 assumed `story_progress(repo, id, work_item)` once per story: ST-52 has one call over `repo` paths returning all rows, store rows winning on a lowercase name match; N calls re-scan N times what one call returns. (b) ST-63 assumed `phases`, a `source` of `work_item`/`story_files`/`none` and a `done` boolean per story: ST-52 names them `steps`, `store`/`repo`, and its `done` is a **count of done tasks** (`total`, `blocked` beside it); "story finished" does not exist. (c) the plan assumed a Rust function to call; ST-52 specifies an action and a wiring file, not an in-process core.
- **Proof**: a PR 2 written from the draft would not compile against, or would silently misread, ST-52's rows (`done` read as a story flag marks a story finished at its first done task).

### [BLOCKING] F-3 : Two screens and two story rows for the one `progress` route
- **Axis**: Cohérence, Régressions. **Source**: ST-52 `03_archi.md` (new `screens/Progress.tsx`, `App.tsx` makes the page real, `greyed.ts` entry reduced); ST-63 `03_archi.md` decision 7 (`Roadmap.tsx` replaces the placeholder behind `progress`, `App.tsx` edited), RG-ST63-6.1; `App.tsx:40` (the one placeholder line both stories rewrite). **Tasks**: T-6.
- **Description**: both stories claim the route, the `App.tsx` line and the nav entry, and both draw steps and tasks per story (ST-63 RG-6.3 re-specifies the task list with a fold of 5; ST-52 draws tasks and the plan review panel). Whichever merges second conflicts with or replaces the other; the pilot would see one story rendered two ways.
- **Proof**: ST-63 AC-3.2 and ST-52 RG-ST52-1 describe the same rows; no rule says which page wins.

### [BLOCKING] F-4 : `drop` is unreachable
- **Axis**: Cohérence, Cas d'erreur. **Source**: `02_specs.md` RG-ST63-5.2 ("reachable by CLI"), 6.5 (no button), AC-4.1, case 15; `crates/cli/src/cli/mod.rs:20` (the CLI is built from `!a.pilot_only` actions), `mcp/tools.rs:12`, `serve/routes.rs:273` (pilot route). **Tasks**: T-2, T-6.
- **Description**: a `pilot_only` action is offered by no CLI command and no tool; only `POST /api/pilot/...` reaches it, which the interface calls. With no button nobody can call it, yet it is the only way to fix a wrong declaration (the repo mismatch rule forbids re-declaring over it) and the story's single pilot gesture.
- **Proof**: AC-4.1 cannot be met by any surface of the plan; case 15 proves only absence.

### [MAJOR] F-5 : In-flight hand-run stories show no phases
- **Axis**: Edge cases, Complétude. **Source**: `01_story.md` AC-2.2 and its nominal case (ST-50 by hand in a worktree); ST-52 RG-ST52-1 (repo source reads `<repo>/.ctdd/stories/*/state.json` of the paths given); AGENTS.md (phases closed in `state.json` in the PR that merges the story); `.ctdd/cadre/04_plan.md` PL-22 (epic sessions in worktrees). **Tasks**: T-4.
- **Description**: the story files of a story in progress live on its branch in its own worktree, not in the declared repo checkout; the reader sees them once merged. The nominal case of the story shows "no progress yet" throughout.
- **Proof**: the roadmap would be nearly empty for the epic sessions that motivate it. Needs an arbitration (A-7) and, for the good answer, a change in ST-52.

### [MAJOR] F-6 : `repo` text becomes a file-read selector in an open read
- **Axis**: Sécurité. **Source**: ST-52 RG-ST52-1 (`repo` paths in an open read, no validation written); ST-63 RG-ST63-1.3 (`repo` any text of 1 to 300 characters, written by any caller) and RG-ST63-2 (`list` open). **Tasks**: T-1, T-2, T-4.
- **Description**: any session can store `repo=/some/other/path` or `repo=../x`; every later `list` makes ST-52 read `<that path>/.ctdd/stories/*/state.json` and return task notes. The same primitive exists directly in `agents.progress.list`'s own `repo` input. INV-ST63-5 ("never an input of an authorization") does not cover a read.
- **Proof**: the invariants say reading is side-effect free but bound no path; a relative path also depends on the server's working directory.

### [MAJOR] F-7 : The repo comparison guards less than it says, and the proven-session default is a dead path
- **Axis**: Sécurité, Cohérence. **Source**: RG-ST63-1.3, 1.4, 1.6; `agents_session.rs:338-360` (`caller` returns a `Rec` only for a started OpenArbitre session whose token matches); PL-22 (epic sessions are `claude --bg`, not launched sessions). **Tasks**: T-2.
- **Description**: the epic sessions that use this tool are never proven, so the "repository of the calling session" default never fires and `verified` is always `0`; they declare `repo` themselves. A caller who types the stored repo text re-declares (overwrites) the epic: the mismatch rule is a typo guard, not an access rule. `by`, `verified` and the default exist for a case that does not occur, and `verified` is shown nowhere (R-4 says "shown").
- **Proof**: RG-ST63-1.3/1.6 versus PL-22 and RG-ST63-6.3.

### [MINOR] F-8 : Fields and ids that need not exist (ponytail)
- **Axis**: Over-engineering. **Source**: RG-ST63-1.3, 1.6, 2.2, 3.2; archi output shape. **Tasks**: T-1, T-2.
- **Description**: `by`, `verified`, the `caller` default and `epic_repo_required` (F-7), the `project` field and filter (F-1), `work_item` and a per-story `reason` (derivable, unused). The store's write log already names the author.
- **Proof**: no screen or rule reads them; each can arrive add-only when something reads it.

### [MINOR] F-9 : The naming link, and what the tests must show
- **Axis**: Edge cases, Régressions. **Source**: A-2, RG-ST63-3.1, ST-52 RG-ST52-1 (store wins by lowercase name, not by repo). **Tasks**: T-4, T-2.
- **Description**: (a) the link is the story id lowercased: a work item named `st-63-b`, or two projects each with a work item `st-63`, give a missing or wrong row; ST-52's store rows carry no repo. Kept (A-2) with the limit written and a case-insensitive match test. (b) the `next` line of `open` is all a session reads: kept, and says how the link works. (c) case 15 checked only the tool server, not the CLI; no test showed "a story with no steps is not finished".
- **Proof**: archi ceilings had one line on it.

### [MINOR] F-10 : Departure from the plan's "parent item" (A-1) and the frozen-contract claim: both hold, one omission
- **Axis**: Cohérence. **Source**: `.ctdd/cadre/04_plan.md` epic 2 row ("new item type, so frozen contract"); `item.rs:278` (`is_work` = not `knowledge`), `item.rs:769` (`edge_invalid` unless both ends are work items), `Item.parent: Option<String>`. **Tasks**: T-3.
- **Description**: A-1's reasoning is right: an epic item would be a work item (stack, `playable`, `blocks`, ranking) and `parent` carries no milestone nor order. The change is add-only as claimed (three actions, three error ids, one record, no type), except that `agents.epic.drop` must be added to the pilot action list of `CONTRIBUTING.md`. The story stays full cycle.

## Applied fixes (iteration 1)
- F-1: project derived in the interface from `arbitre.project.list` repos (exactly one match, else "No project"); `project` field and filter removed from the server (specs RG-2, 6.2; archi decision 5; plan T-5). Ceiling: no symlink resolution there.
- F-2: one call to ST-52's in-process core per `list` with the distinct repos, rows indexed by lowercase `story`, `progress` = ST-52's row verbatim (`steps`, `store`/`repo`); `finished` derived here (at least one step, all `validated`), named so as not to clash with ST-52's task-count `done` (specs Terms, RG-3; archi decision 4 and output shape; plan T-4).
- F-3: one screen, ST-52's `Progress.tsx`, title "Progress"; epics section on top, the stories no epic carries below, ST-52's story row reused; no `App.tsx` change; PR 3 depends on ST-52's UI PR (specs RG-6.1; archi decision 7; plan PR 3; A-4, A-6).
- F-4: "Drop this epic" button with confirmation on the card (specs RG-4.3, 6.5, case 20; plan T-6); a CLI listing test; RG-5.2 corrected (A-8).
- F-5: limit written (AC-2.2, ceilings), arbitration A-7.
- F-6: `repo` must be an absolute path, no `..`, an existing directory, checked at `open` (specs RG-1.2, INV-4, case 4; plan T-1, T-2).
- F-7, F-8: `by`, `verified`, caller default, `epic_repo_required`, `work_item`, per-story `reason` removed; `repo` always given; `reason` kept once on the result for a failed reader call.
- F-9: ceilings added; case-insensitive match and "no steps is not finished" cases added (specs cases 15 to 17).
- F-10: pilot list added to the CONTRIBUTING bullet (plan T-3).

## Iteration 2 (documents after fixes): PASSES WITH RESERVATIONS

Re-read of `01_story`, `02_specs`, `03_archi`, `04_plan`, `arbitrations`; stale references searched (`story_progress`, `epic_repo_required`, `verified`, `membership::owner`, `work_item`, "reachable by CLI", title "Roadmap"): none left in the story's documents. No blocking finding remains.

### [MAJOR, open] R-1 : Two dependencies on ST-52 that its spec does not yet state
- **Axis**: Cohérence. **Source**: ST-52 `03_archi.md` (the reader is an action; no in-process core, no exported story row, `Progress.tsx` holds the page). **Tasks**: T-4, T-6.
- **Description**: PR 2 needs a callable rows core and PR 3 needs the story row as a component apart from the page. Both are cheap in ST-52 and are asked below. Until ST-52 states them, T-4 starts by reading ST-52's merged archi and stops if the core is not callable.

### [MINOR] R-2 : Matching an epic to a project by text in the browser
- **Axis**: Edge cases. **Source**: RG-ST63-6.2. A repo given through a symlink does not match its project and lands under "No project". Accepted, `ponytail:` ceiling; `open` requires an absolute path, which limits it.

## Axes without a finding
- Régressions (Rust): RAS beyond F-10 (add-only; `agents.rs` three lines; `crates/agents/` and `crates/core/` untouched).
- Complétude of rules and properties: every RG/INV/PROP maps to a task in the traceability table; cases renumbered.
- Concurrency: the launch lock with the record read inside it is the existing pattern (`agents_session.rs:405`).

## Findings addressed to ST-52 (its files are untouched)
1. **Callable core.** Expose in `wiring/agents_progress.rs` a `pub(super)` function returning the rows for a list of repo paths (the action body), so ST-63 forwards in process with one call per `list`. State its name and the row type in `03_archi.md`.
2. **Story row component.** Put the story row (steps, tasks, plan review panel) in its own file or export it, with the `progress.ts` row parser, and keep `Progress.tsx` composable: ST-63 mounts an epics section above ST-52's flat list and passes the list minus the stories epics carry. One page, one row.
3. **`repo` validation.** `agents.progress.list` is an open read taking paths: refuse relative paths and paths with a `..` component, and state a cap on the number of repos and on the size of a `state.json` read. Today any caller can make the tool read `<any path>/.ctdd/stories/*/state.json` and return task notes (RG-ST52-1).
4. **In-flight worktrees (A-7).** Also scan `<repo>/.claude/worktrees/*/.ctdd/stories/*/state.json` for repo rows, latest modification time winning per story (as RG-ST52-2 already does for copies). Without it a story run by hand shows nothing until merge, the nominal case of an epic session.
5. **Name clash in the row.** `done` and `total` count tasks. ST-63 derives "story finished" (at least one step, all `validated`). If ST-52 prefers one truth, add a boolean `finished` to the row and ST-63 reads it instead (one function to change).
6. **Shared repo helper.** ST-52's Project home filters rows by the project's repos and ST-63 matches epic repos the same way: one `sameRepo(a, b)` (trim, trailing `/`) in `projects.ts`; whichever story merges first adds it.
7. **Store rows are not scoped to a repo.** A work item of another project named like a story id shows in the match; acceptable, worth one line in ST-52's ceilings.

## Recommendation
Return to the pilot with arbitrations A-7 and A-8 and the amended A-4 and A-6; proceed to phase 6 (skeleton) on PR 1 (T-1 to T-3), which depends on nothing. PR 2 and PR 3 start only when ST-52's server and interface PRs are merged.
