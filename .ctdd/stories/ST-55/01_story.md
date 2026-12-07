# Requirements: ST-55, Global memory

Sources: `.ctdd/cadre/04_plan.md` v4.3 (ST-55, "Knowledge screen" row); `.ctdd/stories/ST-45/01_story.md` US-10 (AC-10.4, AC-10.5); `02_specs.md` RG-26.7, RG-35.2, RG-35.6; `.ctdd/stories/ST-41/`, `ST-42/`, `ST-49/`; code read at `368db29`: `crates/memory/src/{record,key,ops}.rs`, `crates/cli/src/wiring/arbitre_memory.rs`, `crates/web/ui/src/{greyed.ts,screens/Knowledge.tsx}`. Written in English. Phase 1 applied by hand (the `story-writer` skill returns instructions only); business level, marked assumptions.

**Cycle: full.** The read rule decides who may read which scope: it is authorization (`project_of`, INV-178), and `crates/memory/src/*.rs` is a Full zone. The light cycle (`docs/decisions/light-cycle.md`) does not apply.

## Context

Memory belongs to one project (ST-41) and a launched session is bound to its own (ST-42). Two needs have no home: what holds across projects (the pilot's conventions, a lesson learned twice), and the pilot's own agent, which sits outside any project (AC-10.4) and must read project knowledge to give the big picture. ST-45 left the rule open (AC-10.5). Separately, the request panel cannot show what the project knows about the thing being decided: knowledge can be about a file or a session, not about a request.

## Target users

- **The pilot**: keeps notes that belong to no project, and sees on a request what is known about it.
- **The pilot's own agent** (chat outside any project, ST-50 and later): reads global notes and one project at a time.
- **A launched session**: bound to its project for writing; reads its project and the global scope; never another project.

## User Stories

### US-1 : A global scope beside the project scopes
**As** the pilot, **I want** notes that belong to no project, **so that** a convention or lesson is stated once and found everywhere I look.

**Acceptance Criteria:**
- [ ] AC-1.1 : A global scope exists per environment (employer, personal), with no declaration; every memory action (assert, classify, search, read, withdraw, restore) works on it as on a project scope, with the same vocabulary, attestations, freshness and contradictions.
- [ ] AC-1.2 : Global notes never appear in a project search and project notes never appear in a global search (one scope per query).
- [ ] AC-1.3 : The name `global` cannot be declared as a project.
- [ ] AC-1.4 : A global note can cite a file as `<repo>:<path>` of any declared repository of its environment; it can cite no session.
- [ ] AC-1.5 : An employer global note is never visible from the personal environment, nor the reverse.

**Cases:** Nominal: the pilot asserts a convention in the employer global scope, searches it, finds it. Edge: asserting globally about a repository that is in no project: accepted. Error: declaring a project named `global`: refused.

### US-2 : The cross-project read rule
**As** the pilot, **I want** only myself and my own agent to read beyond one project, one scope at a time, **so that** a launched session never learns what another project knows.

**Acceptance Criteria:**
- [ ] AC-2.1 : A launched session proven by its token reads its own project's scope and the global scope of its own environment; it writes only its own project's scope. Reading another project, or the global scope of the other environment, or writing global, is refused (`memory_scope_forbidden`).
- [ ] AC-2.2 : The pilot (interface) and the pilot's own agent can read and write the global scope and any project, naming exactly one scope per query.
- [ ] AC-2.3 : There is no query across scopes: no scope, or several scopes, in one query is refused with the list of scopes.
- [ ] AC-2.4 : A session that is not proven (CLI, unlaunched tool) keeps today's behaviour: it names a project; it may also name the global scope, as it may name any project.
- [ ] AC-2.5 : Each refusal states the scope the caller may use.

**Cases:** Denied: a launched session of project A writes global; reads project B: two refusals, nothing written or returned. Nominal: it reads global. Nominal: the pilot's agent searches B then global: two answers. Edge: a launched session whose repository belongs to no project: refused as today (`memory_no_project`).

### US-3 : From a request to the knowledge it concerns
**As** the pilot, **I want** a request to show the notes that concern it, **so that** I decide with what the project already knows.

**Acceptance Criteria:**
- [ ] AC-3.1 : A note can state that it concerns a gesture (a request or a plan item), by its id.
- [ ] AC-3.2 : A search "concerning this gesture" returns the notes linked to it, in the scope of the gesture's project, or the global scope of its environment when it has no project.
- [ ] AC-3.3 : The request panel lists those notes (statement, classes, state); when the catalogue lacks the memory actions it stays greyed.
- [ ] AC-3.4 : The "Knowledge" screen offers the global scope in its project choice.
- [ ] AC-3.5 : A gesture that is gone keeps its notes: the link is shown as dangling, never an error.

## Business rules

- A scope is a project or global, never two. The environment is copied at creation as today.
- The read rule widens a launched session by one read-only scope (global, own environment, decision A-2); it never lets it write global or read another project.
- Attribution of a gesture to its project is ST-49's, derived at reading; a link to a gesture is stored on the note, not on the gesture.

## Out of scope

- The "my agent" chat itself (ST-50, transport) and its cards; the overview stays grey for it.
- Reading several scopes in one query (rejected, AC-2.3). Per-project settings.

## Assumptions (settled by default in `arbitrations.md`)

A-1 global per environment, not one global; A-2 (decided by Quentin) launched sessions read global, read-only; A-3 a gesture without project links into global; A-4 the pilot's agent is the `assistant` author, no new credential.
