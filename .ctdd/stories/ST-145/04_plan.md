# ST-145: plan

One PR, zone Std, light cycle (`docs/decisions/light-cycle.md`). Tests first: owner writes the red tests in their own commit; one fresh coder; owner checks `git diff --name-only <start>..HEAD`. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-plan`, `arbitre-inbox`, `arbitre-cli`; `arbitre diff summarize`.

## T-1 `capacity.show` input (RG-145-1, RG-145-2)
Brief: `plan/src/lib.rs:949-954`, `dayplan.rs:229-263`. Reuse `environment_prop`.
RED TESTS (`plan/tests/plan.rs`, via the catalogue and `conforms`): `capacity_show_accepts_environment` (`{"environment":"personal"}` conforms); `capacity_show_refuses_unknown_environment` (`{"environment":"x"}` fails `conforms`); `capacity_show_output_has_no_environment_key` (the shown object's keys are exactly `minutes,mon,tue,wed,thu,fri,sat,sun`); `capacity_show_personal_unset_is_all_zero` (`minutes 0`, every weekday 0); `capacity_show_employer_default` (`minutes 360`, `mon..fri 360`, `sat 0`, `sun 0`). Inter-module: `cli/src/wiring/arbitre_forecast.rs` test `week_of_reads_personal` unchanged.

## T-2 memory regressions (AC-2)
Brief: no production code unless chantier 1 `fill_defaults` is missing on a path. Files: `cli/tests/serve.rs`.
RED TESTS: `http_search_without_states_succeeds` (`GET /api/arbitre.memory.search?input={"project":"p"}` with page evidence: status 200, no `input_invalid`); `pilot_answer_without_lists_passes_conforms` (`POST /api/pilot/arbitre.memory.answer` with `{"input":{"question":"mq-0","option":"accept"}}`, window open: the id is `memory_question_unknown`, not `input_invalid`); `mcp_and_http_search_equal` (same data both ways).

## T-3 `revalidate` (RG-145-3)
Files: `plan/src/lib.rs:1060-1069`.
RED TESTS (`plan/tests/plan.rs`): `revalidate_accepts_personal_zero` (settings `capacity-personal`, `minutes "0"`: no problem); `revalidate_refuses_employer_zero` (`capacity`, `"0"`: one problem id `bad_capacity`, message `minutes: 0`); `revalidate_refuses_personal_1441` (message `minutes: 1441`); `revalidate_still_flags_a_bad_weekday` (`capacity`, `mon "1441"`: `mon: 1441`).

## T-4 `accept` target (RG-145-4)
Files: `inbox/src/lib.rs:529-585`, descriptor text `:736`.
RED TESTS (`inbox/tests/inbox.rs`): `accept_sets_status_backlog`, `accept_sets_status_story`, `accept_drop_closes_the_item` (list `drop` holds it), `accept_without_target_keeps_new`, `accept_skips_a_changed_proposal` (existing behaviour, `proposal_changed`). The owner rewrites the existing accept tests that assert `status == "new"` after an accept with a target, in their own commit (a contested test, visible in the PR).
Wrong case to try: ignore `proposal_to`; `accept_sets_status_backlog` fails.

## Close
Light: `07_review.md` real review, `state.json`, project card; PR body states question 4.

## Amendment 2026-12-11 (devil's advocate on main 863d6b47, pilot decisions)
- T-1 reduced: the input already declares `environment` (`plan/src/lib.rs:959`). Left: drop `environment` from the declared output (`dayplan.rs` `capacity_show_props`). Red test: `capacity_show_output_declares_no_environment` (checks the descriptor, not the returned object).
- T-2 dropped: `arbitre.memory.search` and `.answer` were removed by chantier 3.
- T-3 red tests: `revalidate_accepts_personal_zero` (red), `revalidate_refuses_employer_zero`, `revalidate_refuses_personal_1441` (guards). Reuse `dayplan`'s per-environment decode (`decode_default` logic: `capacity-personal` 0..1440, `capacity` 1..1440).
- T-4 (pilot decision 4): accept sets the status to `proposal_to` when present. Red tests in `inbox/tests/inbox.rs`: `accept_sets_status_story`, `accept_drop_closes_the_item`, `accept_without_target_keeps_new`; the old `accept_applies_text_and_ref_keeps_the_status_and_clears_the_proposal` is rewritten by the owner as `accept_applies_text_ref_and_target_and_clears_the_proposal` (contested test). Update the descriptor summary (`inbox/src/lib.rs:739`) and the doc comment of `accept`.
