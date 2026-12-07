# Code Review: ST-72, No re-run on an unknown outcome

Phase 8, applied by hand: the `reviewer` and `ponytail:ponytail-review` skills were invoked and return instructions only; their formats were followed against the diff, the specs and the plan.

## Verdict: APPROVED

## Summary
One pure rule (`exec::outcome_unknown_since_go`), one refusal id, one step in `take_checks`, one `next` sentence, one reworded refusal reason, and the page's `go` back in state `waiting`. Every surface goes through the envelope's take, so none has its own check.

## Conformity to the specs

| Rule | Status | Notes |
|---|---|---|
| RG-1.1 (INV-1) | Covered | `unknown_outcome_locks_while_not_older_than_the_go`: equal, one before, one after, failure, success, no go, unreadable |
| RG-1.2 (INV-2) | Covered | `take_refuses_a_locked_request_after_the_rule_and_before_playable`: not yours, not authorized (absent, stale), then outcome, then playable |
| RG-1.3 (PROP-1) | Covered | `a_locked_request_is_refused_on_the_cli_the_session_and_the_page`: CLI, CLI as session, MCP as session, page route as pilot; marker file, `executing`, go and stale checked |
| RG-2.1 (PROP-2) | Covered | `withdrawing_and_granting_again_unlocks`, `the_go_time_against_the_outcome_time_is_inclusive` (equal, older, newer) |
| RG-2.2 (PROP-4) | Covered | the lost-run test: recover twice, still refused |
| RG-3.1 (INV-3) | Covered | `a_locked_request_reads_authorized_and_says_not_to_run`, and the real `agents reply` in the surfaces test |
| RG-3.2 | Covered | reason reworded; lost-run test still expects `gesture_outcome_recovered` first |
| RG-4.1 | Covered by #232 (ST-61) | `card.test.ts` on main: `go` only in `waiting`, none in `authorized`; ST-72 only fixes the copy ("the server refuses a re-run while this go stands") |
| PROP-3 | Covered | eight simultaneous requests, eight refusals, one launch in total |
| Matrix 6, 7 | Covered | critical request: `gesture_not_authorized`, then a later go runs |
| Matrix 2 | Covered | failure with the go kept still re-runs |

## Conformity to the plan
T-1 to T-4 and T-6 done as planned. T-5: #232 already brought Authorize back in state `waiting` (A-5); ST-72 keeps one sentence fix in `card.ts` and its test, and the rebuilt `crates/web/dist`. The pilot's withdraw and grant need presence (the page's own route), so the unlock tests write the go into the store, as the rest of `agents_exec.rs` does; one in-process test (`a_real_revoke_and_grant_lift_the_lock_on_the_same_clock`) runs the real revoke and grant actions and the real interrupt on one clock.

## Independent review findings (after the first verdict) and fixes
- **Major, race**: `take` read the gesture before the lease, so the guard ran on a stale snapshot; another take could end unknown, release, and this one launch. Fix: `exec::outcome_guard` is also called in `recheck_and_launch` on the fresh read. Test: `an_unknown_outcome_written_after_the_check_still_stops_the_launch` (writes the outcome in the `between_check_and_write` pause). Wrong case: the recheck line removed, the test fails.
- **Major, fail-open**: an unreadable `last_outcome` counted as absent. Fix: with a go held it locks (A-3 now fail-closed; to confirm by Quentin). Tests: the unit table inverted, `an_unreadable_outcome_with_a_go_held_fails_closed`. Wrong case: the `unreadable` term replaced by `false`, both fail. Reason and `next` sentences say "unknown or unreadable".
- **Minor**: the real revoke and grant lifting the lock on one clock is covered in-process (presence blocks the page route in a binary test).
- **Minor**: spec RG-3.1 quote aligned with `NEXT_UNKNOWN`.

## Issues


### [MINOR] R-2: mutation not run
- The gate is suspended during sprint v4.1. Catch-up files: `crates/agents/src/exec.rs`, `crates/agents/src/reply.rs`.

## Ponytail review
Lean already. Ship. One function of three lines, one constant, one branch, no new field, no new action, no new state. net: -0 lines possible.

## Wrong cases tried (code broken, test watched to fail, then restored)
1. `o.at >= a.at` changed to `>`: `unknown_outcome_locks_while_not_older_than_the_go` failed (equal times).
2. The `result == "unknown"` test removed: the same test failed on the `failure` outcome, and the order test failed.
3. The step in `take_checks` disabled (`if false && ...`): the order test failed, and three integration tests failed (surfaces, unlock, eight requests).
4. The `reading` branch disabled: `a_locked_request_reads_authorized_and_says_not_to_run` failed.

## Tests run
`cargo fmt`, `cargo clippy -p arbitre-agents -p arbitre --all-targets --all-features -D warnings`, `cargo test -p arbitre-agents` (216 passed), `cargo test -p arbitre --all-features --test agents_exec` (30 passed), `npm test` in `crates/web/ui` (96 passed). Full `arbitre` test run: see the PR body.
