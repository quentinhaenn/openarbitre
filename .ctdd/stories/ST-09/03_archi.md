# Architecture: ST-09, Load and capacity per day, simulated calendar

Zone: **Core / Full** (a port is born, a rule is written). No new crate, no new dependency (`jiff` already), frozen contract untouched (`Context` is not changed; the port lives in `arbitre-plan`, owned by lane P).

| File | Role | Change |
|---|---|---|
| `crates/plan/src/agenda.rs` | port `Agenda`, `Event`, `Response`, `Block`, `AgendaError`, `SimAgenda` (feature `sim`) | new |
| `crates/plan/src/day.rs` | pure `calendar_day`, `Interval`, `DayCalendar`, `day_bounds` | extend |
| `crates/plan/src/dayplan.rs` | effective capacity (agenda read, fallback), `plan.day` fields, `overflow`, `push` | extend |
| `crates/plan/src/lib.rs` | `Plan { agenda }`, `Plan::with_agenda`, descriptors, wiring | extend |
| `crates/plan/Cargo.toml` | feature `sim` | extend |
| `crates/cli/src/modules.rs`, tests using `&Plan` | `Plan::default()` | Gen |

Decisions
1. **Port held by the module**, like `Agents::new(repo, forge)`: `Context` is frozen, so the agenda cannot ride on it. `Plan::default()` has none: exactly today's behaviour.
2. **One pure function** `calendar_day(base, date, tz, events)` gives capacity, busy and free for any date; the single rule behind the actions and the week planner to come.
3. **One read per range**: `events(from, to)` takes epoch milliseconds, so a week is one call (`agenda::read_days`).
4. **Fallback is the setting plus a named reason**, never an error: planning goes on without a calendar.
5. **Own blocks** are marked by the port (`create` sets `own`), so the rule never double counts what the tool wrote.
6. Not done (YAGNI): placement, work-hours window, cache of the last reading, `f_tient`.
