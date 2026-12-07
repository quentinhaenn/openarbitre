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

### US-4 : Match the frozen frames (added for PR 2, ST-45 wireframe journeys 6, 9 and frame 01b)
**As** the pilot, **I want** the Progress screen and the plan review to look like the frozen frames, **so that** I follow the project at a glance.

- [ ] AC-4.1 (09.2) : Each story shows its kind of code (Critical / Normal / Generic, the strongest zone of its `zones.toml`) and its steps as eight numbered columns 1 to 8, in one of six states: done, in progress, waiting for you, not started, skipped, not required. A step skipped with the reason "not required", or a step the story's cycle does not have (light cycle, store cycle), is "not required" (dashed).
- [ ] AC-4.2 (09.1) : A strip lists the stories whose plan waits for the pilot.
- [ ] AC-4.3 (06.2, 06.4) : The plan review shows effort, delivery and what to watch from the optional `plan` keys of `state.json`, and the tasks under the header "Planned PR n of m: T-a to T-b".
- [ ] AC-4.4 (06.3) : A plan waiting for review is also an entry "Review the plan" in the project's Needs you list, opening the panel.
- [ ] AC-4.5 (06.3) : Approve and Request changes are disabled, with a message, while the presence window is closed; Request changes says no note is sent yet.
- [ ] AC-4.6 (01b) : The project home shows the stories of its repositories (repo stories read from them, store stories whose repository is one of them).
- [ ] AC-4.7 : openarbitre itself (no store work item) shows its stories from its repository's `.ctdd/stories/*/state.json` and worktrees.

## Out of scope (stated)
- The "Pull request" column of frame 09.2 and "Open PR #n" of the strip: needs a forge read (ST-53).
- Roadmap and epics (ST-63).
- Writing task status from the interface: agents write it, the pilot only reads.
- A note typed with "Request changes" if no existing field can carry it (arbitration A-3).
