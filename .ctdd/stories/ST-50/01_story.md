# Requirements: ST-50, Orchestrator per project and its chat

Sources: `.ctdd/cadre/04_plan.md` v4.3, epic 2, sheet "ST-50: orchestrator per project and its chat" (L, arbitration strong, ≈ 4 h) and PL-17 (ST-51 as its own story); wireframe `.ctdd/stories/ST-45/wireframe/README.md` journeys 01a (project cards: orchestrator line), 01b (project home: sections 1 and 2) and 03a (Sessions: message box, terminal); `.ctdd/stories/ST-38b/` on the branch `origin/st-38b/story` (PR #156; its code is on the stacked branches `origin/st-38b/pr1`, `pr2`, `pr3`, none merged): `agents.session.send`, `agents.push.list`, roles, resume, the pilot's free text pushed to an idle or stopped session; ST-38b `03_archi.md` "For the next readers (ST-50)"; `docs/decisions/ST-39-chantier.md` (work item record, launch lock, cap per work item); `docs/decisions/ST-49-project.md` (project derived at reading). Code read at `368db29`. Written in English. Phase 1 applied by hand: the `story-writer` skill returned instructions only; its rules were followed (business level, explicit out of scope, marked assumptions).

## Context

Sessions run per work item. Nothing in OpenArbitre is "the agent of a project": the pilot who wants to ask "where are we on acme/bulq-app" or "start the review of ST-39" has to pick a session, or open a terminal. The wireframe shows the missing piece: each project home opens on **one line about its orchestrator** (what it does now, its state) and a **"Talk to it"** chat; the overview cards carry the same line; the Sessions screen has a message box per session.

ST-38b gives the transport (the pilot's free text is pushed to a session that is idle or stopped; the pilot reads the delivery state). It gives nothing to read **what a session says back**, nothing that **designates** a session as the orchestrator of a project, and nothing that keeps such a session **outside the per-work-item limit** or outside the cycle's phases (a session whose role is not a phase role is refused by the phase gate of ST-39). This story adds: the designation, the one-line state, the thread (both directions, kept), and the three screens.

The cross-project "my agent" chat (01a section 2) waits for ST-55 and is not built here. The terminal (03a, 01b) is ST-51.

## Target users

- **The pilot**: starts the orchestrator of a project once, sees in one line what it does, talks to it, reads its answers later, sends a one-off message to any session from the Sessions screen.
- **The orchestrator session**: knows it is the orchestrator of project P, tells the pilot what it is doing, answers in the thread, is woken by the pilot's messages.

## User Stories

### US-1 : One orchestrator per project
**As** the pilot, **I want** to start the orchestrator of a project and be sure there is only one, **so that** "the project's agent" is a single place and never competes with the stories for the session limit.

**Acceptance Criteria:**
- [ ] AC-1.1 : The pilot starts an orchestrator for a project (a project name and one of its repositories); the session gets the role `orchestrator` and is marked as the orchestrator of that project. No session can start one, and a plain launch with that role is refused.
- [ ] AC-1.2 : A project has at most one orchestrator session that is not returned. A second start is refused and names the existing one and its state; a stopped one is woken by a message, not duplicated.
- [ ] AC-1.3 : The orchestrator is outside the `N_sessions` limit of every work item and outside the cycle: it creates no work item, is gated by no phase, and a message to it is never refused for a phase or a cap of a story.
- [ ] AC-1.4 : It starts like any session otherwise: its own copy, the role's model and effort (ST-38b), the sandbox rules of ST-38b, the memory capability, and a first instruction that tells it its role and how to report.

**Cases:** nominal: start on a project with two repositories; edge: second start while the first is stopped; error: a session calls the start (not offered); error: a plain launch with role `orchestrator`; edge: a story at its cap, the orchestrator still starts.

### US-2 : What it does now, in one line
**As** the pilot, **I want** one line per project saying what its orchestrator does and in which state, **so that** I see the whole portfolio without opening anything.

**Acceptance Criteria:**
- [ ] AC-2.1 : For each project with an orchestrator, one read gives its state (the words of a session: working, idle, stopped, not found, unknown, waiting for permission), what it says it is doing, how old that statement is, the number of my messages it has not received, and its alert.
- [ ] AC-2.2 : "What it does" is the orchestrator's own statement, set only by itself; it is shown only while the session is alive (a stopped session shows its state alone, never a stale activity).
- [ ] AC-2.3 : A project without orchestrator shows no line and an offer to start it.

**Cases:** nominal: working, "reviewing the plan of ST-39"; edge: stopped, statement kept but not shown; edge: never stated; edge: two messages pending.

### US-3 : A thread with the orchestrator
**As** the pilot, **I want** to write to the orchestrator and read its answers in one thread that is still there tomorrow, **so that** I can talk to a project like to a colleague.

**Acceptance Criteria:**
- [ ] AC-3.1 : My message goes to the orchestrator through the ST-38b free-text route; the thread shows it with its delivery state in words (waiting and why, delivered, failed), as soon as it is written.
- [ ] AC-3.2 : The orchestrator answers with an action of the module; the answer joins the thread. Only the orchestrator of project P can write in the thread of P.
- [ ] AC-3.3 : The thread is both directions, oldest first, the last messages by default, kept in the store: it survives a restart and a stopped, resumed or restarted orchestrator.
- [ ] AC-3.4 : The thread is the pilot's: a session never reads it (the orchestrator received my text by the push and keeps its own conversation).
- [ ] AC-3.5 : A message to an orchestrator that works waits until its turn ends (ST-38b); the thread says so. It is a stated property of the chat, not a failure.

**Cases:** nominal: send to an idle orchestrator, delivered, answer appears; edge: send while it works, "waiting: it is working", then delivered; edge: restart, the thread reads back; error: a session reads the thread; error: a session other than the orchestrator writes in it.

### US-4 : The screens
**As** the pilot, **I want** the orchestrator line and the chat where the wireframe puts them, **so that** the greyed parts of 01a, 01b and 03a become real.

**Acceptance Criteria:**
- [ ] AC-4.1 : Project home (01b): section 1 is the orchestrator line with "Talk to it" unfolding the thread, a text box and Send; with no orchestrator, "Start it". Section 2 lists the project's sessions with the orchestrator first, then the sessions it started, then the others.
- [ ] AC-4.2 : Overview (01a): each project card shows the orchestrator line.
- [ ] AC-4.3 : Sessions (03a): each session row has a message box (the ST-38b free text) with the delivery state of what was sent; the terminal stays greyed with its story (ST-51).
- [ ] AC-4.4 : Every part is reachable by keyboard; an action the server does not offer is shown greyed with its story, as in ST-45; the client derives nothing the server can state.

## Business rules

- A session is the orchestrator of a project only because the pilot started it as such; no session designates another.
- The orchestrator has no authority beyond any session: its requests are gestures, and the pilot gives every go (it does not merge or authorize).
- The pilot's words are not readable by sessions other than through the push they receive.
- The orchestrator's statements are text for the pilot; nothing in OpenArbitre acts on them.

## Out of scope

- The cross-project "my agent" chat and cross-project reads (ST-55, RG-26.7, AC-10.5).
- A terminal, a live view of the session, any transport better than stop-then-resume (ST-51 and the ST-38b watch item); see `arbitrations.md` A-1.
- The orchestrator's own behaviour (what it launches, how it runs the C-TDD cycle, the epics): its prompt says its role and how to report, nothing more; the "orchestre" skill and ST-52/ST-63 are the readers of that work.
- Starting an orchestrator automatically, restarting it after a crash, several orchestrators per project, an orchestrator without repository.
- "Answer with text" on a request (frame 01c, greyed `answerText`): stays greyed; it needs a gesture-level choice (ST-44), not this story.
- Retention or paging of the thread, notifications on a new answer (the bell is its own story).

## Hypotheses

- [HYPOTHESIS] ST-38b is merged as written (`agents.session.send`, `agents.push.list`, `Rec` fields `parent`, `model_source`, role declarations, the delivery tick); the plan notes which tasks wait for which PR.
- [HYPOTHESIS] A session reaches the module's actions through `arbitre mcp` with its token (ST-38a): `agents.orchestrator.say` is offered to it like `agents.gesture.deposit`.
- [HYPOTHESIS] The pilot's interface knows the project's repositories (`arbitre.project.list`), so it passes one to the start (`arbitrations.md` A-3).
- [HYPOTHESIS] Semi-trusted agents (as ST-38a): the guards stop mistakes, not a hostile session.

## Open questions

All in `arbitrations.md` (A-1 to A-5).
