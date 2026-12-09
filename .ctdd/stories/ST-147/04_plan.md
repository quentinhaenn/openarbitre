# ST-147: plan

One PR, zone Std (capacity arithmetic; no authorization), tests first; owner writes skeleton and red tests; one fresh coder in two runs (T-1 to T-3, then T-4), owner checks `git diff --name-only <start>..HEAD` after each. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-plan` and `arbitre-cli`; `arbitre diff summarize`. Before merge (not a test): `plan.capacity.show` and `arbitre.roadmap.forecast` read-only on a copy of the pilot's store, compare with today's.

## T-1 events carry an environment (RG-147-1, RG-147-2)
Files: `plan/src/agenda.rs`, `day.rs`, `dayplan.rs`, `cli/src/wiring/calendar.rs`. RED TESTS (`plan/tests/day.rs`, fake agenda): `employer_meeting_does_not_reduce_personal` (CASE-147-1: personal 120, employer 300 for a 60-minute employer meeting on a base of 360/120); `unbound_event_reduces_both` (CASE-147-2: 60 off each); `none_env_subtracts_all` (the summed read keeps today's value). `calendar.rs` test `events_carry_the_account_environment` (two accounts: employer event reads `Some("employer")`, an unbound account's reads `None`).

## T-2 day override (RG-147-3, RG-147-4)
Files: `plan/src/dayplan.rs`, `lib.rs` (descriptors, `revalidate`), `day.rs`. RED TESTS (`plan/tests/plan.rs`): `capacity_set_with_date_overrides_only_that_day` (CASE-147-3: set employer `2026-01-12` 90; `capacities` for 2026-01-12 and 2026-01-19 gives 90 and 360); `capacity_show_with_date` (`{date:"2026-01-12"}` gives `minutes 90`, `base 360`, `overridden true`; the next Monday `360`, `360`, `false`); `capacity_set_date_must_be_a_date` (`"2026-13-01"`: `input_invalid`); `capacity_set_date_zero_closes_the_day` (a date override of 0 is accepted for both environments and gives capacity 0 that day); `revalidate_flags_a_bad_override` (`capacity_day/employer/2026-01-12` `minutes "1441"`: `bad_capacity`).

## T-3 block environment (RG-147-5)
Files: `plan/src/block.rs`, `blockact.rs`, `dayplan.rs`, `cli/src/wiring/arbitre_forecast.rs` (`blocks_of`, `week_of`). RED TESTS: `block_without_environment_reads_employer`; `block_set_with_personal_is_listed_personal`; `lunch_is_deducted_once` (CASE-147-4: employer 300, personal 120, summed 420); `forecast_week_of_personal_ignores_employer_blocks` (cli: `week_of(personal)` Monday 120 with an employer 60-minute block, was 60).

## T-4 forecast keys and repo filter (RG-147-6)
Files: `cli/src/wiring/arbitre_forecast.rs`. The owner confirms in the roadmap output which field names the repo of a milestone before writing the tests. RED TESTS: `two_projects_same_milestone_name_stay_apart` (repo `r1` milestone `v1` target `2026-02-01`, repo `r2` milestone `v1` target `2026-03-01`: two rows `v1`, with `repo` `r1` and `r2` and those targets); `repo_filter_keeps_only_that_repos_milestones` (input `repo: r1`: one row, repo `r1`); `milestone_filter_with_two_repos_returns_both_rows` (input `milestone: v1`: two rows). Existing forecast tests keep passing: a single repo gives identical rows plus `repo`.
Wrong case to try: key by name only; `two_projects_same_milestone_name_stay_apart` fails.

## Close
`07_review.md`, `docs/contract/ST-147.md`, `state.json`, project card; PR body: question 5 and the new record.
