# Review: ST-59, Slipped from yesterday and capacity

Phase 8 applied by hand: the `reviewer` and `ponytail:ponytail-review` skills returned instructions only; their axes and formats were applied to the diff `origin/main..st-59/story`. Mutation testing is suspended this sprint (`AGENTS.md`): the evidence is "wrong case tried" per behaviour, listed in `pr_body.md`.

## Verdict: APPROVED after the fix below

## Conformity with the specs

| Rule | Status | Evidence |
|---|---|---|
| RG-ST59-1 planned day | Covered | `slipped_later_and_the_planned_day`, `planned_and_remove_planned_exclude_each_other_and_count_as_a_change`, `a_bad_stored_day_or_capacity_reads_as_unset_and_revalidate_names_it` |
| RG-ST59-2 slipped, later | Covered | same, plus unit tests in `day.rs` (strict boundaries), done never slips |
| RG-ST59-3 capacity | Covered | `capacity_defaults_to_six_hours_and_refuses_out_of_range` (0, 1441, -5, missing) |
| RG-ST59-4 day summary | Covered | `day_counts_the_load_against_the_capacity_without_later_tasks`, `a_first_task_longer_than_the_day_stays` |
| RG-ST59-5 proposal | Covered | `overflow_is_the_tail_after_the_fitting_prefix_and_writes_nothing` (load = capacity, +1 min, reads write nothing) |
| RG-ST59-6 push | Covered | `push_moves_exactly_the_shown_tasks_and_bring_back_undoes_it`, `push_refuses_a_list_that_is_not_the_one_shown_and_writes_nothing` (partial, extra, duplicate, prefix, empty, other) |
| Case 12 time zone | Covered | CLI `slipped_capacity_overflow_and_push_through_the_binary` (Tokyo) |

Plan: T-1 to T-7 as written, one extra file `dayplan.rs` (actions in their own file, `actions.rs` untouched). DA F-1 (move to the visible neighbour) applied and tested (`neighbourPosition`); F-2 (exact ids) applied and tested; F-3 (u64 sums) applied.

## Issues

### [MINOR] R-1 : The React screen has no render test
- The interface tests are pure helpers (`model.test.ts`); the component wiring (dialog, buttons) is checked by `tsc`, the build and the real server contract tests, not by a DOM test. The repository has no DOM test harness; adding one is out of this story. Accepted.

### [MINOR] R-2 : "Tasks without a time first" and "slipped listed first" are not done
- Both stated out of scope in `01_story.md` and arbitrations A-1, A-3.

## Ponytail review

- `dayplan.rs:L29-35: shrink: `count` and `minutes` are the same function. One `int(impl TryInto<i64>)`. (applied)
- `dayplan.rs`, `capacity_set`: round trip through `to_string` for the range check is a few characters shorter than a second range constant; kept, one source for the bounds.
- No new dependency, no type, no trait; `fits` is the single rule behind the line, `over` and the proposal.

net: -4 lines possible (applied).
