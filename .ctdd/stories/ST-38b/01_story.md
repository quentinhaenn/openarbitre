# Requirements: ST-38b, Sessions: resume, one model per role, sandbox choice, pushed reply

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-38b (M, arbitration medium, 296 min), v4.2 (lane A; ST-50 and ST-43 depend on this story); frame `02_specs.md` SPEC-US-27 (RG-27.2, RG-27.3; INV-126, 127), SPEC-US-30 (RG-30.1 to 30.4, 30.6; INV-136 to 139, 141; RG-30.5 out of V1), RG-25.14 (INV-165), RG-25.6 (delivery by `send_reply`; PROP-33), AMB-31; `03_archi.md` (A-5, store layout `agents/role`); `05b_da_specs_v4.md`; spike `.ctdd/spikes/S7.md` and `.ctdd/stories/ST-38a/s7_replay.md`, replayed again today (`03_archi.md`, "Claude Code facts"); `.ctdd/stories/ST-38a/` (sessions, launcher), `.ctdd/stories/ST-39/` (phase check at launch). Code read at `e8bad62`. Written in English. Phase 1 applied by hand: the `story-writer` skill returned instructions only; its rules were followed (business level, explicit out of scope, marked assumptions).

## Context

OpenArbitre starts and watches agent sessions (ST-38a) and holds each work item to its phases (ST-39). Four gaps remain. A machine restart or a stopped session loses the thread: the resumed conversation gets a new identity in the tool and nobody knows it is the same work. Every launch picks its own model, so cost and quality drift and nothing shows when a session runs another model than the one meant for its role. The sandbox is a launch parameter but a session started by a sandboxed session does not inherit the choice. And the pilot's answers (a go, a chosen option, a note sent back) reach a session only if that session thinks to ask; a session that finished its turn never learns. This story closes the four: resume with a link, one declaration per role, a sandbox that follows the parent, and the pilot's reply pushed to the one session that carries the gesture, whenever the tool allows it without interrupting work.

The story is built to be used later: the orchestrator chat (ST-50) sends text to a session through the push route and gives its session a role; the limits view (ST-43) reads the role declarations.

## Target users

- **The pilot**: declares a model once per role, resumes a stopped session, attaches a session the tool resumed elsewhere, answers a gesture and trusts the answer reaches its session, asks "where were we" after a restart.
- **An agent session**: is woken by the answer to its gesture; is launched with the model of its role; may start another session that keeps its sandbox.

## User Stories

### US-1 : One model per role, declared once
**As** the pilot, **I want** each role to carry one model and one effort, **so that** every session of that role starts with them and I see when one does not run what was meant.

**Acceptance Criteria:**
- [ ] AC-1.1 : The pilot declares `(model, effort)` for a role; one declaration per role; changing it is a pilot action absent from what sessions are offered. A session cannot declare or change one.
- [ ] AC-1.2 : A launch gives the session the model of its role. There is no model setting on the launch itself.
- [ ] AC-1.3 : A launch may adjust the effort for that task; the role's declaration does not change.
- [ ] AC-1.4 : A launch for a role with no declaration uses the tool's own default, says so on the session ("tool default"), and warns the pilot.
- [ ] AC-1.5 : When the model a session really runs is known and differs from the one assigned, the session is flagged with both and the pilot is alerted once. Unknown stays unknown, never flagged.
- [ ] AC-1.6 : The roles and their declarations are readable by anyone (the limits view and the orchestrator need them).

**Cases:** nominal: reviewer declared "sonnet, high", a reviewer launch passes both; edge: effort "max" for one launch, declaration still "high"; error: a session tries to declare a role (the action is not offered); edge: role never declared.

### US-2 : A resumed session is the same session
**As** the pilot, **I want** a stopped session, or one the tool lost, to continue under the same identity, **so that** its gestures, work item and replies stay attached.

**Acceptance Criteria:**
- [ ] AC-2.1 : Resuming a stopped session starts the tool's conversation again in the same working copy; the session keeps its id, gestures and work item. If the tool gives the resumed conversation a new reference, the link (old, new) is recorded.
- [ ] AC-2.2 : A session that is running, idle or of unknown state is never resumed (the tool would start a copy beside the live one). The refusal says why.
- [ ] AC-2.3 : Resuming obeys the same limits as a launch: the live-session cap of the work item and, for a work item with stored phases, the role being allowed in the current phase.
- [ ] AC-2.4 : When the tool resumed a session without OpenArbitre (no link), the old session shows "introuvable" (existing alert), its gestures are kept, and the pilot attaches the tool's new reference to it. Candidates are the tool's sessions running in that session's working copy that no OpenArbitre session claims.
- [ ] AC-2.5 : Replies not yet delivered to a session are delivered once it is reachable again, after a resume or an attachment.

**Cases:** nominal: restart, resume, same id, two gestures still attached; edge: the tool answers with a copy, link recorded; error: resume of a session that runs; edge: attach to a reference already claimed (refused).

### US-3 : The pilot's answer reaches the session that asked
**As** the pilot, **I want** my answer to a gesture pushed to the session that deposited it, **so that** it does not wait for the session to ask.

**Acceptance Criteria:**
- [ ] AC-3.1 : A go, a chosen option, or a note sent back, on a gesture deposited by a started session, is queued for that session and for no other.
- [ ] AC-3.2 : A queued answer is delivered when the session is stopped, or idle (its turn finished): never while it works, waits for a permission, or is of unknown state. Delivery never interrupts a turn.
- [ ] AC-3.3 : The session reads the pushed text and can read the same answer through the existing read route (`agents reply`); the push is a notice, not a second truth.
- [ ] AC-3.4 : A queued answer not delivered after ten minutes raises one alert on the session; a delivery that keeps failing stops after five tries and says so. The read route is available throughout.
- [ ] AC-3.5 : If the execution tool cannot push, nothing is queued and the read route stays the only one, as today.
- [ ] AC-3.6 : The pilot can send free text to one session through the same route (the orchestrator chat will use it); it is a pilot action.

**Cases:** nominal: idle session, go given, session woken with the notice; edge: session busy, answer waits then arrives; error: two sessions, answer to A never reaches B; edge: no capability, no queue.

### US-4 : Sandbox follows the session that starts another
**As** the pilot, **I want** a session started by a sandboxed session to be sandboxed too by default, **so that** I do not rely on every agent remembering.

**Acceptance Criteria:**
- [ ] AC-4.1 : A launch with no sandbox choice, made by a proven session, takes that session's choice; made by anyone else, the pilot's default. An explicit choice still counts; a sandboxed session cannot start an unsandboxed one (existing).
- [ ] AC-4.2 : The session shows its sandbox choice and its parent. A sandbox requested of a tool that cannot restrict is refused (existing, kept).

### US-5 : Where were we
**As** the pilot, **I want** one question after a restart that lists what is still alive, **so that** I resume without reading every pile.

**Acceptance Criteria:**
- [ ] AC-5.1 : "Where were we" returns every item that is active or of unknown status, the ones waiting for the pilot first, and no item that is done or deleted. Available on every surface.
- [ ] AC-5.2 : After a restart (the process gone, the store kept) the sessions, their last known state, their links and the queued answers are all still there.

## Business rules

- A session's identity is OpenArbitre's, not the tool's reference: gestures and work item follow the identity; the tool reference may change.
- The pilot alone changes a role declaration and attaches a session; any caller may resume within the limits; no session can push text to another (only the pilot's free text, and the pilot's answers).
- A push never interrupts work and never wakes a session the cycle would not allow to be launched.

## Out of scope

- Several providers and the user's own keys (RG-30.5, after V1). Fallback models and limits (ST-43). Orchestrator role, its chat and its exemption from the cap (ST-50).
- Reading the text a session writes back, and any terminal (ST-50, ST-51). Pushing to a session that is running or waiting for a permission (the tool offers no path, `03_archi.md`); answering a permission from the interface.
- A screen for roles or for attaching (interface stories); here, the actions they will call.
- Resuming a session another way than by the tool's own resume (no replay of a transcript). Automatic linking by name or by directory.
- Deleting a role declaration (an undeclared role is the default case).

## Hypotheses

- [HYPOTHESIS] `claude --bg --resume <id> <text>` on a stopped session wakes it under the same reference with its saved options (S7 measured it on 2.1.337); the local contract run (`arbitrations.md` A-6) confirms it on the version in use, and the branch on "a copy" is built from the S7 note text.
- [HYPOTHESIS] The tool keeps writing each conversation's model into its transcript (`message.model`), at a path found by the conversation id. An undocumented source: it fails soft to "unknown".
- [HYPOTHESIS] A session started before this story keeps its stored `model` and is compared against it when not empty.
- [HYPOTHESIS] Semi-trusted agents (as ST-38a): the guards stop mistakes, not a hostile session.

## Open questions

All in `arbitrations.md` (A-1 to A-9).
