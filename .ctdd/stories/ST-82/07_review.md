# ST-82 review (phase 8)

## Verdict: APPROVED

UI only, light cycle. Reviewer pass and ponytail-review done. `npm test` 190 pass, `npm run build` leaves `crates/web/dist` equal to the committed bundle.

## Checks

| Point | Result |
|-------|--------|
| Clean up only on idle sessions | OK. `cleanable` reads `shown`, which the server derives (`agents_shown.rs`): idle = state inactive, no pending ask, so waiting-permission, waiting-answer, silent and working sessions are never stopped. |
| Pilot action | Same path as the row's Stop: `post('agents.session.stop')`, mutating and not `pilot_only` on the server (no Touch ID gate exists for Stop either). Disabled when sessions are unavailable. |
| PR filter heuristic | `ponytail:` comment in `prsOfProject`, ceiling and upgrade path named. |
| `memory.search` input | `{ project, words: '', kinds: [], include_withdrawn: false }`, identical to Knowledge.tsx. Gated on `can(...)`. |
| Avatar menu | Reuses `toggleWindow` of the chip, disabled when the window is closed. |
| AC-1 | `usePrLists` reads only environments with a login, empty when the prs module is off; badge hidden at 0. |
| Tests | No hollow test. One weak spot fixed below. |

## Findings

- MINOR R-1: `cleanable` re-checked `state` stopped/not_found, unreachable since `shownOf` already maps them to finished/not_found; and the test never exercised the case that matters (inactive but asking). Fixed.
- MINOR R-2 (not fixed, noted): orchestrator and "my agent" sessions idle between wakes are included in Clean up, as they already are by their row's Stop; retire has its own confirmation. A race (session turns working between render and click) is possible; the list refreshes on each store generation. Follow-up if it bites.
- ponytail-review: nothing else to cut. net: -2 lines possible (applied).

## Fixes after review

- `model.ts`: `cleanable` is `shownOf(s) === 'idle'` only.
- `model.test.ts`: adds an inactive session with `shown: 'waiting_answer'`; wrong case tried (filter on `state === 'inactive'`): the test fails, restored, passes.
