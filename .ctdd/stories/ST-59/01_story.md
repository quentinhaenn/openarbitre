# Requirements: ST-59, Slipped from yesterday and capacity

Sources: `.ctdd/cadre/04_plan.md` v4.2 "Small stories for greyed parts without one" (ST-59, lane P); wireframe `.ctdd/stories/ST-45/wireframe/README.md` journey 4 (frames 04 and 04b); issue #140; ST-05 specs (`planned_day` "after V1", RG-ST05-2 overdue) and ST-06 (stack, `planned` output). Written in English. Phase 1 applied by hand: the `story-writer` skill returned instructions only; its rules were followed (business level, explicit out of scope).

## Context

Today shows the pilot's list in order but cannot say "you planned too much" nor "this slipped from yesterday". The React Today screen greys both parts (ST-46, arbitrations A-3 and A-5). This story makes them real: a day for a task, a capacity for the day, a mark on what slipped, and one gesture that moves the overflow to tomorrow after showing what would move.

## Target user

The pilot, planning the day at the terminal or on the Today screen.

## User Stories

### US-1 : Plan a task for a day
**As** the pilot, **I want** to give a task a day (or take it back), **so that** the list knows which tasks belong to today.

- [ ] AC-1.1 : A task can be planned for a date and unplanned; the list shows the date, or "not planned".
- [ ] AC-1.2 : A task planned for a later day is marked "later" and leaves the load of today.
- [ ] AC-1.3 : A malformed stored day never breaks a list: the task reads "not planned" and `revalidate` reports it.

### US-2 : See what slipped
**As** the pilot, **I want** a task planned for an earlier day and not done to be marked, **so that** I notice it first thing.

- [ ] AC-2.1 : An active task planned before today is marked "slipped"; a done or deleted one never is; a task without a day never is.
- [ ] AC-2.2 : The Today screen shows how many slipped, and a badge on each; the pilot can keep one for today (removes its day).

### US-3 : Set a capacity and see the load against it
**As** the pilot, **I want** to say how many hours I can do in a day, **so that** I see when I planned too much.

- [ ] AC-3.1 : The capacity is a setting in minutes, default 6 h, changed from the CLI or the screen.
- [ ] AC-3.2 : The day shows planned minutes against capacity, how much is over, and where capacity runs out in the list.

### US-4 : Push the overflow to tomorrow
**As** the pilot, **I want** to be shown what would move to tomorrow and confirm it, **so that** nothing moves behind my back.

- [ ] AC-4.1 : The proposal lists the tasks from the bottom of the list until the day fits; the top task is never proposed alone for being too long.
- [ ] AC-4.2 : Nothing moves until the pilot confirms; the confirmation moves exactly what was shown, or refuses if the list changed.
- [ ] AC-4.3 : A pushed task can be brought back to today.
- [ ] AC-4.4 : Nothing over capacity: no proposal, and the control is absent.

## Out of scope (stated)
- Calendar times ("tasks without a time first", the day calendar, week view): the calendar source is after V1. All tasks count as "without a time".
- Slipped tasks listed first until reordered (frame 04 point 2): the list stays in the stack's order (arbitrations A-1).
- Automatic daily rollover: a task only slips when it carries a day.
