# Requirements: ST-37, Executor and lease

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-37; `01_story.md` US-25 (and "Arbitrages de Quentin", iterations 2 and 3); `02_specs.md` SPEC-US-25 (RG-25.2, 25.4, 25.8, 27.1; INV-117, INV-122; PROP-37, PROP-50; AMB-29); `05b_da_specs_v4.md` (N-4, N-11, N3-2, N3-4, N3-5; Q2, Q3, Q6 (b)); `03_archi.md` "Exécuteur et bail". Merged: ST-A1, ST-33, ST-35. Contract read from ST-44 (branch `st-44/story`, not merged): fields `authorized`, `stale`, `executing`, `last_outcome`. Written in English.

## Context

The pilot authorizes an exact command in the interface ("go"). Until now nothing runs it: the agent would run it itself, with no guarantee that it runs once, that it is the command the pilot saw, or that anyone learns how it ended. This story lets OpenArbitre itself run the authorized command, once, in the session's own working copy, and always write how it ended, so the session reads the result with no copy-paste by the pilot. Threat model: mistakes and traceability, not a malicious agent of the same account.

## Target users

- **The pilot**: wants an authorized command to run once, to be told plainly when it failed or its outcome is unknown, and to be able to stop it.
- **An agent session**: asks for the execution of an authorized gesture and reads the outcome by `agents reply` (ST-44).

## User Stories

### US-1 : Run an authorized command, once, exactly as authorized
**As** a session (or the pilot), **I want** to ask for the execution of an authorized gesture, **so that** it runs once without the pilot re-confirming.

**Acceptance Criteria:**
- [ ] AC-1.1 : Any session of the gesture's work stream, or the pilot, can ask; the command runs in the working copy of the session that deposited it, ignored files included.
- [ ] AC-1.2 : Just before launch the copy is checked: its head equals the revision frozen at deposit and no tracked file is modified. Otherwise nothing runs, the authorization lapses, the gesture is playable again and the session reads "revision stale, redeposit".
- [ ] AC-1.3 : A command runs with no keyboard input possible. One that waits for input does not hang forever: it ends at the maximum duration (US-3).
- [ ] AC-1.4 : A request for a gesture that is not authorized, whose authorization is stale, or whose recipient is not the pilot, is refused and nothing runs.
- [ ] AC-1.5 : A request from a session of another work stream is refused.
- [ ] AC-1.6 : An absent copy at the take is refused and the authorization lapses.

**Cases:**
- Nominal: session B asks while session A is blocked; the command runs in A's copy without a new go.
- Edge: the session committed in its copy after the go: refused as stale, session warned, it redeposits, the pilot gives a new go.

### US-2 : Only one run at a time per gesture
**As** the pilot, **I want** a gesture never to run twice at once, **so that** a deployment or merge is not duplicated.

**Acceptance Criteria:**
- [ ] AC-2.1 : Two simultaneous requests: exactly one takes the execution; the other is told "already running".
- [ ] AC-2.2 : The exclusivity holds for as long as any process started by the command is alive, even if OpenArbitre's own executing process died or restarted.
- [ ] AC-2.3 : After a restart, an execution whose processes are still alive stays "running" and no second run starts; one whose processes are gone with no outcome written gets the outcome "unknown".
- [ ] AC-2.4 : A gesture that stopped being playable since the go (a blocker reopened or became unknown) is not taken: the authorization is kept, the blockers are shown, nothing runs.

**Edge cases:** a command that closes or redirects its output and leaves a background process is a known ceiling (documented, residual risk).

### US-3 : An outcome is always written
**As** a session, **I want** every execution to end with a recorded outcome, **so that** I know what happened.

**Acceptance Criteria:**
- [ ] AC-3.1 : Outcomes are "success", "failure" or "unknown". A command still running at the maximum duration is stopped (whole process group) and the outcome is "unknown".
- [ ] AC-3.2 : Success consumes the authorization and marks the gesture done.
- [ ] AC-3.3 : Failure or unknown on a **critical** target consumes the authorization and makes the gesture playable again with an alert; the pilot decides (declare done, or give a new go).
- [ ] AC-3.4 : Failure or unknown on a **non-critical** target keeps the gesture authorized with an alert; it can be asked again without the pilot.
- [ ] AC-3.5 : After the run, the copy is checked again; if its head moved or tracked files changed during the run, the outcome is marked "copy modified during the run" with an alert, and nothing else changes.
- [ ] AC-3.6 : The session reads the outcome (and the mark) through the ST-44 reading, also after a restart of OpenArbitre.
- [ ] AC-3.7 : The output of the command is kept in one file per gesture, readable by the pilot only.

### US-4 : Nothing changes under a running command
**As** the pilot, **I want** a gesture that runs to stay as it is until it ends, **so that** state and reality do not diverge.

**Acceptance Criteria:**
- [ ] AC-4.1 : While running: the session cannot withdraw it, "done" and an option choice are refused ("running").
- [ ] AC-4.2 : A source reading (e.g. merge seen by the forge) received while running is kept aside and applied after the outcome; no "done outside the executor" alert results.
- [ ] AC-4.3 : A working copy referenced by an authorized or running gesture is never removed by cleanup.

### US-5 : The pilot can interrupt
**As** the pilot, **I want** to stop a running command, **so that** a mistaken or stuck run does not go on.

**Acceptance Criteria:**
- [ ] AC-5.1 : "Interrupt" is offered by the interface only (not the CLI or the agent tools). It stops the command and everything it started; the outcome is "unknown", then the rule of US-3 applies.
- [ ] AC-5.2 : Interrupting a gesture that is not running is refused with the reason.

## Business rules

- A run needs a valid authorization on the exact fingerprint; OpenArbitre never refreezes a stale revision by itself.
- An authorization serves its gesture only, never another of the same command.
- The pilot's window and proof of presence are checked at the go (ST-36), not at the take.

## Out of scope

- The go itself, presence window, WebAuthn (ST-36); the pilot actions (grant, revoke, send back: ST-44); reading and reconciling sources (ST-34); launching sessions and their copies (ST-38a); cleanup of finished work streams (ST-39; this story supplies the "copy in use" fact).
- Sandboxing of the command, restricting what it touches, cgroup/launchd jobs per execution.
- Streaming the output to the interface, output rotation or size cap.
- Remote or phone execution (single machine in V1).
- Automatic relaunch: "can be asked again" means a session or the pilot asks; OpenArbitre never relaunches by itself.

## Assumptions

- [HYPOTHÈSE] The maximum duration `D_exec` is one setting, default 30 min, not one per scope (see Questions).
- [HYPOTHÈSE] "Alert" means the outcome and its mark are visible in the gesture's reading and list; no new alert channel is created.
- [HYPOTHÈSE] ST-44 is merged first (fields, stale writer, copy check); ST-34 provides the deferred source reading before the last PR of this story.

## Open questions

- Q-ST37-1 : `D_exec` default and whether it varies by scope.
- Q-ST37-2 : keep the whole output file forever, or let the cleanup of ST-39 remove it with the work stream?
