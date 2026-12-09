# ST-147: specs

- RG-147-1 `Event.environment: Option<String>`, set by `GoogleAgenda::events` from the bound account's environment, `None` for an account bound to none.
- RG-147-2 `read_days(.., env: Option<&str>)` subtracts an event iff `env` is `None`, or the event's environment is `None` or equals `env`.
- RG-147-3 Record `plan/capacity_day/<env>/<date>`, field `minutes` (text, `decode_day_capacity`); `revalidate` checks it (`bad_capacity`).
- RG-147-4 Effective capacity of a date and environment: the override if present, else the weekday setting; `capacity()` for `None` sums the effective values, capped at 1440.
- RG-147-5 `Recurring.environment` (`employer` or `personal`), stored field `environment`, absent reads `employer`; `capacities_in(env: Some(e))` deducts the blocks of `e`; `None` deducts all blocks once from the sum.
- RG-147-6 Forecast: `Targets` keyed `(repo, milestone)`; `Mile` map keyed the same; rows carry `repo`; `repo` input filters milestones as it filters epics.
- INV-147-1 The minutes of a block are deducted from exactly one environment's net on a date (and once from the sum).
- CASE-147-1 meeting employer 14:00-15:00, personal base 120: personal 120, employer 360-60=300. CASE-147-2 meeting with environment None: both reduced by 60. CASE-147-3 override employer `2026-01-12` 90: that Monday 90, the next Monday 360. CASE-147-4 block lunch 60 min weekdays employer: employer 300, personal 120, sum 420 (480-60).
