# Implementation plan: ST-65 (v1)

One PR for server and interface (small); each task is testable alone.

### T-1: Action `arbitre.module.switch` (Full)
Descriptor and arm in `wiring/arbitre.rs`. Tests (`crates/cli/tests/modules.rs`, unit tests of the file): cases 1 to 5, case 3 with `Author::User` and with a session caller; the catalogue lists it with `pilot_only` true. Wrong cases to try: drop the pilot flag, negate `on`, skip the write when it changes.

### T-2: Gate round trip
Tests in `crates/cli/tests/serve.rs` (pattern of `a_pilot_only_action_is_refused_without_presence`): cases 6 and 7, and one applied switch with the window open.

### T-3: Contract doc
`CONTRIBUTING.md`: the ST-65 line.

### T-4: Interface logic
`greyed.ts` reasons and modules in the store; `greyed.test.ts` cases 8 to 10; store re-read after a switch.

### T-5: Interface screens
Settings section Modules; `NotYet` module-off sentence and **Turn on** link; route focus. Tests that fail if the link is dropped or the switch is optimistic.

### T-6: Build and review gate
`npm test`, `tsc`, `vite build`, commit `dist`; `07_review.md` (reviewer and ponytail-review).

## Order
T-1, T-2, T-3, T-4, T-5, T-6. `wiring/arbitre.rs` is Full (mutated in CI, 85%): the new lines are covered by T-1 and T-2.
