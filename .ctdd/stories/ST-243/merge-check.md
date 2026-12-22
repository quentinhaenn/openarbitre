# ST-243 - A merge never skips the decision check in silence

**Waits for the pilot's go: it changes the merge gate. No product code yet; the red tests are written, not run.** Does not wait for the rest of ST-243.

## Today

The page's merge asks for the decision check, which belongs to the module `diff`. With that module off, the check is not made and the merge goes through, marked `not_available`. Any program that can run `anvil` can turn the module off, and **it is off in a new store**. By reading `with_decision` and `decision_input` (`crates/cli/src/serve/gate.rs`); not tried on a merge.

This was a written choice: ST-53, `02_specs.md` RG-ST53-3.8 and row 49, from before the check existed. The review of ST-64 (F-6) called it "a silent fail-open".

## Change

With no decision check to call, the gate sends `unreadable` instead of nothing. The merge is then refused with `pr_decision_unreadable`, which exists, and **Merge anyway** asks for a written reason, kept in the commit and in the journal.

| Contract | Before | After |
|---|---|---|
| `prs.merge` from the page, module `diff` off | merged, `decision_check = not_available` | refused `pr_decision_unreadable`; with a reason, merged and `overridden` |
| text of `pr_decision_unreadable` | "could not be read" | "could not be read, or the Diff module is off" |

No new id, no new field. RG-ST53-3.8 and its rows 49 and 51 are rewritten with the code.

**Cost:** while the module is off, every merge from the page needs a reason. Turning the module on removes it.

## Plan

1. `decision_input`: `None` gives `("unreadable", Vec::new())`.
2. The sentence, in `crates/prs/src/rules.rs` and `crates/web/ui/src/prs.ts`.
3. ST-53's three lines, and the doc comment of `decision_input`.

## Red tests

- `gate.rs`, `with_no_summary_action_the_verdict_is_unreadable_and_the_clients_is_dropped`: replaces a test that required the opposite.
- `serve/tests_go.rs`, `the_gate_drops_a_verdict_sent_by_the_client`: the same, through the whole gate.
- `prs.test.ts`, `an unreadable decision summary names the module that may be off`.

Unchanged: `prs_tests.rs` keeps `not_available` for a call made without the gate. `prs.merge` is `pilot_only`, so only the page reaches it.

## Not covered

**A merge an agent asks for never meets the decision check**, module on or off. The agent requests a command (scope `merge`), the pilot authorises it in the page, and it runs `gh`. The gate calls the check for `prs.merge` only. Reported by the session that works on the merge rules, consistent with the code read here. It is a separate decision.

Agreed with that session (`b-diff-2212b`): no overlap in `gate.rs`. Its own change makes `base` a required input of `prs.merge`: whoever merges second adds it to the inputs of `tests_go.rs`.
