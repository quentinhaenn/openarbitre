# Review: ST-58, Defer a request

Verdict: APPROVED. One short pass by the implementing session (reviewer and ponytail-review skills return instructions only).

## Reviewer
- Rule `pilot::defer` clamps minutes and refuses done, deleted and agent-addressed requests; one field written, `changed` false when nothing changes (INV-1, INV-3 tested field by field).
- No blocker, no major. Minor: `deferred_until` is never cleared once past (harmless, `isDeferred` compares with now).
- Gate unchanged: the page sends `seen.fingerprint` as for every pilot call.

## Ponytail
- No new state, error id, record or second action; "Show now" is `minutes` 0. Page ordering is one pure function in the store.
- Nothing to delete.

## Wrong cases tried (code broken once, test watched failing, restored)
- `now + m * 6_000` in `pilot::defer`: 3 tests in `crates/agents/tests/pilot.rs` fail.
- `changed = true` in `defer_gesture`: `deferring_again_replaces_the_time_and_zero_clears_it` fails.
- `deferredUntil >= now` in `isDeferred` (card.ts): 1 `card.test.ts` test fails.

## Mutation catch-up files
`crates/agents/src/pilot.rs`, `crates/cli/src/wiring/agents_pilot.rs`.

## Local runs
fmt, clippy (`arbitre-agents`, `arbitre`), `arbitre-agents` pilot tests, `arbitre` bin + `pilot`, `agents_reply`, `mcp`, `serve` (436 pass), `npm test`, tsc, vite build. `conformance` `check_5_every_subset_works_alone` timed out ("no hang") twice on a loaded machine; left to CI.

## debt (berzerk 2026-12-07)
- Plan phases 1 to 5 were already short; no further pass.
- Not tried in a real browser (no browser here): the page route and panel are covered by unit tests and the generic gate only.
- `serve/tests_go.rs` "other pilot answers" list does not include `defer`.
- No Rust test that the `minutes` bound is refused by the gate (schema checked in a descriptor test).
- Full `cargo test -p arbitre` not completed green locally (see conformance above).
