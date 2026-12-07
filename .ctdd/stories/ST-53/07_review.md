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
- `diff.summary` is read with epic 3's final contract (ST-64): input `{pr, head}`, answer for the same head only (A-10). Absent action: allowed and reported `not_available`.
- Mutation testing is suspended this sprint: `crates/prs/src/rules.rs` (Full) and `crates/sources/src/pulls.rs` go to the catch-up session.

## Independent review

A fresh adversarial read of the diff against `main`, with the `reviewer` and `ponytail:ponytail-review` skills. Verdict: **merge after the fix below (done)**; nothing blocking is left.

### Checked and holding

- **Gate bypass.** `prs.merge` and `prs.account.set` are `pilot_only`: the generic `/api/<action>` route refuses them (`presence_required`), MCP and the CLI do not list them and the foundation refuses any author other than the interface user. `pilot/<action>` calls `window()` before anything else.
- **Client verdict.** `decision_input` removes `decision_state` and `decision_rules` before it injects its own; fail and unreadable fail closed. No other path sets a verdict.
- **Override reason.** Trimmed, 1 to 500 characters, no control character, checked first (so a blank reason is refused even on a pass). It is written as the `Decision-Override` trailer of the merge commit (visible on the PR) and in `override_reason` of the merge record. A reason on a pass or an absent summary is ignored, not recorded.
- **Merge pinning.** `merge_method=merge`, `sha=<head>`, `commit_title` and `commit_message` always sent; `-f` only, never `-F`. `decide` also re-reads the head.
- **Token.** `Token` has no `Debug` or `Display`; it goes only into the child's `GH_TOKEN`, other token variables removed; `gh auth token` runs with none; one account per environment, no ambient fallback.
- **Injection.** Locator, head, login and title are validated against a grammar before they reach argv, a path or the GraphQL text; a login cannot start with `-`.
- **Contract amendment.** Additive only (action names, record names, error ids, one port); no frozen type changed.
- **Mutations tried, all killed:** `decide` allowing an override without a reason (3 tests fail); `reason_ok` minimum 1 to 0 (2 tests fail); the gate no longer calling `with_decision` for `prs.merge` (survived at first, see R-1).

### Findings

- **R-1 (major, fixed).** `gate::go` calling `with_decision` for `prs.merge` was untested: the unit tests only covered `decision_input`. Without that call a client-sent `decision_state: pass` would reach the module, and with `diff.summary` present a fail would go unseen. Mutation survived. Fixed by `the_gate_drops_a_verdict_sent_by_the_client` in `tests_go.rs` (real route, spy records the input); it now fails under the mutation.
- **R-2 (minor, fixed).**** The verdict is read from `diff.summary` for the locator, not for the head the pilot saw. A head that moves in between is caught by `decide` and by `sha`, so it is a refusal, not a bypass; epic 3 should accept a head.
- **R-3 (minor, fixed).**** `confirm` after a lost answer treats any merged state as ours (another actor could have merged it) and may record an empty `merge_sha`. Ceiling accepted.
- **R-4 (minor, fixed).**** `reason_ok` accepts invisible non-whitespace characters (zero-width space), so a reason can look blank. Pilot's own input; a stricter grammar can wait.
- **R-5 (pre-existing).** `serve::routes::tests::calls_carry_the_interface_user_for_a_read_and_a_write` fails on this branch without my change (it needs the `arbitre.test` action, a `test-actions` feature test); not caused by this PR.
- **Ponytail.** `set_account` repeats the `storage_unavailable` mapping of `store_error` but the error types differ; leave. No other cut: `net: -0 lines possible.`

### Not run

`scripts/ci.sh` (repo rule); only `cargo test -p arbitre-prs`, `cargo test -p arbitre serve::` and `prs`, clippy and `cargo fmt --check`.

# Review, ST-53 PR 2: the interface (T-6 to T-8)

Phase 8 for the interface. The `reviewer` and `ponytail:ponytail-review` skills only hand back instructions, so I applied them by hand: the reviewer axes (specs, plan, tests, wrong cases) and the ponytail ladder (delete, reuse, shrink) on the diff of `st-53/ui` against `st-53/server`.

## Verdict: APPROVED, with the gap named below

## Conformance to the specs and the frames

| Rule or frame | Where | Status |
|---|---|---|
| 05a list: header sentence, columns PR / Project / Session / Checks, role words, `+a -d` | `screens/Prs.tsx`, `prs.ts` (`roleWords`, `checksWords`) | built; the "N decisions" count is left out (A-9) |
| 05a panel: breadcrumb with project, title, "Worked on by the session X, updated T ago", checks, merge state, Merge now, Hand to an agent, GitHub, footer | `PanelOf` | built; "What it decides" and "Rules that must hold" are one `NotYet prsSummary` plus the line "Decision check not available yet" |
| 05b window open: footer sentence changes, one click | `footerText`, `run` in `store.tsx` | built |
| 05c agent request: state "Agent merge requested #id", only "Open the agent's request" and GitHub | `agentRequest`, `PanelOf` | built |
| Hand to an agent | `GreyButton prsHand` | greyed, names ST-57 (A-9) |
| Merge anyway with a reason (A-10) | `PanelOf` (`refusal` block) | offered only for `pr_decision_failed` and `pr_decision_unreadable`, button off until the reason is non-blank, same window flow |
| Decision check not available yet | `mergedText`, panel line | built |
| RG-ST53-2.1 holder, fork never holds | `holder` | tested |
| RG-ST53-2.2 one confirmation naming session and step | `confirmText`, `PanelOf` | tested (text); the click flow is not |
| RG-ST53-5.x account per environment, "Reading as" | `Environment` | built |
| old list: Merge now off | `mergeOff` | tested |
| text from a PR rendered as text | JSX only, no `dangerouslySetInnerHTML` | by construction; `toPrList` test keeps `<img onerror>` literal |

## Wrong cases tried (the JS tests fail when the code is wrong)

| Broken code | Failing test |
|---|---|
| `cross_repo` ignored by `holder` | the holder test |
| old list allowed to merge (`mergeOff`) | the Merge now off test |
| Merge anyway offered for every refusal | the Merge anyway test |
| (found on the way) a locator `../x#1` accepted by `githubUrl` | fixed in `locatorParts` (`.` and `..` segments, no leading zero) |

## Findings and what was done

- U-1 (minor) `locatorParts` accepted `..` as owner or repo: fixed, tested.
- U-2 (ponytail) the old, draft and blocker conditions were computed in the component: one pure `mergeOff`, tested.
- U-3 (ponytail) a nested "decision" object on the page was considered and dropped: the page never sends a decision, the server's gate adds it (`mergeInput` has none, tested).
- `PR_SENTENCE` is merged into the existing refusal table of `card.ts` rather than a second table.

## Left open

- The screen and the panel (`.tsx`) have no DOM test: the repository tests only pure `.ts` (`node --test`). The click flows (confirmation, Merge anyway, account form) were checked by reading against frames 05a to 05c and by `tsc`, not by rendering them against a live `serve`. Worth one manual pass on the first real run.
- `read_at` is the page's own clock (the server list carries none); the list is read on open, on Refresh and every 60 s.
