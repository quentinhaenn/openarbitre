# Requirements: ST-63, Epics and roadmap in the tool

Sources: `.ctdd/cadre/04_plan.md` "Plan v4.3: by epics" (epic 2, row ST-63; "Session rule": the main session reads epic sessions' state through the roadmap once this story ships); `docs/decisions/ST-39-chantier.md` (work items, the store ST-52 reads); `.ctdd/stories/ST-45/wireframe/README.md` journey 9; ST-52 "C-TDD progress and task status" (specified in parallel, consumed here, not re-specified); `crates/core/src/item.rs`, `crates/cli/src/wiring/agents_chantier.rs`, `crates/web/ui/src`. Written in English. Phases 1 to 4 applied by hand (the skills return instructions only; their rules were followed). Code read at `368db29`.

## Context

The plan is organised in epics, each carried by its own background session that spawns subagents per story. The pilot (and the main session) must see where every epic stands without asking: which stories belong to which epic, which milestone the epic reaches, and for each story its C-TDD phases and tasks. Today nothing in the tool knows what an epic is: work items (ST-39) are flat, the interface's Progress page is a placeholder, and the roadmap lives in `.ctdd/cadre/04_plan.md`, written by hand.

Rule of the story: **no manual entry**. The session that orchestrates an epic declares it, with its stories, when it opens it; the progress under each story is read from what the agents already write (work items of ST-39 through ST-52's reader). The pilot reads; the only pilot gesture is dropping a mistaken declaration (a button on the epic card).

## Target users

- **The pilot** (and the main session reading for him): one screen, project to epic to story to phases and tasks.
- **An orchestrating session**: declares its epic and stories in one call, from the CLI or the tool server, and can re-declare when its plan changes.

## User Stories

### US-1 : A session declares an epic and its stories
**As** an orchestrating session, **I want** to declare an epic (name, title, milestone, repository) with its ordered stories in one call, **so that** the roadmap exists without anyone typing it.

**Acceptance Criteria:**
- [ ] AC-1.1 : One call creates the epic with a title in plain words, a milestone, the repository it lands in and 1 to 30 stories, each an id and a title in plain words.
- [ ] AC-1.2 : Calling again with the same name replaces title, milestone and stories (the plan changed); the creation date stays. A declaration for a repository other than the stored one is refused.
- [ ] AC-1.3 : The call is offered to the tool server and the CLI, to any caller; the repository is always given, as an absolute path to an existing directory.
- [ ] AC-1.4 : A bad declaration (empty title, duplicate story id, 31 stories, unreadable name) is refused naming the field; nothing is written.

**Cases:**
- Nominal: epic session 2 declares `epic-2-orchestration`, milestone "Cockpit", stories ST-50, ST-51, ST-52, ST-63.
- Edge: ST-51 folds into ST-50: the session re-declares with three stories; the roadmap shows three.
- Edge: a session of another repository re-declares the epic: refused.

### US-2 : Each story shows its progress, wherever it runs
**As** the pilot, **I want** each story of an epic to show its phases and tasks, **so that** I see progress without opening files or sessions.

**Acceptance Criteria:**
- [ ] AC-2.1 : A story launched by OpenArbitre shows the progress of its work item. The work item of story `ST-63` is the one named `st-63`.
- [ ] AC-2.2 : A story not launched by OpenArbitre shows what ST-52 reads from its story files in the epic's repository (a story in progress in a worktree under `<repo>/.claude/worktrees` shows its phases live, ST-52's reader scanning it: `arbitrations.md` A-7 (b)).
- [ ] AC-2.3 : A story with neither shows "no progress yet" and stays in its place; it is never hidden.
- [ ] AC-2.4 : Each story says where its progress comes from (work item, story files, none). An epic shows how many of its stories are done and is done when all are.

**Cases:**
- Nominal: ST-52 launched through the tool: phases from its work item; ST-50 run by hand in a worktree: phases from `.ctdd/stories/ST-50/state.json`.
- Edge: a story is declared before any session starts on it: "no progress yet".

### US-3 : One roadmap screen, project to epic to story
**As** the pilot, **I want** the Progress page to group epics by project and list each epic's stories with their phases and tasks, **so that** the main session and I read one place.

**Acceptance Criteria:**
- [ ] AC-3.1 : Epics are grouped under their project (matched by repository in the interface); an epic of a repository no project owns, or that two projects claim, sits under "No project".
- [ ] AC-3.2 : An epic card shows title, milestone, "n of m stories done"; a story row shows its title, id, current phase, its phases as steps and its tasks (status and note) when it has any.
- [ ] AC-3.3 : No form, no edit field: with no epic the page says that orchestrating sessions declare them. The page is ST-52's Progress page: epics on top, the stories no epic carries below, one story row component.
- [ ] AC-3.4 : The page refreshes with the store like the other pages and is greyed when the service lacks the action.

### US-4 : The pilot drops a mistaken epic
**As** the pilot, **I want** to drop an epic declared by mistake, **so that** the roadmap stays true.

**Acceptance Criteria:**
- [ ] AC-4.1 : Dropping removes the declaration only; work items, stories and files are untouched. Only the pilot can drop, through a button with a confirmation on the epic card; the action is absent from what sessions are offered and from the CLI.
- [ ] AC-4.2 : An unknown name is refused as such.

## Out of scope
- Manual creation or editing of an epic or a story in the interface.
- Reading phases and tasks (ST-52); estimates, hours, burn-down, dates beyond the creation date.
- Ordering or dependencies between epics; a story belonging to two epics.
- A line in the launch message telling sessions to declare (touches `crates/agents/`; see `arbitrations.md` A-5).
- Epic entries on the project page and the overview (the Progress page only).
- Reading another repository's progress for an epic; a story's own worktree path in the declaration.

## Assumptions (marked)
- ST-52 as specified on `st-52/story`: open read `agents.progress.list` (`repo` paths in, one row per story out: `source`, `current`, `review`, `steps`, `tasks`, counts, `decision`, `unreadable`; store rows win). This story calls its in-process core once per list (`03_archi.md`) and re-reads ST-52's merged shape before PR 2.
- A work item is named after the lower-cased story id (`ST-63` gives `st-63`): the convention the orchestrating sessions already follow for worktree names; `arbitrations.md` A-2.
