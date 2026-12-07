# Requirements: ST-70, Session states as the wireframe lists them

Sources: issue #197; drift audit item 1.6 (`.claude/epics/audit-drift-2026-12-07.md`, main checkout); wireframe `.ctdd/stories/ST-45/wireframe/README.md` journey 3 (03a, the closed list of states), 01b (session chips), `jargon.md` (idle, silent, waiting for permission), `notifications.md` (kinds 2, 6, 7 read these states); code read at `8b3341d`: `crates/agents/src/session.rs` (`State`), `launcher.rs`, `adapters/claude_code.rs`, `crates/cli/src/wiring/{agents,agents_session}.rs`, `crates/web/ui/src/{model,orchestrator}.ts`, `screens/Sessions.tsx`. Written in English.

## Context

The wireframe closes the list of session states: working, waiting for your permission, waiting for your answer, silent, idle, finished (frame 03a, marker 1). The Sessions panel filters on them: **All, Waiting for you, Working, Silent, Idle or finished**, with a count each. The server knows six other words (`active`, `waiting_permission`, `inactive`, `stopped`, `not_found`, `unknown`, `session.rs`). "Waiting for your answer" and "silent" exist nowhere, the screen has four filters, and the plan has no story for them. They are also the source of three notifications (a session waits for you, went silent, went idle), which is why this is a story and not a label fix.

The server states describe what the tool reports about the process. The wireframe states describe what the pilot has to do. The gap is two facts OpenArbitre already holds or can read: **a request the session deposited and nobody answered**, and **the age of the session's last sign of life**.

## Target users

- **The pilot**: sees on one screen which sessions need an answer, which are stuck, which can be cleaned up, without opening each one.
- **A later notification story**: reads the same states instead of re-deriving them.

## User Stories

### US-1 : One word per session, from the closed list
**As** the pilot, **I want** each session shown in exactly one of the wireframe's states, **so that** I read the list the way the wireframe draws it.

**Acceptance Criteria:**
- [ ] AC-1.1 : `agents.session.list` gives each session a `shown` word from a closed list: `working`, `waiting_permission`, `waiting_answer`, `silent`, `idle`, `finished`, plus `not_found` and `unknown` (kept apart on purpose, arbitration A-4). The existing `state` field is unchanged.
- [ ] AC-1.2 : `shown` is computed at list time from stored facts and one read; no new stored field, no new record.
- [ ] AC-1.3 : A session that ended (`stopped`, `not_found`) or whose state is `unknown` is never shown as waiting or silent, whatever else is pending.

### US-2 : Waiting for your answer
**As** the pilot, **I want** a session that asked me something and got no answer to say so, **so that** I answer it instead of letting it wait.

**Acceptance Criteria:**
- [ ] AC-2.1 : A live session is `waiting_answer` while a request it deposited is pending for the pilot and is a decision or a by-hand step; a pending authorization request shows `waiting_permission` (arbitration A-2).
- [ ] AC-2.2 : "Pending" = the item is active, addressed to the pilot, not authorized yet, and deposited by a session proven by its token (a claimed id alone counts for nothing). A request answered, refused, sent back to the agent, done or deleted no longer counts, and the word drops on the next read.
- [ ] AC-2.3 : The tool's own permission prompt keeps showing `waiting_permission`, as today.

### US-3 : Silent
**As** the pilot, **I want** a session that should be working but shows no sign of life to be marked silent, **so that** I notice a stuck session.

**Acceptance Criteria:**
- [ ] AC-3.1 : A session whose state is `active` and whose last sign of life is older than 30 minutes (strict) is `silent`, and the list says for how long (`silent_secs`).
- [ ] AC-3.2 : The last sign of life is read from the tool's conversation transcripts (the latest write time of the session's own and its sub-agents'), through the launcher port, fail-soft: when it cannot be read, the session is never called silent (arbitration A-1).
- [ ] AC-3.3 : An idle session is `idle`, never silent; a session waiting for you is never silent.

### US-4 : The Sessions screen as drawn
**As** the pilot, **I want** the five filters and counts of frame 03a, **so that** "Waiting for you 3" is one click.

**Acceptance Criteria:**
- [ ] AC-4.1 : Filters: All, Waiting for you (permission and answer), Working, Silent, Idle or finished (idle, finished, not found, unknown), each with its count; the row badge and the dot use `shown`.
- [ ] AC-4.2 : The sessions list of the project home (01b) uses the same words (it shares the Sessions row; the chip strip of frame 01b does not exist in the interface yet and is not built here).
- [ ] AC-4.3 : Against a server without `shown`, the screen falls back to the `state` words (the interface may ship before the server).

## Business rules
- The closed list is the wireframe's; nothing else is invented. `not_found` and `unknown` are the two server facts the list cannot name (A-4).
- Read-only: nothing here writes, authorizes or stops a session; no authorization decision reads `shown`.
- The 30 minutes come from the wireframe (jargon, notifications); a setting for them is not built (A-3).

## Out of scope
- Notifications (kinds 2, 6, 7): they will read `shown`; story to create (audit 1.5).
- "Sessions on the limit", the cleaning button, the terminal (ST-51), the launch form's role list.
- The orchestrator line (`agents.orchestrator.list` keeps its `state` words, A-5).
- Storing a state history or "since when".

## Sizing
M (about 4 h human scale, 2 PRs). Full cycle, see `03_archi.md` "Cycle".
