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
| RG-4.1 | Covered | `card.test.ts`: `go` in `waiting`, no `go` in `authorized`, `done` removed |
| PROP-3 | Covered | eight simultaneous requests, eight refusals, one launch in total |
| Matrix 6, 7 | Covered | critical request: `gesture_not_authorized`, then a later go runs |
| Matrix 2 | Covered | failure with the go kept still re-runs |

## Conformity to the plan
T-1 to T-5 done as planned. T-6: the contract line and the ST-37 decision record are edited. One deviation: the pilot's withdraw and grant need presence (the page's own route), so the unlock tests write the go into the store, as the rest of `agents_exec.rs` does; the grant and revoke actions themselves are ST-44's. `crates/web/dist` was not rebuilt (`tsc` and `vite` are not installed in this checkout); the page source is tested with `npm test`.

## Issues

### [MINOR] R-1: dist not rebuilt
- The tracked `crates/web/dist` bundle does not yet carry the `Authorize again` button. Action: rebuild with `npm run build` where the toolchain is installed (or let the CI or the next UI story do it).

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
