# Phase 8 review: ST-09, Load and capacity per day, simulated calendar

Reviewer and ponytail-review skills both returned instructions only; their rules were applied by hand on the diff (`git diff main`).

## Verdict (reviewer): APPROVED, with two noted limits

| Rule | Status | Notes |
|---|---|---|
| RG-ST09-1 port | covered | `agenda.rs`; sim fails with each error, `create` marks `own`, inverted block refused |
| RG-ST09-2 capacity | covered | `day::calendar_day`; cases 1 to 12, 19 to 22 in `tests/agenda.rs` |
| RG-ST09-3 free intervals | covered | any date; `day::read_days` gives a week from one read |
| RG-ST09-4 actions | covered | `plan.day` (`agenda`, `overflow`), `plan.overflow`, `plan.push`; no agenda = ST-59 (case 13, existing ST-59 tests unchanged) |
| DA F-1 to F-12 | applied | see `05_da_review.md` and the "Rules added" block of the specs |

Frozen contract: `Context`, `Module`, `Clock` untouched; no new dependency; `Plan` is not a frozen type (call sites changed from `&Plan` to `&Plan::default()`).

Limits noted (both in arbitrations): `f_tient` stays "capacity unknown" (A-3); overflow still goes to the civil next day, closed or not (A-6). `plan.overflow` and `plan.push` fall back silently on a port error (DA F-9); `proposal_changed` protects the data.

Wrong cases tried: listed in the PR body. One weak test was found and fixed by it (rounding: 2 x 30 s gave the same result for floor and ceil; now 2 x 20 s).

## ponytail-review

- `agenda.rs`: `impl Agenda for Rc<A>`: used by the tests only, kept (DA F-3: the only way a test keeps the simulator once the module owns it); 12 lines.
- `day::read_days`: general `n` for the week planner the pilot announced; not speculative.
- `DayCalendar.closed`, `busy`: read by tests and by the placement story; `busy` is needed to compute `free`. Kept.
- Nothing else to cut: no placement, no cache, no work-hours window, no `f_tient`.

net: -0 lines possible.

## Independent review

Read independently on the diff against main; 14 mutations tried by hand on `day.rs`, `dayplan.rs`, `agenda.rs`.

- Capacity rules checked: union of counted events, floor 0, absence closes the day, declined/free/own ignored, ceiling on the total, clipping, DST windows of 23 and 25 h tile. No correctness bug found.
- Frozen contract: `crates/core` untouched. `sim` is not a default feature and no crate enables it outside tests.
- Surviving mutant 1: the zone used by `plan.day` (`ctx.clock.timezone()` replaced by UTC) passed all tests. Fixed: `the_day_is_the_clock_zone_day` (Europe/Paris).
- Surviving mutant 2 (by reading): an own all-day event closing the day was untested. Fixed: `an_own_all_day_event_does_not_close_the_day`.
- Both new tests were checked to fail on the broken code.
- Closed (DA F-9 reversed on the pilot's call): `plan.overflow` and `plan.push` now carry the same `agenda` field as `plan.day` (`none`, `read` or the error id), through one descriptor helper (`agenda_prop`) and the same `effective` call. Test `overflow_and_push_name_the_reason_when_the_calendar_fails`; wrong cases tried: push and overflow hard-coding `read`, both caught.
