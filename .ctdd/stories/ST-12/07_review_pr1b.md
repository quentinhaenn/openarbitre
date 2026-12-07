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
