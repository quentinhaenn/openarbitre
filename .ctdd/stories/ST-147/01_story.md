# ST-147: capacity and forecast count each environment once

Chantier 5, epic E5-C. After ST-145 (`dayplan.rs`, `plan/src/lib.rs`) and ST-146 (`agenda.rs`, `calendar.rs`). Size L: two coder runs (T-1 to T-3, then T-4). Crates: `arbitre-plan`, `arbitre-cli`. `Today.tsx`, `gantt.ts`: chantier 6.

## Need
The day's capacity is polluted three ways: a work meeting is subtracted from the personal day, a recurring block is subtracted from both environments, and the only way to change one day is to overwrite the permanent weekday. The forecast merges two projects' milestones that share a name and ignores `--repo` on them.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 6.3 pro meetings in personal | confirmed | union read `calendar.rs:63-70`; `Event` has no environment `agenda.rs:40-52`; `read_days` subtracts every event `day.rs:206-224` |
| 6.3 buttons overwrite the permanent capacity | confirmed in part (server) | no per-date setting: `plan.capacity.set` takes `weekday` or the default (`dayplan.rs:235-250`, `:300-340`); the UI half is chantier 6 |
| 6.4 blocks subtracted twice | confirmed, narrower | blocks have no environment (`block.rs:63-70`); each environment's read deducts them (`dayplan.rs:150-164`; `arbitre_forecast.rs:435-452` per pool, `:519`); inside one pool once |
| 6.4 cycles not isolated by project | confirmed | targets and totals keyed by milestone name (`arbitre_forecast.rs:767-794`) |
| 6.4 `--repo` ignored on milestones | confirmed | `milestones()` filters `only`, not `repo` (`:777-794` against `:855`) |
| 6.4 Gantt shows foreign milestones | UI | data half here: a `repo` on each milestone row |

## Acceptance criteria
- AC-1 A day's capacity for an environment subtracts the events of that environment and the events of no known environment; never the other's.
- AC-2 `plan.capacity.set` takes an optional `date`; it overrides that date only; `plan.capacity.show` with `date` returns the effective `minutes`, the weekday `base` and `overridden`.
- AC-3 A recurring block carries an `environment` (absent means `employer`, question 5); it is deducted from that environment only; the sum over environments (no `environment` asked) deducts it once.
- AC-4 The forecast keys milestones and targets by `(repo, milestone)`; milestone rows carry `repo`; `repo` filters them.

## Contract change (thawed until v2)
`Event.environment`; `Recurring.environment`; `plan.block.set` and `.list` gain `environment`; `plan.capacity.set` and `.show` gain `date`; forecast milestone rows gain `repo`. Migration: legacy blocks have no field and read `employer`; a record `capacity_day/<env>/<date>` is new.

## Tasks
T-1 events carry an environment, T-2 day override, T-3 block environment, T-4 forecast keys and repo filter. See `04_plan.md`.

## Out of scope
`Today.tsx` and `gantt.ts`; a recurring block shared by both environments (two blocks do it).
