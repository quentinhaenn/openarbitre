Story ST-09 (issue #65): the day's capacity follows the calendar, on a simulated calendar. Full cycle in `.ctdd/stories/ST-09/` (story, specs, architecture, plan, devil's advocate, review, arbitrations).

## What it does
- Port `Agenda` (read events of a range, create and delete the tool's own blocks) in `crates/plan/src/agenda.rs`, errors `Unreachable`, `CredentialsUnavailable`, `Refused`; simulator `SimAgenda` (feature `sim`).
- `day::calendar_day(base, date, tz, events)` in `crates/plan/src/day.rs`: capacity, merged busy intervals and free intervals for any date; `day::read_days` gives a week from one read.
- `Plan::with_agenda(...)`: `plan.day`, `plan.overflow`, `plan.push` use the calendar capacity (`crates/plan/src/dayplan.rs`, `effective`); `plan.day` gains `agenda` and `overflow`. `Plan::default()` has no agenda: ST-59 behaviour.

## Trade-offs (details in `arbitrations.md`)
- A-1: base is the ST-59 setting (default 360), not the spec's 450: one source of truth.
- A-2: the whole local day counts (no work-hours window yet).
- A-3: `f_tient` stays "capacity unknown": scoring has about six call sites and no calendar is wired on any surface.
- A-5: weekend is 0 only on a successful calendar read; a port error falls back to the setting and `plan.day` names the reason (`agenda_unreachable`, `agenda_credentials`, `agenda_refused`).
- A-6: overflow still goes to tomorrow, closed or not; spreading over open days is "Plan the week".
- `Context` is frozen, so the agenda is held by `Plan` (like `Agents::new(repo, forge)`); `Plan` stops being a unit struct, call sites use `Plan::default()`.

## Wrong cases tried
Each broken once, the agenda tests failed: touching events not merged; no clip at window start; weekend not closed; floor instead of ceiling on minutes (killed after the test was strengthened: it first survived); declined counted; own events counted; inverted events kept; absence ignored; overflow flag `over >= 0`; fallback capacity 0 on error; overflow and push ignoring the calendar; simulator `create` accepting an inverted block; simulator `create` not marking `own`. (All but the first two, and the floor one, were applied in one batch run and the failing test names matched.)

## Mutation catch-up (suspended this sprint)
`crates/plan/src/agenda.rs`, `crates/plan/src/day.rs`, `crates/plan/src/dayplan.rs`.

## Local checks
`cargo fmt --check`, `cargo clippy -p arbitre-plan --all-targets --all-features -- -D warnings`, `cargo test -p arbitre-plan --all-features`, and `cargo test -p arbitre --all-features` (call sites).
