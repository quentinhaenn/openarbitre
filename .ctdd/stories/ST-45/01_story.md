# Requirements: ST-45, Pilot interface design

Sources: `.ctdd/cadre/recalibration_j1.md` ("Quentin's answers", Q-G5-1); user stories in `.ctdd/cadre/02_specs.md` (US numbers below); stories ST-33 to ST-37b and ST-44 (merged). Written in English. Phase 1 only: no code, no prototype yet.

## Context

The current PWA (`crates/web`, served by `arbitre serve`) works, but the pilot finds it very ugly, and its gestures unclear and imprecise. Rather than patch it, this story starts from the **needs** the interface must meet, confronts them with the pains of the current version, and ends with a **wireframe** the Leptos rewrite will follow. This story produces design, not product code.

## Target users

- **The pilot** (Quentin), alone, on a Mac or on a phone, on the local network. Often one glance between two other tasks (read the next gesture, decide, go back); longer sittings to plan the day or read the project.

## UX framing (from the ux-designer cadrage)

- **Context of use**: the interface is opened to be told what to do now; attention is short and interrupted. Phone in one hand is a first-class case, not a reduction of the desktop.
- **Key journeys** (to be drawn as wireframes): (1) open, see the one current gesture, understand it, authorize or refuse; (2) after go, follow the execution until its outcome; (3) see what a session is waiting for, answer it; (4) reorganize the day when deadlines slipped; (5) one-click merge with presence.
- **Context switches to hunt first**: leaving the interface to read a PR, a diff or a terminal; copy-pasting a command or an answer; retyping.
- **Hierarchy**: within 2 seconds the pilot sees the current gesture, its object, category and risk, and the two actions (authorize, refuse). Everything else is secondary or one tap away. Colour never carries meaning alone (symbol or word beside it).
- **States to design for every screen**: empty (nothing to do), loading, error, many items, stale data (source not reconciled, revision stale, session silent).
- **Plain language**: no internal terms (item, edge, lease, TBox) on screen; words are those of the pilot's day.

## User Stories

### US-1 : Know what to do now
**As** the pilot, **I want** the main screen to show the current gesture, one at a time, with my agents' expectations merged into my own pile, **so that** I never wonder what comes next.
**Needs covered**: US-6, US-34 (current gesture); US-21, US-24 (agent expectations in my pile); US-23 (pile reconciled with sources).
**Acceptance Criteria:**
- [ ] AC-1.1 : One gesture is shown as "the current one"; the rest of the pile is reachable but not competing for attention.
- [ ] AC-1.2 : A request from a session appears in the same pile as the pilot's own items, marked with its origin.
- [ ] AC-1.3 : A pile entry that no longer matches its source (PR merged, ticket closed) is shown as such, not as to-do.
- [ ] AC-1.4 : On a phone-sized screen, the current gesture and its actions fit without scrolling.

### US-2 : Decide fast and without ambiguity
**As** the pilot, **I want** to authorize, refuse or answer a gesture in one clear step, seeing exactly what I authorize, **so that** I cannot approve something I misread.
**Needs covered**: US-25 (presence window), US-22 (object, category, risk); ST-37 (follow execution and outcome).
**Acceptance Criteria:**
- [ ] AC-2.1 : Before go, the screen shows the exact object, its category and its risk level in plain words.
- [ ] AC-2.2 : Authorize, refuse and answer are three distinct, labelled actions; no action's meaning depends on a hidden gesture (swipe, long press) alone.
- [ ] AC-2.3 : Go always goes through the Touch ID presence window; no screen offers a way around it.
- [ ] AC-2.4 : After go, the screen shows "running", then success, failure or unknown, in plain words, without the pilot refreshing.

### US-3 : Steer agents
**As** the pilot, **I want** to see the real state of each session and act on it, **so that** I know which one waits for me.
**Needs covered**: US-26 (state incl. "waiting for permission", launch, stop); chat with a session (new; partly US-27); embedded terminal (new); US-31 (usage limits coming); US-28, US-32 (what each chantier created, its C-TDD cycle).
**Acceptance Criteria:**
- [ ] AC-3.1 : Each session shows one state among a closed list that includes "waiting for permission".
- [ ] AC-3.2 : A session can be launched and stopped from the interface.
- [ ] AC-3.3 : Chat and terminal exist in the wireframe as screens to come, with their entry point; they are not built in this story.
- [ ] AC-3.4 : Usage limits and chantier output are shown as secondary information, not on the main screen.

### US-4 : Organize work
**As** the pilot, **I want** to browse and reprioritize my whole pile and plan my day, **so that** a day derailed by slipping deadlines is quickly reorganized.
**Needs covered**: US-9 (browse and reprioritize); US-8 (daily load vs capacity); day planning with slipping deadlines (new emphasis); US-10, US-12 (items as calendar blocks, after V1); US-13 (week, after V1).
**Acceptance Criteria:**
- [ ] AC-4.1 : The wireframe shows the day's load against capacity and which items slipped from the previous day.
- [ ] AC-4.2 : Reordering an item is a precise, labelled gesture with a visible result (no drag-only interaction).
- [ ] AC-4.3 : Calendar blocks and week view are drawn as after-V1 screens, marked as such.

### US-5 : Understand the project
**As** the pilot, **I want** to search and read the shared memory and read the decisions of a change instead of its code, **so that** I review intent, not lines.
**Needs covered**: US-35; US-16, US-17 (decision diff).
**Acceptance Criteria:**
- [ ] AC-5.1 : A search field and a result page are drawn; a result opens the note in readable form.
- [ ] AC-5.2 : A change is shown as a list of decisions, each openable down to the code only on demand.

### US-6 : Settings and agent behaviour
**As** the pilot, **I want** to set critical targets, maximum execution time and model per role, and edit agent instructions and skills, **so that** I tune the system without a terminal.
**Needs covered**: US-30; edit CLAUDE.md / AGENTS.md, add or modify skills (new).
**Acceptance Criteria:**
- [ ] AC-6.1 : Settings are grouped by what they change, each with a plain-words effect.
- [ ] AC-6.2 : Editing an instruction file or a skill shows what it is and which sessions it affects; saving is explicit.

### US-7 : One-click gestures
**As** the pilot, **I want** to merge a PR, or open it to check how to merge, in one click, **so that** a routine gesture does not cost five steps.
**Needs covered**: one-click merge; one-click open PR; US-25. Decided by Quentin: two distinct gestures.
- (a) **Approve / merge a PR yourself**: a pilot-only action, one click while the presence window (ST-36) is open; Touch ID only when the window is closed; never Touch ID per merge. Reason: the route is on localhost, so without the presence check any local agent could call it.
- (b) **Hand the merge order to a subagent**: a gesture the subagent deposits, the pilot authorizes, the executor runs (ST-44 / ST-37 path).
**Acceptance Criteria:**
- [ ] AC-7.1 : Open-PR is a single tap from the gesture and opens the PR where it can be read.
- [ ] AC-7.2 : Merge or approve by the pilot is one click while the presence window is open; with the window closed, the click leads to Touch ID once, which opens the window; there is no Touch ID per merge and no path without the presence check.
- [ ] AC-7.3 : Handing the merge to a subagent shows as a deposited gesture in the pile, authorized like any other (US-2) and run by the executor.
- [ ] AC-7.4 : The screen shows what will be merged and into what before the click, and makes the two gestures (a) and (b) visibly distinct.

### US-8 : Notifications
**As** the pilot, **I want** to be told when I am named reviewer, a session waits for me or a run failed, **so that** I do not poll the interface.
**Acceptance Criteria:**
- [ ] AC-8.1 : The list of events that notify is closed and written in the wireframe.
- [ ] AC-8.2 : A notification leads to the exact gesture or session concerned.
- [ ] AC-8.3 : The pilot can silence a kind of notification.

### US-9 : Cross-cutting qualities
**As** the pilot, **I want** an interface usable on my phone, local first, in plain words, **so that** it is pleasant and unambiguous to use.
**Needs covered**: US-2, US-1.
**Acceptance Criteria:**
- [ ] AC-9.1 : Every wireframe has a desktop layout. The phone layout is a separate story (Quentin, 2026-12-06).
- [ ] AC-9.2 : Every screen works with the data on this machine; none requires an outside service to display.
- [ ] AC-9.3 : A list of current wording that is jargon or ambiguous, with the plain replacement, is part of the deliverable.

### US-10 : See projects apart, live
**As** the pilot, **I want** to see live which project each item, gesture and session belongs to, and open the knowledge of a project in one step, **so that** I never mix two projects and I check what a project knows before deciding.
**Needs covered**: US-35 (scope per project), US-26 (sessions per chantier); new emphasis from Quentin (2026-12-06).
**Acceptance Criteria:**
- [ ] AC-10.1 : Every item, gesture and session drawn carries its project, visible without opening it; the pile can be narrowed to one project.
- [ ] AC-10.2 : From any item or gesture, one action opens the shared memory of its project, already scoped to it.
- [ ] AC-10.3 : The separation updates live (a new session or gesture appears under its project without reload).

- [ ] AC-10.4 : Work outside any project has its place: a plain chat with the pilot's own agent, not tied to a project, which can read the knowledge of every project. It is the entry point of the big-picture view of the work in progress everywhere.
- [ ] AC-10.5 (to settle at specs): reading every project's knowledge conflicts with scope isolation (ST-41: a search never returns another scope; cross-project reading needs RG-26.7). Expected rule: only the pilot's own agent reads across projects, one explicit scope per query, never a launched session.

## Core of the main screen

Groups 1 and 2 (US-1, US-2) are the **core of the main screen**: current gesture, decision, follow-up of the execution. The other groups hang off it (navigation, secondary panels), never in front of it.

## Backend today versus new backend stories

| Need | Backend today |
|---|---|
| Current gesture, ordered pile (US-6, US-34) | Exists (ST-06, ST-36). |
| Agent expectations in the pile (US-21, US-24) | Exists: sessions deposit gestures (ST-33, ST-44). |
| Reconciled pile (US-23) | Exists (ST-34). |
| Authorize, refuse, answer, presence window (US-25, US-22) | Exists (ST-36, ST-44). |
| Execution and outcome (ST-37) | Exists (ST-37, ST-37b). |
| Session state, launch, stop (US-26) | New: ST-38a. |
| Chat with a session | New backend: ST-38b covers only the pushed reply; a chat needs its own story. |
| Embedded terminal | New: no story yet. |
| Usage limits (US-31) | New: ST-43, after ST-38b. |
| Chantier output and C-TDD cycle (US-28, US-32) | New: ST-39. |
| Browse and reprioritize the pile (US-9) | Partly: pile read exists; reprioritize actions to verify at specs. |
| Daily load, day planning, slipping deadlines | Partly: item planning fields (ST-05); day reorganization is new. |
| Calendar blocks, week (US-10, US-12, US-13) | New, after V1. |
| Shared memory (US-35) | New: ST-41, ST-42. |
| Decision diff (US-16, US-17) | New (the diff crate checks import boundaries only). |
| Settings (US-30) | Partly: `settings set` exists; critical targets and model per role come with ST-38b / ST-42. |
| Edit CLAUDE.md, AGENTS.md, skills | New: no story yet. |
| One-click merge | Partly: execution and forge port exist; the PR link on a gesture is to verify. |
| Notifications | New: no story yet (reviewer-named needs a source reading). |
| Projects apart, live; project knowledge in one step (US-10) | Partly: memory is scoped per project (ST-41, `project` written by a pilot-only action); a project on items and sessions and a live view to verify at specs. Out-of-project chat with cross-project reading: new (chat story, plus RG-26.7). |

Each "New" row becomes a backend story only when its screen is kept after the wireframe; ST-45 opens none.

## Method: one throwaway iteration

1. Framing (this story, then the usual specs by the pilot and agents).
2. One iteration on a **throwaway local interface** (Vite) calling the real `arbitre serve` API; screens without a backend are static. It is **never merged**.
3. **Deliverable: a wireframe, kept in `.ctdd/stories/ST-45/`** (phone and desktop). The prototype is deleted.
4. The Leptos interface is rewritten afterwards from the wireframe, in its own stories.

## Hors-scope

- Any code merged in `crates/web`, any Leptos rewrite, any new backend endpoint.
- The V2 C-TDD interface embedding the Spec-NL compiler core (editing and reading `.law` and `.spec` files). Recorded only.
- Building chat and terminal (framed as screens to come).
- Visual identity beyond the wireframe (final colours, logo).

## Hypotheses

- [HYPOTHESIS] "Confront with current pains" means a short list of observed pains of the current screens, written by Quentin or gathered by using the current version, not an audit of the code.
- [HYPOTHESIS] The throwaway prototype targets phone and desktop browsers on the local network only.

## Open questions for Quentin

- **Q-ST45-1**: current pains, who lists them? Recommendation: Quentin dictates 5 to 10 in the order they hurt; an agent captures screenshots of the current screens to anchor them.
- **Q-ST45-2**: is the main screen one gesture at a time with the pile one swipe away, or the pile with the current gesture on top? Recommendation: one gesture, pile behind a clearly labelled entry; test both in the prototype.
- **Q-ST45-3**: must the reorganization of a derailed day (US-4) be on the main screen or a separate "plan" screen? Recommendation: separate screen, with a banner on the main screen when items slipped.
- **Q-ST45-4**: notifications on a phone: local-network page only, or push when the page is closed? Recommendation: in-page and browser notifications first; push is a new story.
- **Q-ST45-5**: editing CLAUDE.md, AGENTS.md and skills in the interface: edit in place, or open in the editor? Recommendation: wireframe "open in editor" first; in-place editing only if the iteration shows the need.
- **Q-ST45-6**: is a wireframe on screenshots plus annotations enough, or do you want a clickable one? Recommendation: annotated screenshots of the prototype, phone and desktop, one per key journey.

## Quentin's answers (2026-12-06)

- **Q-ST45-1**: yes. Quentin dictates 5 to 10 pains; an agent captures screenshots to anchor them.
- **Q-ST45-2**: the main screen shows the **top 4 to 5 gestures**, the most urgent / best scored first. Not a single gesture, not the whole pile.
- **Q-ST45-3**: day reorganization lives in a separate **calendar view**.
- **Q-ST45-4**: yes. In-page and browser notifications first; push is a new story.
- **Q-ST45-5**: no. Quentin has no local editor: CLAUDE.md, AGENTS.md and skills are **edited in the interface**.
- **Q-ST45-6**: annotated screenshots, one per key journey, **desktop only**. The phone layout is a separate story.
- Merge in one click (US-7): two gestures, decided (pilot's own merge within the presence window; merge handed to a subagent through the gesture path).
