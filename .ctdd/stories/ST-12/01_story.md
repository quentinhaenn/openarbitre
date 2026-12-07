# Requirements: ST-12, Plan the week

Sources: `.ctdd/cadre/history/04_plan_v3.md` "ST-12" (US-13 AC-13.1, 13.3; RG-13.1, 13.2, 13.8; INV-53, 54, 57; AMB-5, 6, 7); `.ctdd/cadre/02_specs.md` SPEC-US-13; `.ctdd/cadre/04_plan.md` v4.3 epic 5; ST-09 (`.ctdd/stories/ST-09/`, PR #204: `Agenda` port, `calendar_day`, `read_days`); ST-08 (PR #199: durations); ST-59 (`.ctdd/stories/ST-59/`: planned day, capacity, overflow); issue #71. Written in English.

## Pilot's framing (wins over the v3 sheet)

The core of the agenda epic is arbitrating the daily load on top of a **week plan**. The pilot builds the week plan when he asks (Monday morning or Friday evening): his stack of gestures (his own tasks and the agents' requests waiting for him) spread over the days of the week, with a capacity per day (calendar events when a calendar is connected, the capacity setting without one) and **recurring blocks he declares** (for example "review the pull requests assigned to me", daily, 30 minutes) that take capacity on their days. Items keep their stack order; what fits nowhere stays unplanned, with a warning.

The week plan is **stored** (each item's planned day, as ST-59 already does), so the next story, "Arbitrate the day" (ST-13, widened), re-arbitrates the current day each morning (slipped, new gestures, calendar changes) and amends the week plan instead of recomputing it. A background job (ST-11) keeps it current overnight later; not here.

Where this differs from the v3 sheet:
- **Run on request, not on a schedule.** RG-13.8 (the first worked day of the week) and the morning trigger belong to ST-11; here the pilot asks, and closed days (weekend, absence) are never a target.
- **Recurring blocks are new** (not in v3): the pilot's declared routines reduce the capacity of their days, in the week plan and in `plan.day`.
- **Rebuilding the week** has two modes: the default places only what has no day yet and keeps every planned day (RG-13.2); an explicit `replan` moves everything (`arbitrations.md` A-3).
- **No placement inside a day** (times on a timeline): out of scope, YAGNI (A-6). A day holds a set of items in stack order.
- **Urgency stays out**: an urgent or overdue item is not placed and is flagged `urgent` (the pilot sets its day by hand until ST-13); the question is "Arbitrate the day" (RG-13.3).
- **Interface in a second PR** of this story: a week view on the Today screen (A-7).
- Without a calendar the week plan still closes Saturday and Sunday (ST-59's day view does not; unchanged; one rule or two is A-10).

## Target user

The pilot, on Monday morning or Friday evening, at the terminal or on the Today screen.

## User Stories

### US-1: Spread my stack over the week
**As** the pilot, **I want** to ask for a week plan and see where each item lands, **so that** I know what the week holds and what does not fit.

- [ ] AC-1.1: The week plan gives each active item of my stack without a planned day the first open day of the window where it fits, in stack order (v3 AC-13.1, AC-13.3).
- [ ] AC-1.2: Nothing is written until I apply it; what I apply is exactly what I was shown, or it is refused when the stack changed. Fill mode may be applied from the terminal without the shown list; `replan` never.
- [ ] AC-1.3: An item that fits on no day stays unplanned and comes back in a warning with the reason (`no_room`, `too_long`, `urgent`).
- [ ] AC-1.4: Closed days (weekend, a day with an absence) receive nothing.
- [ ] AC-1.5: The result depends only on the stored data, the calendar and the date, not on the device that computes it.

### US-2: Keep what I already planned
**As** the pilot, **I want** a rebuilt week to leave planned days alone, **so that** my earlier choices survive.

- [ ] AC-2.1: By default no item that already has a day in the window or later changes day (INV-54); its minutes still count on that day.
- [ ] AC-2.2: An item planned before today (slipped) is placed again, and the answer says it moved from its old day (A-4).
- [ ] AC-2.3: With an explicit `replan`, every item planned inside the window is placed again from scratch (items planned outside it stay); the answer shows the day each one leaves.

### US-3: Declare what always takes my time
**As** the pilot, **I want** to declare a recurring block (name, minutes, weekdays), **so that** my routines are not planned over.

- [ ] AC-3.1: A recurring block takes its minutes from the capacity of each of its weekdays, never below 0, only on open days.
- [ ] AC-3.2: I can declare, list and remove blocks; declaring a name again replaces it.
- [ ] AC-3.3: `plan.day` shows the capacity net of the blocks of today and says how many minutes they take.
- [ ] AC-3.4: A stored block that does not decode is ignored for capacity and reported by `revalidate`.

### US-4: See the week
**As** the pilot, **I want** a week view on the Today screen, **so that** I can build and read the week without the terminal. (Second PR.)

- [ ] AC-4.1: The Today screen shows each day of the window with its capacity, the blocks on it, its planned load and its items.
- [ ] AC-4.2: **Plan the week** shows the proposal and an **Apply** control; unplaced items are listed with their warning; **Replan** is a separate, explicit control.
- [ ] AC-4.3: The week view needs no calendar: the Today part "Calendar" stays greyed for the timeline of the day only.

## Out of scope (stated)
- Morning trigger, first-worked-day rule (RG-13.8), background execution (ST-11).
- Questions and answers (urgency, overflow, invalid item): ST-13.
- Times inside a day, calendar blocks written to an agenda, privacy preview (ST-14, ST-15a).
- National holidays: a closed day comes from the agenda only (AMB-7).
- Moving a day's items when the calendar changes: ST-13.
