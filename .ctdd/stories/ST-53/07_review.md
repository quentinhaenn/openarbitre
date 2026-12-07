# Review, ST-53 Pull requests for me: PR 1 (server, T-1 to T-5)

Phase 8, run with the `reviewer` and `ponytail:ponytail-review` skills on the diff of `st-53/server` against `st-53/story`. The interface (T-6 to T-8) has its own review at its gate.

## Verdict: APPROVED (after the changes below)

The server part follows the plan and the specs. Findings applied; gaps left are named, none blocks the merge.

## Conformance to the specs

| Rule | Status | Where it is proven |
|---|---|---|
| RG-ST53-3.2, 3.3 (guard rows 1 to 10, order) | covered | `crates/prs/tests/rules.rs`, `blocker == decide` test |
| RG-ST53-3.4 (merge call, `sha`, explicit title and message, `-f` never `-F`) | covered | `crates/sources/tests/pulls.rs` (literal argv), `prs_tests.rs` (row 24, 23) |
| RG-ST53-3.5 (lost answer re-read) | covered | `a_lost_answer_is_settled_by_reading_again`, `pulls.rs` timeout test |
| RG-ST53-3.6 (record, `recorded`) | partial | record fields and single record tested; the write failure after a merge (matrix row 22) has no test: the real store cannot be made to fail from a unit test without a fault injector. Code path: `ctx.store.apply(..).is_ok()`. |
| RG-ST53-3.8 (gate verdict) | covered | `decision_tests` in `serve/gate.rs` (client key dropped, fail names rules, weakened-only passes, unreadable), `prs_tests.rs` rows 47 to 53 |
| RG-ST53-3.9 (Merge anyway) | covered | `prs_tests.rs` rows 54 to 59 |
| RG-ST53-5.x (accounts) | covered | rows 37 to 43, 40, 41; token env isolation in `pulls.rs` |
| RG-ST53-1.7 (single flight) | covered | `Flight` test in `serve/refresh.rs`; the route picks the flight by `environment` (read, not run end to end: gap, low risk) |
| Window and pilot-only | covered | `tests_go.rs`: closed window never reaches the action, open window reaches it once, generic route refuses |

INV-ST53-1 to 12 each have at least one test above (guard order, `sha` always sent, token never in argv, one account per environment, verdict from the gate only, reason required).

## Wrong cases tried (the test fails when the code is wrong)

| Broken code | Tests that failed |
|---|---|
| `-F` instead of `-f` for the message | 2 in `pulls.rs` |
| `sha` dropped from the merge call | 2 in `pulls.rs` |
| ambient token variables not removed from the child | 1 in `pulls.rs` |
| 409 mapped to forbidden instead of head moved | 1 in `pulls.rs` |
| client `decision_*` kept by the gate | `client_decision_is_dropped_when_no_summary_exists` |
| window not checked in `go` | `a_merge_with_the_window_closed_never_reaches_the_action` |
| lost answer read as success | `a_lost_answer_is_settled_by_reading_again` |
| verdict ignored by the module | `a_failed_verdict_refuses_and_names_the_rules` |
| environment ignored (always employer) | `the_list_of_an_environment_is_read_with_its_own_account` |
| T-1: each guard row, order, override rules | `crates/prs/tests/rules.rs` (see T-1 notes in `state.json`) |

## Findings and what was done

- R-1 (minor, ponytail) `prs.rs`: `merge_error` repeated the `forge_unreachable` and `pr_not_found` constructors of `read_error`. Now calls `read_error`.
- R-2 (minor, ponytail) `prs.rs`: the `overridden` boolean repeated `checked == Overridden`. Removed.
- R-3 (major, conformance of the catalogue) the first draft put a nested object and an optional list in the `prs.merge` input; the catalogue refuses both. The verdict travels as `decision_state` and `decision_rules` (one rule per line). Documented in the decision record.
- R-4 (minor) `Flight` extracted from `refresh.rs` so the source refresh and the two `prs.list` environments use one mechanism; the existing `joined` is unchanged for callers.
- Plan documents still say `arbitre-prs` depends on core and `serde_json`: it has no dependency. Corrected in the decision record (`docs/decisions/ST-53-pull-requests.md`).

## Left open (named, not blocking)

- Matrix row 22 (record write fails after the merge): no test; see above.
- `Network` has no forge member, so `prs.list` makes a `gh` call without a declared network (A-7). The conformance outcome is in the PR body; no change to `Network` without Quentin's go.
- The shape read from `diff.summary` (`verdict`, `rules[{name, state}]`) is an assumption (A-10), to confirm when epic 3 lands it. Absent action: allowed and reported `not_available`.
- Mutation testing is suspended this sprint: `crates/prs/src/rules.rs` (Full) and `crates/sources/src/pulls.rs` go to the catch-up session.
