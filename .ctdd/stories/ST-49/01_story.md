# Requirements: ST-49, Project as a server notion

Sources: `.ctdd/cadre/04_plan.md` v4.2, "New server stories" (ST-49) and the rows of ST-50, ST-54, ST-55; "Greyed parts" (frames 01a, 01b sections 1 and 2); issue #125; `.ctdd/stories/ST-45/wireframe/README.md` (01a, 01b); `.ctdd/stories/ST-41/` and `ST-42/` (the `project` record, scopes, session binding); code read at `ae8c29c`: `crates/memory/src/{record,ops}.rs`, `crates/agents/src/{gesture,session}.rs`, `crates/cli/src/wiring/{agents,agents_session,agents_reply,arbitre_memory}.rs`, `crates/web/ui/src/`. Written in English. Phase 1 applied by hand: the `story-writer` skill returned instructions only; its rules were followed (business level, explicit out of scope, marked assumptions), in the ST-42 file layout.

## Context

The pilot works on several projects, each made of one or more repositories. Today the server knows a project only inside the memory (ST-41): a declared name, an environment and a list of repositories, used to scope knowledge. Requests, sessions and plan items know nothing about it, so the interface cannot group them: the overview cannot say which project needs the pilot, a project home cannot list its own sessions and requests, and the screens "Needs you" and "Sessions" say "not grouped by project yet". (The throwaway prototype guessed the project from the name of the working copy, `review_proto_v5.md` section 5; the React interface derives nothing and shows the lists flat.) This story makes the project one notion of the server, stated once, so every screen and the stories that follow (orchestrator, friction inbox, global memory) read the same answer.

## Target users

- **The pilot**: opens the overview to see which project needs a decision, opens a project to see its requests and sessions, and declares or edits a project.
- **An agent session**: sees only its own project's facts, never another project's.
- **The next stories** (ST-50 orchestrator per project, ST-54 friction inbox, ST-55 global memory): rely on the project notion without redefining it.

## User Stories

### US-1 : Which project does this request or session belong to?
**As** the pilot, **I want** each waiting request and each session to be attributed to one project by the server, **so that** no screen guesses it from a folder name.

**Acceptance Criteria:**
- [ ] AC-1.1 : A session belongs to the declared project that contains the repository it was launched on.
- [ ] AC-1.2 : A request deposited by a launched session that OpenArbitre can prove belongs to the project of that session's repository.
- [ ] AC-1.3 : A request deposited by anything else belongs to the project that contains the repository it names, and says it was attributed from what the depositor declared, not proven.
- [ ] AC-1.4 : A request or session whose repository belongs to no project is listed as "no project", never dropped and never attached to a project by name similarity.
- [ ] AC-1.5 : Every waiting request and every session appears under exactly one project or under "no project".
- [ ] AC-1.6 : When a repository moves from one project to another, its open requests and sessions appear under the new project at the next reading.

**Cases:**
- Nominal: a session on repository R of project A asks to merge; the request is under A, proven.
- Edge: an agent not launched by OpenArbitre deposits with repository R of A: under A, marked declared.
- Edge: the repository is written two ways (`/work/r` and `/work/r/`, or through a symlink): same project.

### US-2 : See every project at a glance
**As** the pilot, **I want** one reading that lists each project with what waits for me in it, **so that** the overview shows the projects that need me first.

**Acceptance Criteria:**
- [ ] AC-2.1 : For each declared project the pilot sees its name, environment, repositories, the number of requests waiting for the pilot, how many of them are on a critical target, and the sessions running and their number.
- [ ] AC-2.2 : "No project" is shown with the same counts when it is not empty.
- [ ] AC-2.3 : The counts equal the lists: the numbers of requests and sessions listed under a project are the numbers displayed.
- [ ] AC-2.4 : The totals over all projects and "no project" equal the totals of the existing lists (requests waiting, sessions).
- [ ] AC-2.5 : With no declared project, the reading says so and all requests and sessions are "no project".

**Cases:**
- Nominal: three projects, one with a critical request: its row says 1 critical.
- Edge: a project with no requests and no session shows zeros, not absent.

### US-3 : A project home that is real
**As** the pilot, **I want** the project page to list that project's requests (in my usual order) and sessions, **so that** I can decide without leaving the project.

**Acceptance Criteria:**
- [ ] AC-3.1 : A project's page shows its waiting requests in the same order as the pilot's list, and its sessions with their state.
- [ ] AC-3.2 : "Needs you" and "Sessions" can be filtered by project, and each row names its project when more than one exists.
- [ ] AC-3.3 : The side menu shows each project with its waiting count.
- [ ] AC-3.4 : The parts that need other stories (orchestrator line, story progress, "my agent") stay marked "Not implemented yet" with their story.
- [ ] AC-3.5 : The interface computes no attribution itself: it only filters and counts what the server states.

### US-4 : A session sees only its project
**As** the pilot, **I want** a launched session that reads the project overview to see only its own project, **so that** parallel work never learns about another project (or another environment).

**Acceptance Criteria:**
- [ ] AC-4.1 : A session OpenArbitre launched, proven by its token, gets only the row of its own project.
- [ ] AC-4.2 : It never sees "no project", other projects, nor their request ids.
- [ ] AC-4.3 : A session on a repository of no project gets an empty reading, with the reason.

## Business rules

- A repository belongs to at most one project (ST-41); so a request or a session has at most one project.
- The project of a request or session is derived at reading from its repository and the declared projects; it is never copied onto it. Moving a repository moves what points at it (decision D-5 of ST-42, kept).
- Attribution is for display and grouping only. It never authorizes anything: a request is authorized, refused or answered the same way whatever its project.
- A project is declared only by the pilot (ST-41, unchanged).
- Unknown is shown as unknown ("no project"), never guessed.

## Out of scope

- The orchestrator of a project and its chat (ST-50); story progress (ST-52); pull requests (ST-53); the cross-project "my agent" (ST-55).
- The friction inbox (ST-54) and the global memory scope (ST-55): this story only leaves room for them.
- Removing or renaming a project; a project typed by hand on a plan item. A work item with no request or session behind it (a task the pilot adds) has no project yet.
- A risk level "high" for a request (the server states only "critical" today).
- Per-project settings or limits.

## Assumptions

- [HYPOTHESIS] "Waiting for the pilot" means an active request addressed to the pilot, as the "Needs you" list shows today.
- [HYPOTHESIS] The pilot has a handful of projects and at most a few hundred open requests: one reading returns everything, no paging.
- [HYPOTHESIS] The repository entries of a project are clone paths as ST-42 documents (A-6); a plain name matches only by exact text.

## Open questions

See `arbitrations.md` (A-1 to A-8).
