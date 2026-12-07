# Functional specifications: ST-72, No re-run on an unknown outcome

## Traceability
- Source: `01_story.md`; ST-37 `docs/decisions/ST-37-executor.md` (take order RG-ST37-1.1, `settle`, recovery RG-ST37-2.2); ST-44 (`grant`, `revoke`, closed state set); ST-61 specs. Code read: `crates/agents/src/{exec,reply,pilot,refusal}.rs`, `crates/cli/src/wiring/{agents_exec,agents_pilot}.rs`, `crates/cli/tests/{agents_exec,agents_reply}.rs`, `crates/cli/tests/support/surfaces/`, `crates/web/ui/src/card.ts`.
- Status: VALIDATED by default (arbitrations A-1 to A-5 take their defaults).

## Glossary

| Term | Definition |
|---|---|
| Go | `authorized` = {fingerprint, at}: the pilot's authorization and its time (milliseconds, store clock). |
| Outcome | `last_outcome` = {result, at, ...}; `result` in `success`, `failure`, `unknown`. |
| Locked | The state rule below holds: `run` is refused. |
| Unlock | Any change after which the rule stops holding. |

## SPEC-US-1: The refusal (Ref US-1)

**RG-1.1: the state rule** `@Invariant`
- Ref AC: US-1/AC-1.1, 1.3, 1.4; A-3, A-4.
- Expression, on a gesture's decoded extension `e`:
  `locked(e) = e.authorized is present AND e.last_outcome is present AND e.last_outcome.result = "unknown" AND e.last_outcome.at >= e.authorized.at`
- A missing go, a missing outcome, a `success` or `failure` result, or an outcome strictly older than the go: not locked. Equal times: locked. A go held with an **unreadable** `last_outcome` (`unreadable` names it): locked, it fails closed like an unreadable `authorized` (A-3, after independent review).
- Pure function in `crates/agents/src/exec.rs` (`outcome_unknown_since_go`), no I/O.

**RG-1.2: where the rule sits in the take** `@Property`
- Ref AC: US-1/AC-1.1, 1.5.
- Amends RG-ST37-1.1 with a step 4b, between the taker rule (step 4) and the playable check (step 5): `locked(e)` -> refuse `gesture_outcome_unknown`. Steps 1 to 3 are unchanged, so the order is: `gesture_running`, `gesture_outcome_recovered` (a lost run), `gesture_not_yours`, `gesture_not_authorized`, **`gesture_outcome_unknown`**, `gesture_not_playable`, stale/`copy_unreadable`.
- Implemented as `exec::outcome_guard`, called by `take_checks` and again by `recheck_and_launch` on the fresh read: the first read happens before the lease, so another take may have ended unknown in between (independent review, race).
- Post on refusal: the lease is released, `executing` is never written, nothing is launched, no field is written (no stale marker).
- External state: the stored extension (`authorized`, `last_outcome`). Simulator: real store, `write_exec` fake executables.

**RG-1.3: the refusal** `@Invariant`
- Ref AC: US-1/AC-1.2, US-3/AC-3.2.
- Id `gesture_outcome_unknown` (a refusal, exit code 1, category `refusal`), field `outcome`, reason: "the last run's outcome is unknown or unreadable; running again could repeat it. The pilot checks the live state, or withdraws the go and gives a new one". No blockers.
- Surfaces: the take runs in the envelope, which prints `refused<TAB>gesture_outcome_unknown<TAB>message<TAB>data` on its first line; the `run` action turns it into the refusal. So the **CLI** (`agents gesture run`), the **MCP** tool (`agents_gesture_run`, what a session calls with its token) and the **pilot's page route** (`/api/agents.gesture.run`, `ctx.author = UiUser`) give the same id and message. No surface has its own check.
- Additive error id: listed in CONTRIBUTING's frozen-contract amendments (error ids may be added).

## SPEC-US-2: Unlocking (Ref US-2)

**RG-2.1: unlock by a new go** `@Property`
- Ref AC: US-2/AC-2.1, 2.3.
- Withdraw (`agents.gesture.revoke`) clears `authorized`; a new grant writes `authorized.at = now` (strictly after the outcome unless in the same millisecond, A-4). Then `locked` is false and `run` proceeds through the normal checks.
- A repeated grant with the same fingerprint while the go is held is `Unchanged` (ST-44) and does not restamp `at`: it does not unlock. The pilot withdraws first.
- A stale marker clears the go (`gesture_not_authorized` takes over); a new go then follows RG-2.1.

**RG-2.2: unlock by recovery** `@Property`
- Ref AC: US-2/AC-2.2; A-1.
- `agents.exec.recover` closes lost runs only (`executing` set, lease free, no newer outcome) and always writes `unknown` (cause `lost` or `interrupted`) at `now`, which is newer than the go: **still locked**. It does nothing for a gesture without `executing`.
- A resolution to `success` writes the outcome and consumes the go (settle); to `failure`, the rule is false whatever the go. No code writes these after an unknown today (A-1); the rule needs no change when one does.

## SPEC-US-3: The session is told (Ref US-3)

**RG-3.1: the reply's next line** `@Property`
- Ref AC: US-3/AC-3.1.
- In `reading()`, the branch "go held, state `authorized`" sets `next` to `NEXT_UNKNOWN` ("the last run's outcome is unknown or unreadable: do not run it again; the pilot checks the live state, or withdraws the go and gives a new one") when `locked(e)`; the state stays `authorized` (INV-ST44-4, closed set). Otherwise `NEXT_AUTHORIZED`.
- Read-only, as every reading.

**RG-3.2: the lost-run message** `@Invariant`
- Ref AC: US-3/AC-3.3.
- `gesture_outcome_recovered` keeps its id and its behaviour (closes the lost run, refuses, never launches); its reason becomes "the previous run's outcome was lost and is now unknown; do not run it again until the pilot has checked the live state or given a new go". The next `run` is refused `gesture_outcome_unknown` (non-critical) or `gesture_not_authorized` (critical, go consumed).

## SPEC-US-4: The page (Ref US-4)

**RG-4.1: Authorize after a withdrawal** `@Invariant`
- Ref AC: US-4/AC-4.1, 4.2; A-5.
- `card.ts` `toCard`: under run state `unknown`, `go` is removed only when the state is not `waiting`, so a `waiting` request (withdrawn, or critical with its go used up) keeps `go`; `done` stays removed under unknown. State `authorized` keeps Withdraw and no Authorize.
- Panel text under unknown in state `waiting`: "The command may or may not have happened. A new go lets it run again. Check the live state first."
- The page decides nothing: the server refusal is the rule.

## Case matrix

| # | Case | Go | Outcome | Caller | Expected |
|---|---|---|---|---|---|
| 1 | Never run | held | none | session | runs |
| 2 | Failure, non critical | held | failure | session | runs (ST-37 unchanged) |
| 3 | Unknown, non critical, go older | held, at 100 | unknown at 200 | session | `gesture_outcome_unknown` |
| 4 | Equal times | held, at 200 | unknown at 200 | session | `gesture_outcome_unknown` |
| 5 | Unknown from before a re-granted go | held, at 300 | unknown at 200 | session | runs |
| 6 | Critical, unknown | consumed | unknown | session | `gesture_not_authorized` (existing) |
| 7 | Critical, unknown, then new go | held, at 300 | unknown at 200 | session | runs |
| 8 | Withdraw, same-millisecond regrant | held, at 200 | unknown at 200 | session | `gesture_outcome_unknown` (A-4) |
| 9 | Withdraw only | none | unknown | session | `gesture_not_authorized` |
| 10 | Same-fingerprint grant while held | held (unchanged) | unknown | session | `gesture_outcome_unknown` |
| 11 | Lost run, kept go | held | none, executing | session | first `gesture_outcome_recovered`, then `gesture_outcome_unknown` |
| 12 | Recovery of a lost run | held | unknown (new) | any | still locked |
| 13 | Outcome resolved to success | consumed | success | any | not locked (`gesture_not_authorized`: go used) |
| 14 | Outcome resolved to failure with go held | held | failure | any | runs |
| 15 | Unreadable outcome | held | unreadable | session | `gesture_outcome_unknown`, fails closed (A-3) |
| 16 | Pilot via the page route | held | unknown | pilot | `gesture_outcome_unknown` (A-2) |
| 17 | Another caller's gesture, locked | held | unknown | other session | `gesture_not_yours` first |
| 18 | Eight simultaneous requests | held | unknown | session | eight refusals, no run, no `executing` |
| 19 | Unknown again after unlock | new go | new unknown | session | locked again |
| 20 | Stale marker with locked outcome | cleared | unknown | session | `gesture_not_authorized` |
| 21 | Reply for a locked request | held | unknown | session | state `authorized`, `next` = NEXT_UNKNOWN |
| 22 | Reply, go newer than outcome | held | unknown (older) | session | `next` = NEXT_AUTHORIZED |
| 23 | Page: waiting + unknown | none | unknown | pilot | `go` offered, `done` not |
| 24 | Page: authorized + unknown | held | unknown | pilot | Withdraw, no `go` |

## Dependencies

| Dependency | Type | Impact |
|---|---|---|
| ST-61 outcome fields in `Outcome` (PR #232) | Internal | Blocking until merged; `Outcome.result`, `.at` already exist since ST-44 |
| ST-37 take order, `settle`, recovery | Internal | Amended (step 4b), `settle` unchanged |

## Conflicts and ambiguities

| # | Description | Resolution |
|---|---|---|
| CONFLICT-1 | Requirement: "Check live state unlocks when it resolves the outcome"; the code never resolves an unknown to success or failure. | A-1, default (a): the rule is ready, no writer added. |
| CONFLICT-2 | ST-61 AC-2.1 and frame 02b hide Authorize on unknown, so withdraw plus re-grant is impossible on the page. | A-5, default (a): Authorize returns in state `waiting`. |
| CONFLICT-3 | `OUTCOME_RECOVERED` says "ask again to rerun". | RG-3.2. |

## Candidate invariants

### @Invariant
- `INV-1`: `locked` is false for each non-matching row of RG-1.1 and true for the matching ones, with literal expectations at the equal-time and one-millisecond-older boundaries.
- `INV-2`: `take_checks` returns `gesture_outcome_unknown` after `gesture_not_authorized` and before `gesture_not_playable`.
- `INV-3`: a locked request reads state `authorized` and the NEXT_UNKNOWN sentence.

### @Property
- `PROP-1`: for each surface (CLI, MCP as a session, the page route as the pilot), `run` on a locked request is refused `gesture_outcome_unknown`, the fake executable never runs (its marker file is absent), and `executing` is empty afterwards.
- `PROP-2`: after withdraw and a new go with a later time, `run` launches (fake executable's marker file present).
- `PROP-3`: eight simultaneous locked requests: no launch.
- `PROP-4`: a recovered lost run (real killed processes) leaves the request locked.
