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

## Amendment 2026-12-11 (devil's advocate against main 863d6b47; pilot decision 3)

Pilot decision 3: a `rejected` decision fails `prs.merge`, `to_review` does not. Chantier 2 ST-118 and ST-142 are on main. Skeleton committed with the red tests: `SummaryDecision::digest` and `Summary::reviewed` in `crates/diff/src/summary.rs` (`todo!`); nothing else (the wiring has no stub: `diff.review` simply does not exist yet).

### What the DA changed
- **F-1, blocking.** The gate recomputes with `diff.summarize` (`gate.rs` `with_decision`, constant `SUMMARIZE`), never `diff.summary`. Reviews are therefore resolved in **both** actions: `diff.summary` and `diff.summarize` (and `summarize_output`, `wiring/diff.rs`). Without it a rejection never reaches `prs.merge`.
- **F-2.** `read_summary` already fails a merge on `review == "rejected"` and reads an unknown word as `unreadable` (`gate.rs`, tests `gate/st118_tests.rs`). T-4 shrinks to the `: <reason>` suffix of the rule line.
- Decision ids are `<category>:<subject>` (`public_api:src/a.rs`, `dependency:Cargo.toml:serde`); tests use real ones. `verdict::{key, prefix, resolve, Review, valid_reason}` is reused as is.

### Design
- **Digest** (RG-149-1): `SummaryDecision::digest()` as in the spec, derived from the decision's fields. The stored summary body (`to_value`/`to_body`/`from_body`) is **unchanged**: no digest, no review in it, so stored bodies and the `body_encodes_decisions_literally` test keep their shape. (Note for the coder: the extractor's `Decision.digest`, `1:<64 hex>`, exists but is dropped before `SummaryDecision`; the spec keeps the derived one, which also works on summaries stored before this story.)
- **`Summary::reviewed(&[Review]) -> Value`** (pure, `arbitre-diff`): `to_value()` plus, on each decision, `digest` and `review` (`accepted`/`rejected`/`to_review`) with `reason` and `reviewed_head` when a review applies (`verdict::resolve` on `(id, digest, summary)`), and `stale_reviews` (list of objects with at least `decision`, `state`, `digest`, `head`) only when non-empty. `output_schema()` gains these as optional properties; `summarize_output` inherits them.
- **`diff.summary` and `diff.summarize`**: read the reviews of the PR (`view.records("review")` with the id prefix `verdict::prefix(pr)`, bodies through `Review::from_body`, unreadable ones ignored) and return `summary.reviewed(&reviews)`. `diff.summarize` without `pr` resolves against no reviews (decisions still carry `digest` and `review: "to_review"`). The stored record is still `to_body` of the unreviewed summary.
- **`diff.review`**: `pilot_only`, `mutating`. Input `{pr, head, decision, digest, state (enum accepted|rejected|to_review), reason?}`; output `{decision, state}`. Order: `pr`/`head` grammar (`pr_input_invalid`), `reason` (`verdict::valid_reason`, none with `to_review`, 200 characters, no control character: `review_reason_invalid`), then the stored summary of `head` (`stored`) must hold `(decision, digest)` (`review_stale`, nothing written). Writes record `diff/review/<verdict::key(pr, decision)>`, field `body` = `Review { decision, state, reason, head, digest, summary: <the decision's summary text>, at: clock.now() }.to_body()`; same key overwrites (last review wins). The `execute` arm must come before the `_ => diff.check` fallback (an unknown name currently runs `diff.check`). New file `crates/cli/tests/pilot_only/ST-149.txt` lists it for the conformance read.
- **Gate (T-4)**: in `read_summary`, a rejected decision names `decision <id>` plus `: <reason>` when `reason` is a non-empty string; line breaks of the id and of the reason become spaces (the rules are newline-joined). Nothing else moves; `decision_input` already drops client-sent `decision_*`.
- Ceiling for the PR body (`ponytail:`): `diff.review` checks the stored summary of `head`, not one computed offline from the clone; a head never summarized is `review_stale` until `diff.summarize` stores it.

### Red tests (and why each fails now)
`crates/diff/tests/digest_st149.rs` (T-1; `todo!`): `digest_is_the_literal_16_hex_of_category_summary_and_files` (`c25d1cac7605eae7`, computed once with `shasum`), `digest_ignores_file_order` (`fb44358cbd9f53b5` both orders), `digest_changes_with_the_summary`, `digest_changes_with_the_category`, `digest_ignores_risk_coverage_id_and_locations`.

`crates/diff/tests/review_st149.rs` (T-3, pure; `todo!`): `each_decision_carries_its_digest_and_its_review` (d1 rejected `too wide` with `reviewed_head`; d2 `to_review` with no `reason`/`reviewed_head`; no `stale_reviews`), `an_accepted_review_has_no_reason`, `a_review_with_an_old_digest_is_stale_not_applied` (CASE-149-2), `a_review_of_a_removed_decision_is_listed_apart`, `the_rest_of_the_summary_is_unchanged`.

`crates/cli/src/wiring/diff_review_tests.rs` (T-2, T-3 on the real `Diff` module and a real store; a stored summary stands in for the clone): `review_is_stored_and_read_back` (record body decodes to the exact `Review`, `at` 5000), `review_of_an_unknown_decision_is_stale`, `review_with_old_digest_is_stale`, `review_of_a_head_without_a_stored_summary_is_stale`, `to_review_with_a_reason_is_refused` (CASE-149-3), `a_reason_of_201_characters_is_refused_and_200_is_kept` (CASE-149-4), `a_reason_with_a_control_character_is_refused`, `last_review_wins`, `diff_review_is_pilot_only_and_mutating`, `summary_lists_the_review_of_each_decision`, `stale_reviews_are_listed_apart`, `a_review_of_another_pr_does_not_apply` (`#1` against `#12`, both directions). Today they fail on the `digest` stub or because `diff.review` falls through to `diff.check`.

`crates/cli/src/serve/gate/st149_tests.rs` (F-1, the proof through the real path): `a_rejected_review_fails_the_merge_through_the_real_summarize`: a git clone registered under `acme/app`, the real dispatcher and `diff.summarize`; first `pass` and the decision `public_api:src/a.rs` is `to_review` with a `digest`; a planted rejected review (the record `diff.review` writes) gives `decision_state == "fail"` and `decision_rules == "decision public_api:src/a.rs: too wide"`; an accepted one written over it gives `pass`. Fails today at the missing `review` on the `diff.summarize` output. Side effect: `summarize` fills the blob cache in the user's data directory (`cache_db()`), content-addressed and harmless.

`crates/cli/src/serve/gate/st118_tests.rs` (T-4): `a_rejected_decision_names_its_reason`, `a_reason_cannot_add_a_rule_line` fail now. Pins that already pass and must stay: `an_empty_reason_names_only_the_id`, `a_reason_on_an_accepted_decision_is_not_a_rule`.

`crates/cli/tests/pilot_only/ST-149.txt`: `the_test_action_lists_the_pilot_only_names_of_the_catalogue` fails until `diff.review` exists.

### Contested tests
None rewritten. To check on return (the output gains keys): `crates/cli/tests/diff_summary.rs`, `crates/cli/tests/conformance.rs`, `crates/diff/tests/summary_st118.rs`; if one compares a whole decision object, the owner decides.

Wrong cases to try (coder, then owner): resolve reviews in `diff.summary` only (the chain test fails); apply a review whose digest differs (`a_review_with_an_old_digest_is_stale_not_applied`, `stale_reviews_are_listed_apart` fail); drop the trailing `/` of `prefix` (`a_review_of_another_pr_does_not_apply` fails).
