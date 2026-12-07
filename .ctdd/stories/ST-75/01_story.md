# ST-75: capacity per weekday, settable, weekend 0 by default

Asked by Quentin on 2026-12-07 (issue #264). Replaces ST-12 A-10 ("the weekend is always closed", which amended ST-09 A-5): a pilot who works a Saturday could not open it.

## Light cycle, and the deviation to confirm

`docs/decisions/light-cycle.md` conditions: size S (met), no frozen contract (met: `arbitre-plan` only, no `arbitre-core` type, no contract record layout), no authorization, presence or executor (met), zone `Gen` or `Std` for every file (**not met**: `crates/plan/src/*.rs` are `Full`, and a `crates/plan` file cannot be `Gen`). The decision record says a light story that touches a Full zone switches to the full cycle. Quentin assigned this story to the light cycle on the same day, as ST-42b was (same Full-zone situation, same note), so it runs light as an explicit deviation he can overrule in the PR. What the Full zone still costs is kept: tests that fail when the code is broken (wrong cases in the PR body), a real phase 8 review, and the mutation catch-up files listed in the PR (mutation is suspended in sprint v4.1).

## Need

- Each weekday has its own capacity in minutes. Saturday and Sunday default to 0 (closed), Monday to Friday to the current default (`minutes`, 6 h).
- Settable: `plan.capacity.set {minutes, weekday}`. Without `weekday`, the call is unchanged: it sets the default of the days that have no setting of their own.
- A day at 0 behaves exactly as the closed weekend did (`DayCalendar.closed`, `DayCap.closed`, no free time, no work placed). One rule, no flag, no second path.
- No UI in this story (the Today screen keeps calling `plan.capacity.set {minutes}`); a settings screen can come later.

## Design (smallest form)

- Store: the existing record `settings/capacity`; new optional fields `mon` to `sun` (minutes as text, 0 to 1440). `minutes` stays the default of Monday to Friday. Unset Saturday and Sunday read 0; an own value wins over the default, so changing the default never moves a day set by hand.
- `dayplan::capacity` returns the seven capacities (`day::WeekCaps`, Monday first); `read_days` and `bare_days` take them; `calendar_day(base, ...)` closes a day whose `base` is 0 (it no longer looks at the weekday).
- `plan.capacity.show` adds `mon` to `sun` to its output (add-only); `revalidate` flags a weekday field outside 0 to 1440 as `bad_capacity`, and a bad value reads as unset.
- Refusal id: the existing `capacity_out_of_range`, for a weekday outside `mon..sun`, a weekday capacity outside 0 to 1440, a default outside 1 to 1440 (0 as a default would close Monday to Friday: use the weekday form).

## Acceptance criteria

- AC-1 With no setting, `plan.capacity.show` gives 360 for Monday to Friday and 0 for Saturday and Sunday; `plan.day` on a Saturday or Sunday shows capacity 0, with or without a calendar, also after an agenda error.
- AC-2 `plan.capacity.set {weekday: sat, minutes: 120}` opens Saturday with 120 (blocks and the calendar apply as on any day); Sunday stays closed.
- AC-3 `plan.capacity.set {weekday: thu, minutes: 0}` closes a Thursday: `plan.day` capacity 0, `plan.week` marks it `closed`.
- AC-4 Changing the default (`minutes` alone) moves only days without their own setting.
- AC-5 Refused with `capacity_out_of_range`, nothing written: weekday capacity 1441 or -1, an unknown weekday, an empty weekday, a default of 0.
- AC-6 A stored weekday field outside 0 to 1440 reads as unset and `revalidate` names it `bad_capacity`.
- AC-7 Tests that asserted "the weekend is always closed" keep their coverage under the new rule (default 0), and the tests of `calendar_day` pass the base 0 explicitly.

## Tasks

- T-1 `day.rs`: `WeekCaps`, `decode_day_capacity`, `calendar_day` closed on base 0, `bare_days` and `read_days` per weekday.
- T-2 `dayplan.rs`, `lib.rs`: `capacity` per weekday, `plan.capacity.set` with `weekday`, `plan.capacity.show` output, `revalidate`.
- T-3 Tests (`blocks.rs`, `agenda.rs`, `plan.rs`, and `crates/cli/tests/plan.rs`: a default of 0 is now a refusal instead of a usage error, the weekday form works through the binary), a wrong case tried for each behaviour.
- T-4 Phase 8 review (`reviewer` and `ponytail-review`, `07_review.md`), checks, PR.
