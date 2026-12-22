# ST-243 - A merge never skips the decision check in silence

**No product code yet; the red tests are written, not run.** It changes the merge gate, so the contract rows below are the pilot's to sign. Does not wait for the rest of ST-243.

## Today

The page's merge asks for the decision check, which belongs to the module `diff`. With that module off, the check is not made and the merge goes through, marked `not_available`. Any program that can run `anvil` can turn the module off, and **it is off in a new store**. By reading `with_decision` and `decision_input` (`crates/cli/src/serve/gate.rs`); not tried on a merge.

This was a written choice: ST-53, `02_specs.md` RG-ST53-3.8 and row 49, from before the check existed. The review of ST-64 (F-6) called it "a silent fail-open".

## Change

With no decision check to call, the gate sends `not_made` instead of nothing. The merge is refused, says why, and **Merge anyway** asks for a written reason.

| Contract | Before | After |
|---|---|---|
| `prs.merge` from the page, module `diff` off | merged, `decision_check = not_available` | refused; with a reason, merged and `overridden` |
| new refusal `pr_decision_not_made` | none | "the decision check was not made: the Diff module is off" |
| `decision_state`, set by the gate only | `pass`, `fail`, `unreadable` | also `not_made` |
| commit line `Decision-Check:`, journal field `override_check` | `fail (...)`, `unreadable` | also `not made (diff module off)`, `not_made` |

A first version reused `pr_decision_unreadable`. It would have told the pilot, and the history, that a summary was broken when none had been made.

RG-ST53-3.8 and its rows 49 and 51 are rewritten with the code.

**Cost:** while the module is off, every merge from the page needs a reason. Turning the module on removes it.

### The pilot's conditions, as relayed on 2026-12-22

| Condition | How it is met | Check |
|---|---|---|
| mandatory | the server refuses without it. Blank, spaces or invisible characters are refused too (`reason_ok`) | `prs_tests.rs`, new test |
| explicit | one line he types, 1 to 500 characters, never filled in for him | read: `MergeBox.tsx` starts it empty |
| recorded in the history | in the merge commit and in the journal's merge record, with what the check was | same test |
| visible before the confirmation | the first click merges nothing. The box then shows that the check was not made and why, above the reason and the "Merge anyway" button | `prs.test.ts` for the sentence; the page is to be looked at once built |
| reserved to the pilot | `prs.merge` is `pilot_only`: only the page's pilot route, with the open Touch ID window | exists: `the_generic_route_refuses_a_merge`, `a_merge_with_the_window_closed_never_reaches_the_action` |

## Plan

1. `Verdict::NotMade` and `Refusal::DecisionNotMade` (`crates/prs/src/rules.rs`): refusal, sentence, commit line.
2. `decision_input`: `None` gives `("not_made", Vec::new())`; `verdict_of` and `override_check` in `wiring/prs.rs`.
3. The page: the sentence, and `mergeAnywayOffered`.
4. ST-53's three lines, the doc comments of `decision_input` and `decide`.

## Red tests

- `gate.rs`, `with_no_summary_action_the_verdict_is_not_made_and_the_clients_is_dropped`: replaces a test that required the opposite.
- `serve/tests_go.rs`, `the_gate_drops_a_verdict_sent_by_the_client`: the same, through the whole gate.
- `prs_tests.rs`, `a_check_that_was_not_made_needs_a_reason_kept_in_the_commit_and_the_journal`.
- `prs.test.ts`, `a decision check that was not made says so and why, and Merge anyway is offered`.

Unchanged: `prs_tests.rs` keeps `not_available` for a call made without the gate; nothing but the page reaches `prs.merge`.

## Not covered

**A merge an agent asks for never meets the decision check**, module on or off. The agent requests a command (scope `merge`), the pilot authorises it in the page, and it runs `gh`. The gate calls the check for `prs.merge` only. Reported by the session that works on the merge rules, consistent with the code read here. It is a separate decision.

Agreed with that session (`b-diff-2212b`): no overlap in `gate.rs`. Its own change makes `base` a required input of `prs.merge`: whoever merges second adds it to the inputs of `tests_go.rs`.
