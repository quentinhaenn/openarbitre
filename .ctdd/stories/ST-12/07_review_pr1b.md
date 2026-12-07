# Review, PR 1b (T-4 to T-6): the week plan

Diff: `week.rs`, `weekplan.rs`, `dayplan.rs` (`DayCap.date/closed`, `count` shared), `lib.rs`, `tests/week.rs`, `tests/plan.rs` (catalogue list). Two passes: `reviewer` (correctness against RG-ST12-1 to 6, applied adversarially by the author) and `ponytail-review` (complexity).

## Correctness pass
- R-1 (fixed): the PR 1a review asked for `DayCap.date`; `capacities` dropped undecodable dates silently, which shifted a window. `DayCap` now carries `date` and `closed`; `plan_week` matches kept items by date, never by index. Test: 7-day window with agenda, weekend, block (`a_seven_day_window_lines_each_date_up_with_its_calendar_and_blocks`); breaking the weekday alignment fails it.
- R-2 (fixed): `apply` had a branch creating the extension record when missing, copied from `plan.push`. Dead: `first_sight` already creates it for every unranked item and the pile is reloaded. Removed (a wrong case on it failed no test, which is the proof it was dead).
- R-3 (fixed): case 29 first asserted equality after two insertion orders and failed: the stack order is stored data (rank keys by first sight, ST-06), so two orders give two stacks. The test now fixes the stack with `plan.move` and compares; the week itself does not depend on creation order or ids.
- R-4 (accepted, documented): `plan.week.apply` recomputes with its own `from`/`span`; a client must pass the window it showed, or the guard reports `proposal_changed`. Spec-conform (RG-ST12-6); PR 2 passes the same window.
- R-5 (accepted, spec): an item with a valid `due` and no open day in the window is `urgent` (case 51 and RG-ST12-3 "no day found"), even when the due date is far away.
- R-6 (accepted): `plan.week` is declared not mutating but writes first-sight ranks, as `plan.day` does.
- Checked and sound: no kept item moves (planned `>= today` is skipped by the placement); a slipped item keeps its old day when unplaced (no change written); closed days (capacity 0) never satisfy `rem >= duration` since durations are at least 1; `urgent` is checked before `too_long`/`no_room`; `suggest` is never in `changes`.

## Ponytail pass
- `count` duplicated in `dayplan.rs`: shared (`pub(crate)`). Done.
- `Reason`, `Line`, `Unplaced`, `DayPlan` structs: each is an output row the action turns into JSON; no trait, no generic. Kept.
- `Candidate` is the one input row; it keeps `plan_week` pure and testable on literals. Kept.
- No new dependency, no abstraction with one implementation.

net: -9 lines taken (shared `count`, dead branch).

## Wrong cases tried (each broken once, tests failed)
See the PR body.

## Independent review

Read adversarially against specs, A-1..A-12 and the diff. Placement (first fit in stack order, kept days fixed, slipped re-placed, urgent/overdue never placed, `suggest` display only, `too_long` vs `no_room`, no day over capacity), window validation before any read, set guard and single write: all as specified; no frozen-contract change; nothing to cut.

Mutations tried, tests run with each (all killed unless noted):
- kept items movable, 30 minutes of overfill, last fit instead of first, kept items not reserving capacity, `suggest` pushed into `changes`, guard dropped, guard as subset, window checked after the read: killed.
- Urgent item placed, due date ignored, `too_long` with no open day: survived the property test (only unit cases caught them). Fixed: the property test now also asserts no urgent task is placed and no due task is placed after its due date.
- Guard accepting a superset of the proposal (a shown change no longer proposed): survived. Fixed: test `case_25_apply_refuses_a_change_that_is_no_longer_proposed`.

Finding fixed: `plan.week.apply` with `changes` present but not text (number, list) skipped the guard and wrote the plan. It now counts as a different set: `proposal_changed`, nothing written (test `a_changes_value_that_is_not_text_is_refused_not_ignored`).
