# Requirements: ST-72, No re-run on an unknown outcome

Sources: Quentin's decision of 2026-12-07 (a requirement); `.ctdd/stories/ST-61/arbitrations.md` A-3; frame 02b of the ST-45 wireframe ("On unknown there is no retry (it could deploy twice)", `.ctdd/stories/ST-45/wireframe/README.md`, `02b-unknown-outcome.png`); ST-37 `settle` (`crates/agents/src/exec.rs`). Code read at `origin/st-61/code` (PR #232, under review). Written in English; phases 1 to 5 applied by hand, in the shape of `.ctdd/stories/ST-61/` (the skills return instructions only; their formats were followed).

## Context

After a run whose outcome is unknown (the executor lost contact, the run passed its time limit, or the pilot stopped it), a non-critical request keeps its go (`settle`, ST-37). The session can then call `agents gesture run` again with no new go: the command may run twice. ST-61 hides Authorize on the page but the server does not refuse. This story makes the server refuse.

## Target users

- **An agent session**: calls `agents gesture run`; needs a clear refusal and a clear `next` sentence.
- **The pilot**: decides when a run may happen again; must have a way to unlock from the page.

## User Stories

### US-1: The server refuses a re-run while the outcome is unknown
**As** the pilot, **I want** `agents gesture run` refused while the last outcome is unknown and not older than the go, **so that** a command that may have run is never run twice by accident.

**Acceptance Criteria:**
- [ ] AC-1.1: With a go held and a `last_outcome` of result `unknown` whose time is not older than the go, `run` is refused with `gesture_outcome_unknown`; nothing is launched, `executing` is never written, no lease is kept.
- [ ] AC-1.2: The refusal reaches the CLI, the MCP tool and the pilot's page route (same action, same id), for a session or the pilot.
- [ ] AC-1.3: An unknown outcome from before the current go does not refuse (the go was given after).
- [ ] AC-1.4: A failed or successful outcome never causes this refusal.
- [ ] AC-1.5: A critical request keeps its existing path: its go was used up, so `run` is refused `gesture_not_authorized`.

**Cases:**
- Nominal: non-critical run times out (unknown), session asks again: refused `gesture_outcome_unknown`.
- Edge: outcome time equals go time: refused.
- Edge: pilot withdrew and gave a new go after the outcome: runs.

### US-2: Unlocking
**As** the pilot, **I want** exactly two ways to unlock, **so that** the lock is a decision of mine.

**Acceptance Criteria:**
- [ ] AC-2.1: Withdrawing the go and granting it again (new go time after the outcome) unlocks, from the page.
- [ ] AC-2.2: "Check live state" (`agents.exec.recover`) unlocks only when it resolves the outcome to success or failure; a recovery that records unknown (a lost run) keeps the lock.
- [ ] AC-2.3: Nothing else unlocks (a stale marker, a session redeposit, a repeated grant with the same fingerprint).

### US-3: The session is told
**As** an agent session, **I want** `agents reply` and the refusal to say what to do, **so that** I do not loop on a refused run.

**Acceptance Criteria:**
- [ ] AC-3.1: For a request whose go is held and locked, the `next` line of `agents reply` says the outcome is unknown, not to run again, and that the pilot unlocks it.
- [ ] AC-3.2: The refusal reason says the same in one sentence.
- [ ] AC-3.3: The "outcome lost" refusal (`gesture_outcome_recovered`) no longer says "ask again to rerun".

### US-4: The page lets the pilot unlock
**As** the pilot, **I want** to be able to give a new go after withdrawing one, **so that** the lock can be lifted from the page.

**Acceptance Criteria:**
- [ ] AC-4.1: A request in state `waiting` whose last outcome is unknown offers Authorize again (ST-61 hid it); the panel says a new go lifts the lock and that the live state should be checked first (arbitrations A-5).
- [ ] AC-4.2: While the go is held (`authorized`), the page keeps Withdraw and no Authorize, as ST-61.

## Business rules

- The rule applies to every caller, the pilot's page included; it reads stored facts only.
- The lock is keyed on stored `last_outcome` and `authorized`; no new field.
- The state set of `agents.reply` stays closed (INV-ST44-4): a locked request still reads `authorized`.

## Out of scope

- A pilot action to mark an unknown outcome done or failed after checking by hand (ST-61 A-4; see arbitrations A-1).
- Probing a deploy target; asking the session to check (ST-50).
- Any change to `settle`.

## Assumptions

- [HYPOTHESIS] Equal times lock (A-4). [HYPOTHESIS] An unreadable outcome locks, fails closed (A-3). [HYPOTHESIS] The pilot is not exempt (A-2). [HYPOTHESIS] The page offers Authorize after a withdrawal (A-5).

## Open questions

See `arbitrations.md`.
