# Requirements: ST-71, My agent: the cross-project chat

Sources: issue #198; wireframe `.ctdd/stories/ST-45/wireframe/README.md` frame 01a item 2 and `01a-overview.png` (read: the "My agent" panel with its header text, one answer carrying a knowledge card chip, three suggestion chips, the box "Ask across all projects..."), `jargon.md` ("Knowledge", "Global", "orchestrator", "session"); `crates/web/ui/src/greyed.ts` entry `overview` ("My agent", story ST-71). Reused, merged: ST-50 (`.ctdd/stories/ST-50/`, `docs/decisions/ST-50-orchestrator.md`: one orchestrator session per label, `agents.orchestrator.{start,retire,say,list,thread}`, the pilot's side of a thread = ST-38b push records, `agents.session.send`); ST-55 (`.ctdd/stories/ST-55/`, `docs/decisions/ST-55-global-memory.md`: the global scope and the read rule `crates/memory/src/reach.rs`); ST-41 and ST-42 (notes, `arbitre.memory.{search,read}`). Code read at `8b3341d`. Written in English. Phase 1 applied by hand: the `story-writer` skill was not run as a separate pass; its rules were followed (business level, explicit out of scope, marked assumptions).

## Context

Today every agent in OpenArbitre belongs to a project: a story session works in one repository, an orchestrator runs one project (ST-50), and a session reads the memory of its own project plus the global notes only (ST-55). The pilot who wants to ask "what should I do first?", "can I deploy today?" or "does anything contradict between search-api and bulq-app?" has no one to ask: the questions cut across projects, and the knowledge to answer them is spread over several scopes the pilot would search one by one on the Knowledge screen.

The wireframe (frame 01a, item 2) puts the missing piece on the overview: a chat called **My agent**, "above the project orchestrators", not tied to a project. It reads every project's knowledge and the global notes, shows what it relied on as **cards**, and can pass a message to a project's orchestrator ("Tell the search-api orchestrator: 3 points is fine"). The overview shows it as a stub (`greyed.ts` `overview`).

ST-50 built the chat once: a designated session, a thread kept in the store, the pilot's messages pushed by the existing route, the session's answers by `say`. ST-55 built the cross-project rule for memory and left "the pilot's own agent" as the one caller allowed to read across projects (AC-10.5). This story adds no second chat: it designates one more session of the same kind, gives it the cross-project read the rule anticipated, lets its answers carry knowledge cards, and gives it a way to ask an orchestrator something that stays under the pilot's go.

## Target users

- **The pilot**: asks across projects, reads answers with their sources as cards, and with one click passes a proposed message to an orchestrator.
- **My agent (a session)**: knows it belongs to no project, reads any one scope per call, answers with `say` and cites the notes it used, proposes messages for orchestrators.

## User Stories

### US-1 : One agent that belongs to no project
**As** the pilot, **I want** to start "my agent" once and talk to it from the overview, **so that** I have one place to ask across projects, in the chat I already use for orchestrators.

**Acceptance Criteria:**
- [ ] AC-1.1 : The pilot starts my agent (a repository to work in is chosen at the start); the session is an orchestrator of the reserved label `my:agent`, which no declared project can carry. At most one is not returned; a second start is refused naming the first (ST-50's one-per-label rule); retire frees it.
- [ ] AC-1.2 : It is outside the per-work-item cap and the cycle, as every orchestrator (ST-50), and it cannot deposit a merge request (ST-50's refusal covers it).
- [ ] AC-1.3 : Its first instruction says what it is (the pilot's agent, no project), that it reads the memory scope by scope, cites what it relied on, proposes messages for orchestrators and never sends them itself, asks decisions through gestures, never merges or authorizes.
- [ ] AC-1.4 : The overview shows the My agent panel where frame 01a puts it: header text, the thread, three suggestion chips, the box "Ask across all projects...", one line of its state and what it does. Without a started agent the panel offers "Start my agent".
- [ ] AC-1.5 : The thread is ST-50's: both directions, kept, a message to a working agent waits and the panel says so; it survives stop, restart and retire.

**Cases:** nominal: start, ask, read the answer; edge: second start, stopped agent woken by a message; error: a project named like the label; edge: no repository declared.

### US-2 : It reads every project's knowledge, and writes none
**As** the pilot, **I want** my agent to read any project's notes and the global notes, **so that** one question gets an answer built from all of them, without my agent being able to change a note.

**Acceptance Criteria:**
- [ ] AC-2.1 : My agent reads the memory of any declared project and the global scope of either environment, one scope per call (ST-55's rule for "the pilot's agent": results never mix scopes).
- [ ] AC-2.2 : It writes no note in any scope: asserts, classifications, withdrawals and restores are refused with the existing `memory_scope_forbidden`.
- [ ] AC-2.3 : It can list the declared projects (it needs their names to read them).
- [ ] AC-2.4 : Every other session keeps ST-55's rule unchanged: its own project and the global scope of its environment, nothing else. A session cannot become my agent by itself (the designation is the pilot's start, ST-50).

**Cases:** nominal: search project A, then B, then `global:employer`; error: assert in any scope; error: a story session reads project B (still refused); edge: my agent's repository belongs to no declared project.

### US-3 : Answers with cards
**As** the pilot, **I want** every fact in an answer to point at the note it comes from, **so that** I can check it and my agent cannot misquote a note.

**Acceptance Criteria:**
- [ ] AC-3.1 : An answer can carry a few knowledge references (a scope and a note id). The panel shows each as a card chip under the answer, as in the wireframe.
- [ ] AC-3.2 : A chip opens the note as memory states it (statement, kinds, "last confirmed by"), read from memory when shown, never the agent's paraphrase. A note that cannot be read (withdrawn, wrong id, wrong scope) shows "This note is not available" and nothing else.
- [ ] AC-3.3 : A chip grants nothing: the card is shown to the pilot, who may read any scope.

**Cases:** nominal: one global card; edge: a reference to a withdrawn note; edge: an invented id; edge: five cards.

### US-4 : Pass a message to a project's orchestrator, under the pilot's go
**As** the pilot, **I want** my agent to propose a message for a project's orchestrator and send it with one click from me, **so that** I can say "tell search-api that 3 points is fine" without leaving the overview, and no agent writes to another session behind my back.

**Acceptance Criteria:**
- [ ] AC-4.1 : My agent can attach to an answer one proposed message for one project's orchestrator. The panel shows it as a card: the project, the exact text, and **Pass it**.
- [ ] AC-4.2 : **Pass it** is a pilot action (Touch ID window open, as ST-50's Send): the text sent is exactly the text on the card; it reaches the orchestrator as a pilot message (same push, same delivery rules) marked "via my agent"; it is sent once.
- [ ] AC-4.3 : The card then says where the message stands in words (waiting and why, delivered, failed), like a chat message. A project without a live orchestrator cannot be passed to: the refusal says so.
- [ ] AC-4.4 : No session, my agent included, writes a message to another session itself. [ASSUMPTION, `arbitrations.md` A-2: the pilot's click is kept]

**Cases:** nominal: propose, pass, delivered; edge: pass twice; edge: the orchestrator was retired meanwhile; edge: window closed; error: a story session proposes a message.

## Business rules

- My agent has no authority beyond any session: its requests are gestures and the pilot gives every go (ST-50).
- Its read rights are the pilot's own, read-only; it is the one session allowed to read across projects (AC-10.5).
- The pilot's words are not readable by other sessions (ST-50 `thread_forbidden`): my agent reads memory and the orchestrator list, not the project threads.
- A message to an orchestrator leaves only with a pilot action; what the pilot saw is what is sent.

## Out of scope

- Reading project threads, requests, sessions or PRs by my agent (it reads knowledge and the orchestrator list; wider reads are another story).
- Writing knowledge from my agent, a "remember this" gesture, any write to a note (ST-41/42/55 write rules unchanged).
- A terminal or live view (ST-51), a transport better than stop-then-resume (ST-50 A-1), notifications on a new answer.
- Several my agents, one per environment, automatic start.
- Search across scopes in one call, or a new memory action (ST-55 keeps one scope per call).
- The other parts of the overview (numbers, pull requests ST-53, today's load).

## Hypotheses

- [HYPOTHESIS] My agent reaches the module's actions and `arbitre.memory.*` through `arbitre mcp` with its token, like any launched session (ST-38a, ST-42 RG-ST42-4.3).
- [HYPOTHESIS] The pilot's interface reads any scope with `arbitre.memory.read` (an unbound caller, ST-55 RG-ST55-2.1).
- [HYPOTHESIS] Semi-trusted agents (as ST-38a, ST-50): the guards stop mistakes and prompt-injected instructions from reaching other sessions without the pilot, not a hostile session.

## Open questions

All in `arbitrations.md` (A-1 to A-4). A-1 (the cross-project read rule) and A-2 (direct pass) are security decisions.
