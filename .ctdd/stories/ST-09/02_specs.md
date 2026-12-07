# Functional specifications: ST-09, Load and capacity per day, simulated calendar

Sources: `01_story.md`, SPEC-US-8, `crates/plan/src/{day,dayplan,lib}.rs` at `a72d371`. Written in English.

## Glossary
| Term | Definition |
|---|---|
| event | `Event { id, start, end, all_day, response, free, own }`; `start`, `end` epoch milliseconds, end exclusive; `response` is `Accepted`, `Tentative`, `NoResponse` or `Declined`. |
| counted | `¬own ∧ ¬free ∧ response ≠ Declined ∧ ¬all_day`. |
| absence | `all_day ∧ ¬own ∧ ¬free ∧ response ≠ Declined`. |
| day window | local day `[00:00, 24:00)` of a date in the clock's zone (23 or 25 h on a DST change). |
| busy | union of the counted events clipped to the window, as merged intervals. |
| free | the window minus busy; empty on a closed day. |
| closed day | Saturday, Sunday, or a day with an absence overlapping its window. |
| port errors | `AgendaError`: `Unreachable`, `CredentialsUnavailable` (missing or expired), `Refused`. |

## RG-ST09-1: Port `Agenda` `@Invariant`
- `events(from, to)`: every event overlapping `[from, to)`; `create(block)`: writes one block `{title, start, end}` and returns its id, the event reads back with `own = true`; `delete(id)`: removes it, an unknown id is `Refused`. Any call may fail with a port error.
- Simulator `SimAgenda` (feature `sim`): `add(event)`, `remove(id)`, `set_failure(Option<AgendaError>)` (every call fails while set).

## RG-ST09-2: Capacity of a day `@Invariant`
- closed day: `capacity = 0`; else `capacity = max(0, base − ⌈|busy| in minutes⌉)`, `base` = the ST-59 setting (default 360).
- Overlaps count once, also between sources; an event across midnight counts for its part in each window.
- Total on valid dates; an invalid date gives `None`.

## RG-ST09-3: Free intervals
- `free = window \ busy`: ordered, non-empty intervals; none on a closed day. Any date (a week = seven calls over one read).

## RG-ST09-4: Day actions with a calendar
- With an agenda: `plan.day`, `plan.overflow`, `plan.push` use `capacity(today)` instead of the setting. `plan.day` gains `agenda` (`none`, `read`, or the error id `agenda_unreachable`, `agenda_credentials`, `agenda_refused`) and `overflow` (boolean, `over > 0`); `over` is the excess.
- On a port error the setting is used and `agenda` carries the error id.
- Without an agenda: `agenda = none`, capacity = setting, no weekend rule: identical to ST-59 plus the two add-only fields.
- `plan.capacity.show/set` stay the setting.

## Cases
| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | 3 h of meetings, base 450 | capacity 270 | 2 |
| 2 | meetings above the base | capacity 0 | 2 |
| 3 | 10-12 and 11-13 | 3 h counted | 2 |
| 4 | same slot twice | counted once | 2 |
| 5 | declined / free / own event | not counted | 2 |
| 6 | all-day busy (absence) | capacity 0, free empty | 2, 3 |
| 7 | all-day free-marked | ignored | 2 |
| 8 | Saturday | capacity 0 | 2 |
| 9 | 23:00 to 01:00 | 1 h on each day | 2 |
| 10 | tentative / no response | counted | 2 |
| 11 | free intervals around a 10-11 event | two intervals | 3 |
| 12 | DST day of 23 h | window 23 h | 3 |
| 13 | no agenda | as ST-59 | 4 |
| 14 | agenda down, each error | setting, `agenda` = id | 4 |
| 15 | load > calendar capacity | `over` > 0, `overflow` true, overflow lists the tail | 4 |
| 16 | load = capacity | no overflow | 4 |
| 17 | event added then removed in the sim | capacity follows | 4 |
| 18 | create then read back | `own`, not counted | 1, 2 |
| 19 | 25 h day | window 25 h, days tile | F-1 |
| 20 | two 30 s events | ceil of the total, 1 min | F-7 |
| 21 | touching, nested, unsorted, inverted, empty events | one merged interval; empty ignored | F-7 |
| 22 | absence ending at midnight | next day open | F-2 |

## Rules added by the devil's advocate review (v2, `05_da_review.md`)
- **F-1**: a window is `[start of d, start of d+1)` in the zone, so consecutive windows tile exactly; the 23 h and 25 h days are tested.
- **F-2**: an all-day event runs from local midnight to local midnight in the pilot's zone: the adapter converts dates; the port contract says so (`Event` doc).
- **F-3**: `Plan` owns a `Box<dyn Agenda>`; `Agenda` is implemented for `Rc<A>` so a test keeps a handle on the simulator.
- **F-5**: the capacity is given the `today` already computed, never a second clock read.
- **F-6** (known limit, A-6): overflow still goes to the civil next day, closed or not; placing on open days is "Plan the week".
- **F-7**: events with `end <= start` are ignored; touching or overlapping events merge; busy is clipped to the window before summing; the ceiling applies to the total.
- **F-8**: on a port error the whole fallback is the ST-59 capacity (no weekend rule): the weekend rule belongs to a successful read.
- **F-9**: only `plan.day` names the reason; `plan.overflow` and `plan.push` fall back silently, `proposal_changed` protects a push.
- **F-11**: cases 1 and 2 set the base to 450 explicitly.
- **F-12**: `create` with `end <= start` is `Refused`.
