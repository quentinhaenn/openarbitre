# Requirements: ST-52, C-TDD progress and task status

Sources: `.ctdd/cadre/04_plan.md` v4.3 "Plan v4.3: by epics", epic 2 (ST-52, lane A), PL-16; wireframe `.ctdd/stories/ST-45/wireframe/README.md` journeys 6 (`06-plan-review.png`) and 9 (`09-progress.png`); `docs/decisions/ST-39-chantier.md` (the store this reads); `AGENTS.md` ("Task status as you go"). Written in English. Phase 1 applied by hand, `story-writer` rules followed (business level, explicit out of scope).

## Context

Progress and the plan review are greyed in the interface (`GREYED.progress`, story ST-52). The pilot cannot see where a story stands (which of its steps are done, which waits for them, which tasks are done) and cannot answer a plan from the screen. The data exists: the work item store (ST-39) holds the phases of work launched by OpenArbitre; the implementing agent writes the `tasks` map in the story's `state.json`; this repository's own stories live only in `state.json` files. This story reads both through one reader and makes the plan review real.

## Target user

The pilot, following several stories at once from the Progress screen or a project home.

## User Stories

### US-1 : See where a story stands
**As** the pilot, **I want** every story with its steps and their state, **so that** I know what is done, running, waiting for me, or not started.

- [ ] AC-1.1 : Each story shows its steps in order, each `done`, `in progress`, `waiting for you` or `not started`.
- [ ] AC-1.2 : Stories launched by OpenArbitre (work item store) and stories of a project repository known only by their `state.json` appear in one list, without duplicates (the store wins).
- [ ] AC-1.3 : A story whose `state.json` or record cannot be read shows as unreadable; it never hides the others.
- [ ] AC-1.4 : A story that went through the recorded statuses of this repository (`done_pr1`, `passe_avec_reserves`) shows those steps as done, not as stuck; a `skipped` step shows as skipped (with its reason when the status carries one), and a story whose only open steps are skipped counts as finished (wireframe frame 09.2).
- [ ] AC-1.5 : A story of a project repository in progress in a worktree of that repository (`<repo>/.claude/worktrees/*`, as epic sessions work) shows its live steps and tasks; when the same story is in several places the most recently written file wins, and a story of the store wins over all of them (arbitration A-7, Quentin 2026-12-07).

### US-2 : See task status
**As** the pilot, **I want** the tasks of a story with the status their agent set, **so that** I follow the implementation without opening files.

- [ ] AC-2.1 : Each task shows its id, status (`todo`, `in progress`, `done`, `blocked`), its one-line note and the time it was set.
- [ ] AC-2.2 : A story shows its counts (done of total, blocked), computed by the screen from the tasks.
- [ ] AC-2.3 : A story with no `tasks` map shows no tasks and no error.

### US-3 : Review the plan before the build
**As** the pilot, **I want** to see a plan waiting for my review with its tasks, and to approve it or ask for changes, **so that** the build starts only on a plan I accepted.

- [ ] AC-3.1 : A story whose plan step waits for the pilot reads "plan waiting for your review" and lists its planned tasks, grouped by pull request when the plan says so.
- [ ] AC-3.2 : **Approve** answers the step (validate) and lets the next step start; it is a pilot action: it needs the open presence window (Touch ID, as every pilot action) but no go gesture and no production confirmation. Without the window the screen says to open it (arbitration A-6).
- [ ] AC-3.3 : **Request changes** sends the plan back for rework; it keeps the plan step current and the later steps closed.
- [ ] AC-3.4 : For a story known only by its `state.json` there is nothing to write: the review is shown, the buttons are absent, and the screen says where to answer.

## Out of scope (stated)
- "Effort, how it is delivered, what to watch" of frame 06 point 2: not in the `tasks` map; stays a stub.
- The step columns by kind of code (frame 09): stories show their own steps; "not required for this kind of code" waits for zone profiles.
- Roadmap and epics (ST-63), the "what waits for me" strip of the project (already real through Needs you).
- Writing task status from the interface: agents write it, the pilot only reads.
- A note typed with "Request changes" if no existing field can carry it (arbitration A-3).
