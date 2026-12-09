# ST-149: plan

One PR, zone Full (merge authorization). Tests first; owner writes skeleton and red tests against ST-118's final names; one fresh coder; owner checks `git diff --name-only <start>..HEAD`. Devil's advocate on this plan: pending. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-diff` and `arbitre-cli`; `arbitre diff summarize`.

## T-1 digest (RG-149-1, AC-1)
Files: `diff/src/summary.rs`. Reuse: `sha2` (already in the workspace; `arbitre-diff` adds it only if absent: a dependency note in the PR). RED TESTS (`diff/tests/summary.rs`): `digest_is_16_hex` (length 16, lowercase hex); `digest_ignores_file_order` (`["b.rs","a.rs"]` equals `["a.rs","b.rs"]`); `digest_changes_with_summary` (`"New endpoint"` against `"New route"` differ); `digest_ignores_risk_and_coverage` (same decision, risk `high` then `low`: equal). A literal: category `public_api`, summary `New endpoint`, files `["a.rs"]` gives the 16 hex characters the owner computes once and writes in the test.

## T-2 `diff.review` (RG-149-2..4)
Files: `cli/src/wiring/diff.rs`. Reuse: `verdict::{key, valid_reason, Review}`, `stored(view, head)`. RED TESTS (`wiring/diff.rs` tests with the fixture repo of `crates/diff` tests): `review_is_stored_and_read_back` (state `rejected`, reason `too wide`: the record body decodes to that `Review`); `review_of_an_unknown_decision_is_stale` (id `d9`: `review_stale`, nothing written); `review_with_old_digest_is_stale` (CASE-149-2); `to_review_with_a_reason_is_refused` (CASE-149-3, id `review_reason_invalid`); `reason_of_201_characters_is_refused` (CASE-149-4); `last_review_wins` (accepted then rejected: reads `rejected`); `diff_review_is_pilot_only` (descriptor flags `(mutating, pilot_only) == (true, true)`); `cli_refuses_diff_review` (`pilot_only`).

## T-3 `diff.summary` resolves (RG-149-5)
Files: `cli/src/wiring/diff.rs`, `diff/src/summary.rs` (`to_value`). RED TESTS: `summary_lists_the_review_of_each_decision` (d1 rejected, d2 none: `review` `rejected` and `to_review`, `reviewed_head` set on d1 only); `stale_reviews_are_listed_apart` (a review for a removed decision: `stale_reviews == [{decision:"d3", ...}]`); `a_review_of_another_pr_does_not_apply` (`o/r#1` against `o/r#12`: the `prefix` trailing slash keeps them apart).

## T-4 the gate (RG-149-6, INV-149-2)
Files: `serve/gate.rs` (`read_summary`, `decision_input`), `gate.rs` tests `decision_tests`. RED TESTS: `a_rejected_decision_fails_the_merge` (summary verdict `pass`, rules `[]`, decisions `[{id:"d1", review:"rejected", reason:"too wide"}]`: `decision_state == "fail"`, `decision_rules == "decision d1: too wide"`); `to_review_and_accepted_do_not_fail` (both: `pass`); `rejected_without_reason_names_the_id` (`"decision d1"`); `client_decision_state_is_still_dropped` (existing); `a_summary_without_decisions_is_unchanged` (an old body: verdict-only behaviour, as `weakened_only_is_a_pass`).
Wrong case to try: apply a review whose digest differs; `a_review_with_old_digest_is_stale` and CASE-149-2 fail.

## Close
`07_review.md`, `docs/contract/ST-149.md`, `state.json`, project card; PR body states question 3.
