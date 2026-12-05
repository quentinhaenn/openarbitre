# Requirements: ST-44, Pilot actions on gestures and return to the session

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-44 (and F-1, F-7, PL-14); `01_story.md` US-24, US-25 (AC-24.4, AC-25.6), pain point 12, and every "Arbitrages de Quentin" section; `02_specs.md` SPEC-US-24/25 (RG-24.4, RG-25.2, 25.4, 25.6, 25.8, 25.9, 25.12, 25.13), RG-20.7, RG-21.10; `05b_da_specs_v4.md` (threat model, "first answer wins", "stale go: the session re-deposits from its new head"); merged foundation ST-A1 (`pilot_only`, `arbitre.item.done|reopen|choose`, caller identity), ST-33 (gesture deposit); spike S7 (`.ctdd/spikes/S7.md`: a reply reaches only an idle or stopped session, so the pull channel is this story). Written in English as of ST-02.

## Context

An agent deposits a gesture, then waits for the pilot: a go on a command, a step done by hand, a choice between options. Today the pilot's answer reaches the session only if Quentin copies it back by hand, and a session never learns that its go went stale because it kept committing. This story gives the pilot three actions on gestures (authorize, withdraw an authorization, send back to an agent) and gives the session one way to read what happened to its own gesture: the answer, the authorization, the "stale revision, deposit again" notice and the outcome of the execution. The pilot's actions are offered by the local interface only (ST-36); here they are specified and tested through the shared action catalogue. The screens come in ST-36.

## Target users

- **The pilot** (Quentin, solo developer driving several agents): acts on a gesture in one click, never copies an answer back to a session.
- **An agent session** (any tool, launched by OpenArbitre or not): asks "what became of my gesture?" and gets one plain, actionable answer, only for its own gestures.

## User Stories

### US-1 : The pilot authorizes, withdraws or sends back a gesture (RG-25.12 for gestures, RG-24.4)
**As** the pilot, **I want** to authorize a "to authorize" gesture, take an authorization back, or send a gesture to an agent, **so that** I decide what runs and what leaves my stack without writing to the agent.

**Acceptance Criteria:**
- [ ] AC-1.1 : Authorizing records the pilot's agreement on exactly what was shown (the command, scope, target, working copy and revision); the gesture becomes "authorized".
- [ ] AC-1.2 : Authorizing a gesture that is blocked (an active or unknown blocker) is refused, with the blockers named.
- [ ] AC-1.3 : Authorizing a gesture whose content changed since it was displayed (redeposited meanwhile) is refused: the pilot must look again.
- [ ] AC-1.4 : Authorizing a gesture whose working copy moved on since the deposit (head changed, tracked file modified, copy gone) is refused as "stale revision", the gesture stays playable and the session is told (US-3).
- [ ] AC-1.5 : A second authorization of an already authorized gesture, same content, changes nothing and succeeds (first answer wins).
- [ ] AC-1.6 : Withdrawing an authorization puts the gesture back to "playable"; refused while it is executing.
- [ ] AC-1.7 : Sending back makes an agent the recipient: the gesture stays active, keeps blocking its targets, leaves the pilot's stack, and may carry a one-line note for the agent; any authorization is withdrawn; refused while executing.
- [ ] AC-1.8 : Declaring a gesture done is refused when it is blocked or executing (the interface uses the gesture's own action; the generic item action does not know these rules).
- [ ] AC-1.9 : None of these actions is available on the command line or the tool server; called there, each is refused as "offered by the interface only".
- [ ] AC-1.10 : The pilot can declare the critical targets (the "settings" action of the agents module), since the deposit reads them.

**Edge cases:** a go on a gesture already done, deleted or addressed to an agent is refused with the reason; a go on a "by hand" or "decision" gesture is refused (nothing to execute).

### US-2 : A session closes a gesture that was sent back to it (RG-20.7)
**As** an agent session, **I want** to declare done a gesture the pilot sent back to me, **so that** it stops blocking its targets.

**Acceptance Criteria:**
- [ ] AC-2.1 : A session presenting the gesture's identity can declare it done only when the gesture is addressed to an agent.
- [ ] AC-2.2 : A gesture still addressed to the pilot cannot be declared done by a session: refused, explicitly (the pilot, or the source, closes it).
- [ ] AC-2.3 : Declaring done twice succeeds the second time without effect.

### US-3 : The session reads what became of its gesture (RG-25.6, readable-by-the-session route)
**As** an agent session, **I want** to read the pilot's answer, the authorization, the stale-revision notice and the outcome of my gesture on the command line, **so that** I continue without anyone copying text to me.

**Acceptance Criteria:**
- [ ] AC-3.1 : The reading names one state among: waiting for the pilot, authorized, stale revision, executing, answered (with the option chosen), done, sent back (with the note), withdrawn.
- [ ] AC-3.2 : A "stale revision" state states the instruction in plain words, according to its reason: head moved: deposit the gesture again from your current head; tracked files modified: commit or revert them first, then deposit again; copy missing: restore the copy or deposit from another one. In every case the pilot then gives a new go. Nothing refreezes automatically.
- [ ] AC-3.3 : The outcome of an execution is empty until ST-37 writes it, then shows success, failure or unknown, and whether the working copy changed during the run.
- [ ] AC-3.4 : A gesture whose authorization is still recorded but whose working copy moved on since is read as "stale revision" at once, without waiting for an execution attempt.
- [ ] AC-3.5 : Reading without naming a gesture lists every gesture of the caller, one line each, so a session that lost its context finds them again.
- [ ] AC-3.6 : A deposit of the same gesture from a new head after a stale revision replaces the frozen revision and content check, removes the old authorization and the stale notice, and keeps the gesture's identity (one item, not two).
- [ ] AC-3.7 : Every reading is marked "unverified depositor" until ST-38a.
- [ ] AC-3.8 : The same reading is available through the tool server, with no extra code (ST-07).

### US-4 : Only the session that carries the gesture is given its answer (PROP-33)
**As** the pilot, **I want** the answer to be delivered only to the session that deposited the gesture, **so that** no other session acts on it or "verifies" it in its place.

**Acceptance Criteria:**
- [ ] AC-4.1 : Through the reading of this story, a session that did not deposit the gesture gets nothing: the refusal is the same as for a gesture that does not exist.
- [ ] AC-4.5 : The pilot's observation views (`agents gesture list`, `arbitre item list` and `show`) are open to every caller today and stay so: they show what the foundation already shows (status, chosen option) plus three stored facts on a gesture (addressed to whom, authorized yes/no, stale yes/no); they never carry the reading's instructions, the note, the reason or a head. The claim of US-4 is delivery and traceability, not secrecy (threat model); see Q4.
- [ ] AC-4.2 : With several simulated sessions, each reads only its own gestures, in every state.
- [ ] AC-4.3 : A depositor with no session identity (unverified) is recognized by the same declared tool and the same working copy as at deposit; another working copy is refused.
- [ ] AC-4.4 : An agent of the same account can imitate a declared identity: accepted risk of the threat model, stated, not hidden.

## Global business rules

- The pilot's answer is delivered (read route) to no one but the session that deposited the gesture; nothing is pushed in this story (delivery to a running session is ST-38b). The observation views stay open (AC-4.5).
- First answer wins: a later contradictory action on an answered gesture is refused, never merged.
- A stale revision is never repaired by the tool: the session deposits again, the pilot gives a new go.
- Agents are semi-trusted (threat model): the aim is errors and traceability, not a malicious agent of the same account.
- A pilot action is accepted only from the interface; the check is the shared catalogue's, not this story's.

## Out of scope

- The pilot's screens, the presence window, Touch ID, the 30-second production delay, the full confirmation, the re-read of the main object at go (ST-36, ST-34).
- Executing, the lease, the outcome writer, "interrupt" (ST-37); this story only reads the outcome field.
- "Declare done" and "choose an option" of the foundation for non-gesture items (ST-A1), and answering "already done?" (ST-34).
- Pushing a reply into a running session (`send_reply`, ST-38b); verified session identity and re-attaching a resumed session (ST-38a, ST-38b).
- A session withdrawing its own gesture (RG-20.7 retirement): see Q1.
- Mutation testing (suspended this sprint; catch-up session at the end).

## Hypotheses

- [HYPOTHESIS] A gesture carries its authorization and stale notice in its own extension record; the answer to a decision is the foundation's chosen option.
- [HYPOTHESIS] The identity a reader presents is the declared tool, the working copy and the session id when there is one, exactly as at deposit.
- [HYPOTHESIS] A sent-back gesture keeps its identity in the session's reading as "sent back", with the pilot's one-line note (optional, at most 200 characters).
- [HYPOTHESIS] The pilot's critical targets are written by an agents action (the module cannot read the foundation's settings record).

## Open questions

- Q1 : a session that no longer needs a gesture: may it withdraw it ("retired by the agent", RG-20.7)? Not specified in any story so far.
- Q2 : the interface must call the gesture's own "declare done" (guarded) instead of the foundation's generic one for gestures: keep as hypothesised (AC-1.8) or amend the foundation?
- Q3 : a session resumed under a new identifier cannot read its gesture until ST-38b re-attaches it: accepted?
- Q4 : the open observation views let any session see that another session's gesture is done or which option was chosen: accept (delivery claim only), or make them identity-aware?
