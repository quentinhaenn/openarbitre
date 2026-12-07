# ST-72 arbitrations

Each item has a reversible default, taken unless Quentin says otherwise.

## A-1: does "Check live state" unlock? (needs your eye: the requirement says it does)
- Finding: `agents.exec.recover` only closes a lost run, and it always records `unknown` (cause `lost` or `interrupted`, `exec::close_lost`). It cannot resolve an outcome to done or failed: the executor cannot look inside a deploy target. Today the only working unlock is withdraw plus re-grant.
- Options: (a) **the rule is keyed on the stored result, so any future resolution to success or failure unlocks by itself; no new writer now**; (b) a pilot-only action "mark outcome verified" (done or failed) for the pilot who checked by hand (ST-61 A-4); (c) make `recover` re-probe something.
- Recommendation and default: **(a)** now, **(b)** as its own story if you want the button to unlock. (c) has nothing to probe.
- Plainly: until (b), the page's "Check live state" never unlocks; withdraw and re-grant does.
- **Decided by Quentin, 2026-12-07**: (a). (b) only as its own story if wanted later.

## A-2: is the pilot exempt?
- Options: (a) **no, the refusal applies to every caller**; (b) the pilot's page route may run.
- Default: (a). The page offers no run button; the pilot's lever is withdraw plus re-grant. Easy to relax later (one condition).
- **Decided by Quentin, 2026-12-07**: default (a).

## A-3: an unreadable `last_outcome`
- Options: (a) it counts as absent, like every unreadable extension field (`Extension`, ST-44); (b) **it locks (the safe side, like unreadable settings count as critical)**.
- Default: **(b)**. After independent review: the executor fails closed, like an unreadable `authorized`; to confirm by Quentin. Ceiling: a re-grant cannot clear a corrupt outcome, so that request stays refused (deposit it again); the case needs a hand-edited store.
- **Decided by Quentin, 2026-12-07**: (b), keep: an unreadable outcome locks.

## A-4: outcome time equal to the go time
- Options: (a) **locked (`outcome.at >= go.at`)**, the same comparison as ST-61 A-2; (b) unlocked.
- Default: (a). Times are milliseconds: a grant in the very millisecond of the outcome stays locked (practically never); the pilot grants again.
- **Decided by Quentin, 2026-12-07**: default (a).

## A-5: the page after a withdrawal (the requirement cannot be met without it)
- Finding: ST-61 hides Authorize whenever the run state is unknown, including after the pilot withdrew the go (state `waiting`, no go time, outcome still shown) and after a critical unknown run (go used up). Withdraw plus re-grant is then impossible from the page, and the pilot cannot grant on the CLI (pilot-only).
- Options: (a) **in state `waiting`, an unknown outcome no longer hides Authorize; the panel copy says a new go lifts the lock, after "Check live state"; the row keeps "Check live state" as its action**; (b) leave the page; the pilot can then never lift the lock.
- Default: (a): a small change in `card.ts` (Gen) and the panel text. It relaxes ST-61 AC-2.1 and frame 02b for a withdrawn request: the pilot's fresh go is the deliberate act the rule asks for.
- **Decided by Quentin, 2026-12-07**: default (a).
