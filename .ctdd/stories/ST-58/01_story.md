# Requirements: ST-58, Defer a request ("Remind me")

Sources: issue #139; plan v4.3 epic 4 row 1 (`.ctdd/cadre/04_plan.md`); wireframe `.ctdd/stories/ST-45/wireframe/README.md` item 4 of frame 01c ("Remind me: moves it down my list; needs a small defer action") and `jargon.md` ("defer: Remind me (in 1 hour, this afternoon, tomorrow). Moves it down your list; the agent keeps waiting."). Code read at `origin/main` (1624530): `crates/agents/src/pilot.rs`, `crates/cli/src/wiring/{agents_pilot,agents_reply}.rs`, `crates/cli/src/serve/gate.rs`, `crates/web/ui/src/{card.ts,greyed.ts,store.tsx,screens/Panel.tsx,screens/Needs.tsx}`. Phases 1 to 5 applied by hand in the shape of `.ctdd/stories/ST-72/` (the skills return instructions only).

## Cycle

Full. The plan sheet says light, but the story adds a `pilot_only` action (a contract line in `CONTRIBUTING.md`), a stored field on `agents/gesture/<id>` and a field on `agents.gesture.show`, in files that hold the go (`pilot.rs`, `agents_pilot.rs`). In doubt, full (`docs/decisions/light-cycle.md`).

## Context

The pilot's list ("Needs you") shows every waiting request, most urgent first. A request the pilot cannot treat now stays at the top and hides the next one. The panel already shows a greyed "Remind me: in 1 hour, tomorrow" (`GREYED.remind`, "ST-58"). This story makes it real: the pilot moves a request down the list until a time; the agent keeps waiting and sees nothing.

## Target users

- **The pilot**: wants a request out of the way for an hour, an afternoon or a day, and wants it back on its own.
- **An agent session**: unaffected. A deferral is the pilot's private ordering, not a state of the request.

## User Stories

### US-1: Defer a request
**As** the pilot, **I want** "Remind me" on a request, **so that** it moves down my list until the time I chose.

**Acceptance Criteria:**
- [ ] AC-1.1: A pilot-only action `agents.gesture.defer` takes `{id, minutes}` (0 to 10080) and stores `deferred_until = now + minutes` (store clock, milliseconds) on the request's record. Nothing else of the request changes: not its state, fingerprint, `modified_at`, recipient, go or status.
- [ ] AC-1.2: Deferring again replaces the time; `minutes` 0 clears it ("Show now").
- [ ] AC-1.3: A done or deleted request, and one addressed to an agent, is refused `gesture_not_authorizable`; nothing is written.
- [ ] AC-1.4: A request holding a go, running, blocked or stale can be deferred (ordering only).
- [ ] AC-1.5: The session's reading (`agents.reply`) and its `next` line are the same before and after a deferral (the agent keeps waiting, unaware).
- [ ] AC-1.6: The action is `pilot_only`: absent from the CLI and the MCP tool list, reachable from the page route only.

### US-2: The list shows it
**As** the pilot, **I want** a deferred request to sit below the others and come back by itself, **so that** I do not manage reminders by hand.

**Acceptance Criteria:**
- [ ] AC-2.1: `agents.gesture.show` carries `deferred_until` (ms) when set.
- [ ] AC-2.2: In "Needs you", a request with `deferred_until` later than now goes after every request that is not deferred; the server's order is kept inside each group.
- [ ] AC-2.3: When the time passes the request returns to its server position with no action and no reload.
- [ ] AC-2.4: A deferred row says "Reminds you at HH:MM UTC"; the count of waiting requests is unchanged.

### US-3: "Remind me" on the panel
**As** the pilot, **I want** the three choices of the wireframe, **so that** I pick without typing a time.

**Acceptance Criteria:**
- [ ] AC-3.1: The panel offers "in 1 hour", "this afternoon" (14:00 local, offered only before 12:00 local) and "tomorrow" (09:00 local the next day); the page turns them into `minutes`.
- [ ] AC-3.2: A deferred request's panel says when it comes back and offers "Show now".
- [ ] AC-3.3: A server without the action keeps the greyed "Remind me" (`GREYED.remind`), as for other parts without an API; a server with it shows real buttons.
- [ ] AC-3.4: After a deferral the panel closes and the list shows the request lower, with the sentence "Done."

## Business rules

- The deferral is time-only: it is not cleared by a go, a send-back, a re-deposit or a stale marker (A-6).
- It is a pilot action, so it goes through the page's pilot route like the others (A-1).
- It reads and writes one stored field; no new state, no new record, no new error id.

## Out of scope

- Reordering for the CLI (`arbitre item list`, the status line): they keep the list order (A-2).
- Notifications when the time passes; recurring reminders; a custom time picker; a calendar time source.
- A "why it asks" or sub-steps (ST-60, ST-56).

## Assumptions

- [HYPOTHESIS] A-1: the Touch ID window is needed to defer, as for every pilot action. [HYPOTHESIS] A-2: the ordering is made by the page. [HYPOTHESIS] A-3: the three choices are computed in the browser's local time.

## Open questions

See `arbitrations.md`.
