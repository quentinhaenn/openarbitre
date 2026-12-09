# ST-147: architecture

| From | To |
|---|---|
| `plan/src/agenda.rs:40-52` `Event` | adds `environment: Option<String>`; every `Event` literal in tests gets `None` |
| `plan/src/day.rs:206-224` `read_days(.., from, n)` | `.., env` and the filter of RG-147-2 |
| `plan/src/dayplan.rs:127-164` `calendars`, `capacities_in` | pass `env`; blocks filtered by environment; per-date overrides read once per call into a `BTreeMap<date, u32>` |
| `plan/src/block.rs:63-70`, `blockact.rs` | `Recurring.environment`, `plan.block.set` input, list output |
| `plan/src/lib.rs` descriptors, `revalidate` | `date` on capacity set and show; the `capacity_day` category checked |
| `cli/src/wiring/calendar.rs:63-70` | `events` sets the environment of the account that listed each event |
| `cli/src/wiring/arbitre_forecast.rs:435-452,:767-794,:855` | `week_of` filters blocks by environment; keys `(repo, milestone)`; `repo` filter on milestones; `repo` in milestone rows |

Crates: plan, cli.
