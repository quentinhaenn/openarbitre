# ST-58 arbitrations

Each item has a reversible default, taken unless Quentin says otherwise.

## A-1: does "Remind me" need the Touch ID window?
- Context: every pilot action passes `serve::gate::go`, which requires the open presence window. Snoozing a request is harmless, but exempting it touches the presence gate (a Full zone).
- Options: (a) **same gate as every pilot action: open the window first**; (b) exempt `agents.gesture.defer` from the window (a change in `gate.rs`, its own story).
- Default: (a). Cost: one Touch ID per window (15 min) when the pilot snoozes while locked. Easy to relax later.

## A-2: who orders the list?
- Options: (a) **the page moves deferred requests below the others (`store.tsx`)**; (b) the server's list (`plan.list`, `arbitre item list`) does, a change in `arbitre-core` or `arbitre-plan` (frozen `Item`, other stories).
- Default: (a). Ceiling: the CLI list and the status line do not reorder. Upgrade path: (b), reading `deferred_until` in the plan order.

## A-3: what do "this afternoon" and "tomorrow" mean?
- Options: (a) **the page computes them in the browser's local time: 14:00 today (offered before 12:00) and 09:00 tomorrow; the server only gets `minutes`**; (b) fixed durations (4 h, 24 h); (c) the server knows the timezone.
- Default: (a). The wording follows `jargon.md`. The hours are constants in `card.ts`.

## A-4: "Show now"
- Options: (a) **`minutes` = 0 clears the deferral and the panel offers "Show now"**; (b) no way back before the time.
- Default: (a): one bound of the same schema, no second action.

## A-5: does a deferred request still count as waiting?
- Default: yes, counts and filters are unchanged; only the order moves. The wireframe says the agent keeps waiting.

## A-6: does a change of the request bring it back?
- Options: (a) **no, the deferral is time-only**; (b) a new fingerprint (re-deposit) or a stale marker clears it.
- Default: (a) ("the request itself is unchanged"). A request whose source changed shows "Source changed" in its row anyway. Option (b) is one more write in `redeposit` and `grant`.

## A-7: which requests can be deferred?
- Default: any active request addressed to the pilot, whatever its state (waiting, authorized, blocked, stale, executing). Done, deleted and agent-addressed ones are refused `gesture_not_authorizable` (no new error id).
