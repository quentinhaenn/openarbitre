# Functional specifications: ST-59, Slipped from yesterday and capacity

Sources: `01_story.md`; code read at `ae8c29c`: `crates/plan/src/{lib,item,actions}.rs`, `crates/plan/tests/plan.rs`. Written in English. Phase 2 applied by hand (`specificateur` returned instructions only).

## Glossary
| Term | Definition |
|---|---|
| planned day | optional date of a plan item: field `planned_day` of `plan/item/<id>`, JSON string `YYYY-MM-DD`, `""` = none. Written only when set or cleared (not part of `Extension`'s four fields, like `rank`). |
| slipped | active item whose planned day is before today. |
| later | active item whose planned day is after today. |
| day list | the active stack minus the `later` items, in stack order. |
| load | sum of the durations of the day list, minutes. |
| capacity | `plan/settings/capacity.minutes`, whole 1 to 1440, default 360. |
| fits | length of the longest prefix of the day list whose load is within capacity, at least 1 when the list is not empty. |
| overflow | the day list after its first `fits` items. |

## RG-ST59-1: Planned day `@Invariant`
- **Pre:** a stored value decodes when it is `""` or a valid calendar date `YYYY-MM-DD`.
- **Post:** `planned` of an item = its day, else `not planned`. An undecodable stored value reads as none and `revalidate` reports problem `bad_planned`.
- `plan.edit` gains `--planned <date>` and `--remove-planned yes`; they exclude each other (`conflicting_options`), count as a change (`nothing_to_change` otherwise), are allowed on any item the pilot owns (not a foundation field), refused on a done item (`finished`).

## RG-ST59-2: Slipped and later `@Invariant`
- **Formal:** `slipped(day, active, today) = active ∧ day defined ∧ day < today`; `later = active ∧ day > today`. Dates compare as `YYYY-MM-DD` strings.
- Item documents carry `slipped: true` / `later: true` only when true (as `overdue`). Done items never carry them.

## RG-ST59-3: Capacity
- `plan.capacity.show` -> `{minutes}`; `plan.capacity.set --minutes N` (1 to 1440, else refused by the schema) -> `{minutes}`. Unset = 360. An undecodable stored value reads as 360 and `revalidate` reports `bad_capacity`.

## RG-ST59-4: Day summary `@Invariant`
- `plan.day` (read) -> `{date, capacity, load, over, fits, slipped, later}`; `over = max(0, load - capacity)`; `fits` as the glossary; `slipped`, `later` = counts among active stack items.
- **Boundary:** load = capacity fits entirely (`over = 0`); a first item longer than capacity gives `fits = 1`; empty list gives `fits = 0`.

## RG-ST59-5: Overflow proposal `@Invariant`
- `plan.overflow` (read) -> `{to, minutes, moves: [{id, title, duration}]}`; `to` = tomorrow (calendar, in the clock's zone); `moves` = the overflow in list order; `minutes` = its total. Nothing over: empty `moves`, `minutes 0`, a `note`. Writes nothing.
- Property: load of the day list minus `minutes` is within capacity, except when the kept first item alone exceeds it.

## RG-ST59-6: Push
- `plan.push --ids <id>...` (mutating): recomputes the proposal; refuses `proposal_changed` unless the ids are exactly the proposal's ids (any order, no duplicate); refuses `nothing_to_push` when the proposal is empty. Otherwise writes `planned_day = to` on each in **one write** and answers `{moved, to}`.
- Bring back: `plan.edit --remove-planned yes` on the item.

## Cases
| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | planned yesterday, active | `slipped`, planned = date | 2 |
| 2 | planned yesterday, done | no `slipped` | 2 |
| 3 | planned today | neither flag | 2 |
| 4 | planned tomorrow | `later`, out of load | 2, 4 |
| 5 | stored `"not a date"` | reads not planned; `bad_planned` | 1 |
| 6 | load = capacity | over 0, no moves | 4, 5 |
| 7 | load = capacity + 1 min on last item | that item is proposed | 5 |
| 8 | first item longer than capacity | fits 1; the rest proposed | 4, 5 |
| 9 | push with a stale id set | `proposal_changed`, nothing written | 6 |
| 10 | push, then bring back one | planned none, in the day list again | 6 |
| 11 | edit `--planned` with `--remove-planned` | `conflicting_options` | 1 |
| 12 | time zone: 23:30 UTC, Tokyo | today is the 16th | 2 |
