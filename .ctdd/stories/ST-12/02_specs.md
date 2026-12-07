# Functional specifications: ST-12, Plan the week

Sources: `01_story.md`, SPEC-US-13 (RG-13.1 to 13.3, 13.8), SPEC-US-8 as ST-09 settled it, `crates/plan/src/{day,dayplan,item,lib}.rs` at `7a10301` plus the branches `st-09/capacity` (PR #204) and `st-08/durations` (PR #199). Written in English.

## Glossary
| Term | Definition |
|---|---|
| window | `W`: the dates from `from` through `to`, in the clock's zone. `from` defaults to today and may not be before today; `span` (a count of days) defaults to the days up to and including the Sunday of `from`'s week, or of the next week when `from` is a Saturday or a Sunday (1 to 14 when given). |
| day capacity | `cal(d)`: `DayCalendar.capacity` of ST-09 (setting minus counted events; 0 on a closed day). Without an agenda, or when it fails, the same function runs on no events: setting, Saturday and Sunday closed. |
| block | recurring block: record `plan/block/<name>`, fields `title`, `minutes` (1 to 1440), `days` (a set of weekdays). |
| blocks taken | `blocks(d) = min(cal(d), Σ minutes of the valid blocks whose days contain weekday(d))`; 0 on a closed day. |
| effective capacity | `cap(d) = cal(d) − blocks(d)`. |
| kept item | a member of the active stack that keeps its day: planned day `≥ today` (fill mode); planned day `≥ today` and outside `[from, to]` (replan mode). |
| placeable item | a member of the active stack (the set `plan.stack` lists) that is not kept: no planned day, a planned day before today (slipped), a planned day that does not decode (a malformed day is no day), and in replan mode every one planned inside `[from, to]`. |
| load | `load(d) = Σ duration` of the kept items planned on `d`; duration = `Pile::ext(item).duration` (the stored one, ST-08). |
| remaining | `rem(d) = cap(d) − load(d) − Σ duration` of the items placed on `d` so far. May be negative. |
| due-late | `due` is a valid date and (no day found, or the day found is after it). |
| warning reasons | `urgent`, `too_long`, `no_room`. |

## RG-ST12-1: Window `@Invariant`
- `from` is a date and `span` a whole number. `from` not a date, before today, or `span` outside 1 to 14: refusal `week_window_invalid`, checked before anything is read or ranked.
- `to = from + span − 1`; default `span` makes `to` the Sunday of `from`'s week (Monday gives 7), or of the next week when `from` is a Saturday or Sunday (Sunday gives 8: a window of closed days only is useless). Friday evening: ask for next week with `from` = next Monday (A-1).
- Today is read from the clock once and threaded through (ST-09 F-5).

## RG-ST12-2: Capacity of each day `@Invariant`
- One agenda read for the whole window (`read_days`, ST-09). `agenda` is `none` (no agenda wired), `read`, or the port error id; on an error, `cal` is computed on no events and the answer carries the id: a week plan always exists, the pilot is told the calendar was not read.
- `cap(d) = cal(d) − blocks(d)`, total, never negative. A closed day has capacity 0 and takes nothing.

## RG-ST12-3: Placement at the first day that fits (INV-53) `@Invariant`
```
load(d) from the kept items; rem(d) = cap(d) − load(d)
for e in placeable items, by stack order (rank, id):
  d* = min { d ∈ W : rem(d) ≥ duration(e) }
  if marked_urgent(e) ∨ due-late(e, d*)      : unplaced(e), reason urgent          (rem unchanged)
  else if d* exists                          : place(e, d*); rem(d*) −= duration(e)
  else if max cap(d) > 0 ∧ duration(e) > max cap(d), d ∈ W : unplaced(e), reason too_long
  else                                       : unplaced(e), reason no_room
```
- No open day in the window (every `cap(d)` is 0): `no_room`, never `too_long`.
- A due date and a duration longer than every day: `urgent` wins (checked first).
- First-fit, not a monotone cursor: a smaller later item may take an earlier day than a larger one that did not fit there (v3 case 2; A-2).
- An item is never placed on a day where it does not fit entirely: a day is never over capacity by what this story places. (ST-59's "the first task is kept even when too long" does not apply: placing it would overfill a day.)
- Deterministic: the order is the stack's `(rank, id)`; nothing depends on the device, the insertion order or the time of day.

## RG-ST12-4: Existing days do not move (INV-54) `@Invariant`
- Fill mode (default): `∀ e kept → day(e)` is identical after apply. A slipped item is placeable (A-4); its answer line carries `from` = the old day; if it stays unplaced it keeps its old day (no change written).
- Replan mode (`replan: yes`, A-3): every placeable item is placed again from the empty window. An item planned between today and `from`, or after `to`, is kept: replan moves what the window holds, not what lies outside it. The answer carries `from` for each item whose day changes; an item left unplaced has its day cleared.
- A planned day that does not decode is overwritten by apply (a repair); the line carries no `from`; `revalidate` stops reporting it once written.
- Only a day counts as a change: an item placed on the day it already has produces no change.
- Idempotence: after apply, a second proposal in the same mode has no change.

## RG-ST12-5: Recurring blocks `@Invariant`
- `plan.block.set {name, minutes, days?, title?}`: `name` is `[a-z0-9-]{1,32}`; `minutes` 1 to 1440; `days` is `weekdays` (default, Monday to Friday), `daily`, or a comma-separated list of `mon,tue,wed,thu,fri,sat,sun`, duplicates ignored; `title` 1 to 120 characters, default the name. Writes `plan/block/<name>` (replaces an existing one). Anything else: refusal `block_invalid`. Open to any caller of the module, like `plan.capacity.set` and `plan.edit` (an agent may declare or remove a block: it changes the pilot's capacity, never moves an item; the log keeps the author; A-8).
- `plan.block.remove {name}`: deletes the record, declared `logged_as: delete` like `plan.delete`; unknown name: refusal `block_not_found`.
- Two devices declaring one name concurrently merge per field (accepted: the result always decodes; a set against a delete is a conflict the log reports).
- `plan.block.list`: `blocks` sorted by name, each `{name, title, minutes, days}`; a stored record that does not decode appears with `problem` (the field and value) and takes no capacity.
- `revalidate` reports a stored block that does not decode (problem id `bad_block`), like ST-59's malformed day.
- Blocks are not items: they are not in the stack, take no rank and are never placed.

## RG-ST12-6: Actions `@Invariant`
- `plan.week {from?, span?, replan?}` (declared not mutating; like `plan.day` it ranks first-sight items, after the window check): `{from, to, mode (fill|replan), agenda, days: [{date, closed, capacity (effective), blocks, load (kept + new), items: [{id, title, duration, new}]}], unplaced: [{id, title, duration, reason, from?}], changes: [..], warnings: n}`. `changes` lists `<id>@<YYYY-MM-DD>` per item whose day is set, `<id>@none` per item whose day is cleared, in stack order; items on a day are in stack order.
- `plan.week.apply {from?, span?, replan?, changes?}` (mutating): recomputes; with `changes` given and different (as a set) from the recomputed ones: refusal `proposal_changed` (the same id as `plan.push`), nothing written; otherwise writes every change in one write (planned day through `item::planned_change`, the extension record created when missing as `plan.push` does) and returns `{planned, cleared, unplaced}`. With no `changes` given (fill mode only) it applies what a `plan.week` call with the same inputs would show; an empty text is the empty set. `replan: yes` without `changes`: refusal `changes_required`, nothing written (the reshuffle goes through a shown proposal, A-5).
- Neither action moves an item that is not in `changes`; neither touches durations, ranks or priorities beyond first-sight ranking.

## RG-ST12-7: `plan.day` and the blocks `@Invariant`
- `capacity` of `plan.day`, and the capacity used by `plan.overflow` and `plan.push`, is net of `blocks(today)`; `plan.day` gains `blocks` (minutes taken today). `plan.capacity.show` stays the setting. No block declared: identical to ST-09.
- The capacity of a date is one function, `capacity_of(date, weekend_closed)`: `cal` then blocks. The week plan passes `weekend_closed = yes`; `plan.day`, `plan.overflow`, `plan.push` pass `yes` only when the agenda was read (ST-09 A-5, unchanged). So the two can differ on a weekend without a calendar (Known consequences); one rule would need ST-09 amended (A-10).
- Blocks apply to the capacity the function returns: a `sat` block takes minutes in `plan.day` on a Saturday that is open, never in the week plan where Saturday is closed.

## RG-ST12-8: Interface (second PR) `@Invariant`
- The Today screen reads `plan.week`; shows one column per day of the window (date, closed, capacity, blocks, load, items), the unplaced list with the reason in words, and the agenda status when not `read`/`none`.
- **Plan the week** loads the proposal; **Apply** sends `plan.week.apply` with the `changes` that were shown; on `proposal_changed` it reloads. **Replan** is a separate control, labelled with what it does, never the default.
- The section is offered only when the catalogue has `plan.week`, `plan.week.apply`, `plan.block.list` (greyed otherwise, `greyed.ts` `availability`). The `calendar` part of Today (timeline of the day) stays greyed.
- A recurring block can be declared and removed from the screen (`plan.block.set`, `plan.block.remove`): the interface offers no action the CLI lacks.

## Cases
| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Monday, cap 360, items 120/120/120/60 (stack order) | Mon 120,120,120; Tue 60 | 3 |
| 2 | rank 1: 360 min, rank 2: 60; Monday has 120 free (kept load), Tuesday to Friday 360 free | rank 1 Tuesday, rank 2 Monday (first fit, not a cursor) | 3 |
| 3 | item of 480 min, every cap 360 | `too_long`, nothing written | 3 |
| 4 | same item, days full but cap ≥ 480 | `no_room` | 3 |
| 5 | item already planned Thursday, Thursday full | stays Thursday, its minutes count | 4 |
| 6 | window Mon to Sun, no calendar | Saturday and Sunday receive nothing | 2 |
| 7 | all-day busy event on Tuesday (agenda) | Tuesday closed, capacity 0, nothing placed | 2 |
| 8 | 3 h of meetings Monday, base 360 | Monday cap 180 | 2 |
| 9 | block 30 min `weekdays`, base 360 | Monday to Friday cap 330, weekend 0 | 5, 2 |
| 10 | block 60 min on `sat` only, no agenda | Saturday is closed: `blocks` 0 | 5 |
| 11 | blocks sum 400 > cap 360 | `blocks` 360, cap 0, day takes nothing | 2, 5 |
| 12 | agenda fails (each of the three errors) | cap from setting, weekend closed, `agenda` = id | 2 |
| 13 | marked urgent item | `urgent`, not placed | 3 |
| 14 | due Tuesday, first fit Wednesday | `urgent`, not placed | 3 |
| 15 | due Friday, first fit Monday | placed Monday | 3 |
| 16 | due that is not a date | ignored (not due-late) | 3 |
| 17 | slipped item (planned yesterday), fill | placeable; line has `from`; if unplaced keeps yesterday | 4 |
| 18 | item planned today | kept, load of today | 4 |
| 19 | item planned after `to` | kept, no load in the window | 4 |
| 20 | replan on a planned week | everything re-placed from empty; kept = after `to` | 4 |
| 21 | replan puts an item on its current day | no change entry | 4 |
| 22 | replan leaves an item unplaced | `id@none` | 4 |
| 23 | apply twice | second proposal has no change | 4 |
| 24 | apply with `changes` equal to the proposal | written | 6 |
| 25 | apply with `changes` after an item was added | `proposal_changed`, nothing written | 6 |
| 26 | apply with `changes` in another order | accepted (set comparison) | 6 |
| 27 | `from` yesterday / not a date / `span` 0 or 15 | `week_window_invalid` | 1 |
| 28 | `from` next Monday | window starts there, today's items untouched | 1, 4 |
| 29 | same data written in two insertion orders | identical output | 3 |
| 30 | `plan.week` on an empty stack | all days empty, no change, no warning | 3 |
| 31 | `block.set` twice with one name | one block, second values | 5 |
| 32 | `block.set` with 0 minutes, 1441, bad name, bad day word | `block_invalid` | 5 |
| 33 | `block.remove` unknown name | `block_not_found` | 5 |
| 34 | stored block with a bad `minutes` | ignored in capacity, listed with `problem`, reported by `revalidate` | 5 |
| 35 | `plan.day` with a block today | capacity net, `blocks` = minutes taken | 7 |
| 36 | no block, no agenda | `plan.day` as ST-09 plus `blocks` 0 | 7 |
| 37 | item of duration 360 on an empty 360 day | placed (fits exactly) | 3 |
| 38 | two items of 180 and 181 on one 360 day | first placed, second to the next day | 3 |
| 39 | window of one day (`span` 1 on a Sunday, no calendar) | everything `no_room` (no open day), nothing placed | 1, 2, 3 |
| 40 | agent request waiting for the pilot | placed like any item | 3 |
| 41 | planned day stored as `soon` | placeable; apply writes a valid day, no `from` | 4 |
| 42 | `block.remove` then `block.list`; descriptor | block gone; `logged_as` is delete | 5 |
| 43 | window across 31 December (`from` 2026-12-29, `span` 5) | days 12-29 (Tuesday) to 2027-01-02 (Saturday, closed) | 1 |
| 44 | replan, `from` next Monday, item planned today and one planned Wednesday next week | today's kept; the Wednesday one re-placed | 4 |
| 45 | `week_window_invalid` | no rank written | 1, 6 |
| 46 | `plan.day` on a Saturday, no agenda, block `sat` 60 min, base 360 | capacity 300, `blocks` 60 (setting rule of ST-09); the week plan gives Saturday 0 | 2, 5, 7 |
| 47 | `plan.week.apply {replan: yes}` without `changes` | `changes_required`, nothing written | 6 |
| 48 | `plan.week` on a Sunday, no `span` | window Sunday to next Sunday (8 days), Monday to Friday open | 1 |
| 49 | item due Tuesday, 480 min, every cap 360 | `urgent` (not `too_long`) | 3 |

## Known consequences (not defects)
- An urgent or overdue item is skipped with the warning `urgent` by every run until "Arbitrate the day" (ST-13) asks; the way out meanwhile is `plan.edit --planned` (RG-13.3 split of the v3 sheet).
- On a Saturday without a calendar, `plan.day` gives the setting (ST-59, unchanged) while the week view gives 0; the same after an agenda error (ST-09 F-8).
- After the week plan, an item left unplaced (no day) still belongs to today's list in ST-59's reading and counts in today's load; "Arbitrate the day" settles it.
- Items placed on later days leave the load of today (`later`), by ST-59 rule.
- An urgent or overdue item reserves no capacity: the week looks lighter than it is, and a day set by hand for it can end over capacity. The answer's `unplaced` lists their minutes; ST-13 settles it.
- `replan` clears the day of what does not fit; ST-59's reading puts such an item back on today's list and load (A-12).
- Today's capacity is the whole day whatever the hour: a week plan asked at 15:00 over-fills today (ST-09 A-2, whole local day).
- AC-1.5 holds for one agenda: two devices with different calendars (or none) propose different weeks; the day is read in the clock's zone.
- A calendar read is not cached: `plan.week` and `plan.week.apply` read it each call.
