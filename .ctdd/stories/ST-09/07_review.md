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
