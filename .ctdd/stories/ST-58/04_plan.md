# Implementation plan: ST-58, Defer a request

Version 2 (DA findings F-1 to F-6 folded). Two PRs: docs (phases 1 to 5), code (phases 6 to 8). Work item `st-58`.

## Technical context
- Codebase: `arbitre-agents` (`pilot.rs`), `arbitre` wiring (`agents_pilot.rs`, `agents_reply.rs`, `agents.rs`), the React page.
- Patterns: pure rule + wiring write, unit tests in the wiring `tests` module with the real sqlite store and `SimClock`, `node:test` for the page.
- Tests that fail when the code is wrong: literal expected values (timestamps from `SimClock`), field-by-field comparison before and after.

## Pre-plan analysis

### Over-engineering avoided
- No new state, record, error id, or action beyond one; "Show now" is `minutes` 0.
- No server ordering (A-2); no timezone on the server (A-3).

### Under-engineering flagged
- The CLI list does not reorder (A-2); said in the PR body.
- Browser and server clocks are compared (same host in practice); noted in the rule's doc line.

### Risks
| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | Tests that list pilot actions or count the catalogue fail | Certain | Red | T-3 updates them (`tests/pilot.rs`, `serve/tests_go.rs`, conformance) |
| R-2 | The defer write is read as a change by other readers (`modified_at`, watchers) | Low | Wrong ordering | INV-1 test; `modified_at` untouched |
| R-3 | Epic 2 edits `pilot.rs` | Low | Merge conflict | Append at the end of the pilot rules; merge main in |
| R-4 | The timer for expiry fires late or never | Low | Row stays low | Pure `byDeferral` takes `now`; the timer only re-reads it |

## Tasks

### T-1: the rule
- Zone: Full. Refs: RG-1.1, RG-1.3, INV-1, INV-3. Depends: none.
- Do: `DEFER_MAX_MINUTES`, `Extension.deferred_until` (parse), `pilot::defer`; unit tests: nominal (`now + m*60000`), 0 clears, clamp at 10081, done, deleted, agent-addressed refused; executing, authorized, stale allowed.
- Done when: `cargo test -p arbitre-agents` green. Size S.

### T-2: the action and the reading
- Zone: Full (action), Std (show). Refs: RG-1.2, RG-1.4, RG-2.1, INV-1 to INV-3. Depends: T-1.
- Do: `DEFER` descriptor (`pilot()`, schema `minutes` 0 to 10080), dispatch, `defer_gesture` (one-field write, `changed`), `show` field; tests in `agents_pilot.rs`: nominal with every INV-1 field compared, re-defer, clear, clear on none (`changed` false, no write), refusals write nothing, unknown id, `agents.reply` identical, descriptor flags and bounds, show output.
- Done when: `cargo test -p arbitre --all-features` green for these. Size S.

### T-3: catalogue lists and contract
- Zone: Full (tests). Refs: R-1. Depends: T-2.
- Do: add the name to `crates/cli/tests/pilot.rs`, `serve/tests_go.rs` (the "other pilot answers" test); `CONTRIBUTING.md` glossary line and amendment line; run the crate tests and fix any other list.
- Done when: all `arbitre` tests green. Size S.

### T-4: the page
- Zone: Gen. Refs: RG-2.2, RG-3.1 to RG-3.3. Depends: T-2 (names only).
- Do: `card.ts` (`deferredUntil`, `Action` defer, `pilotCall`, `isDeferred`, `byDeferral`, `deferChoices`, `deferredLine`), `store.tsx` (order and expiry timer), `Panel.tsx` (buttons, "Show now", greyed fallback), `Needs.tsx` (row line), `greyed.ts` (`remind.story`); `card.test.ts` rows; `npm ci`, `npm test`, `tsc --noEmit`, `vite build`, commit `crates/web/dist`.
- Done when: npm steps green, dist rebuilt. Size M.

### T-5: wrong cases, review
- Break the code once per behaviour (rule offset, clear, refusal, ordering, choices), watch each test fail, restore; `07_review.md` (reviewer and ponytail-review); `cargo fmt --check`, `clippy`, tests for `arbitre-agents` and `arbitre`; PR body. Size S.

## Order
T-1 -> T-2 -> T-3; T-4 after T-2; T-5 last.
