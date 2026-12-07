# Requirements: ST-09, Load and capacity per day, simulated calendar

Sources: `.ctdd/cadre/history/04_plan_v3.md` "ST-09"; `.ctdd/cadre/02_specs.md` SPEC-US-8 (RG-8.1 to 8.4, INV-34 to 37); `.ctdd/cadre/04_plan.md` v4.2 note; ST-59 (`.ctdd/stories/ST-59/`); issue #65. Written in English.

## Pilot's framing (wins over the v3 sheet)

The agenda exists to plan the pilot's day in the morning, on the spot, then the week ("Plan the week", next story), then a daily re-arbitration of the current day. Inputs: the stack of gestures, the already-known calendar when one is connected (without one, the day is still planned with the ST-59 capacity), recurring blocks he declares.

Where this differs from the v3 sheet:
- **Foundation only**: the `Agenda` port (read and write) with an in-memory simulator, and the capacity rule. No placement of gestures on a timeline (later story), no Google (no new crate).
- **Capacity is computable for any date**, not only today (the week planner asks for seven).
- **Base is the ST-59 setting, not 450**: the spec's 450 minutes is replaced by `plan.capacity` (default 360). One source of truth.
- **No calendar connected = exactly today's ST-59 behaviour** (no weekend rule either).
- `f_tient` stays "capacity unknown" in this story (`arbitrations.md` A-3): scoring is not touched.

## User Stories

### US-1: My capacity follows my calendar
**As** the pilot, **I want** the capacity of a day to shrink by the meetings already on my calendar, **so that** I do not plan more than I can do.

- [ ] AC-1.1: capacity of a day = the day capacity setting minus the time covered by counted events (overlaps counted once, also across calendars), never below 0.
- [ ] AC-1.2: weekend days and days with an all-day busy event (absence) have capacity 0.
- [ ] AC-1.3: declined events, events marked free, and events the tool wrote itself are not counted.
- [ ] AC-1.4: an event across midnight counts on each day for its part of that day.
- [ ] AC-1.5: with no calendar connected, every figure is exactly what ST-59 gives.

### US-2: See the overflow
- [ ] AC-2.1: `plan.day`, `plan.overflow` and `plan.push` use the calendar capacity; the day summary tells whether it overflows and by how much, in human and JSON output.
- [ ] AC-2.2: when the calendar cannot be read (unreachable, credentials unavailable or expired, refused) the day falls back to the setting and the summary says why; never a silent failure.

### US-3: Something to place gestures around
- [ ] AC-3.1: for any date, the merged busy intervals and the free intervals are available to the next story.

### US-4: An agenda to test against
- [ ] AC-4.1: the `Agenda` port reads the events of a time range and writes (creates, deletes) the tool's own blocks; the simulator fails on demand with each port error.

## Out of scope (stated)
Placement of gestures; Google adapter and the calendar crate; recurring blocks the pilot declares (next story); work-hours window (A-2); last-known capacity "not up to date" (needs persistence, ST-11); `f_tient` real (A-3); a UI.
