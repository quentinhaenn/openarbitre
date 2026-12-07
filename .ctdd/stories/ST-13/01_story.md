# Requirements: ST-13, Arbitrate the day

Sources: `.ctdd/cadre/history/04_plan_v3.md` "ST-13" (US-13 AC-13.2 signalling, AC-13.4 to 13.6; RG-13.3, 13.4, 13.5, 13.7; RG-G6; INV-55, 56; PROP-20; CONFLIT-1; AMB-22; RENVOI-6); `.ctdd/cadre/02_specs.md` SPEC-US-13; `.ctdd/cadre/04_plan.md` v4.3 epic 5 and the v4.2 note (the question is an item of type decision in the foundation stack, deterministic key RG-13.7); ST-12 (`.ctdd/stories/ST-12/`, arbitrations A-1 to A-12, Known consequences; code in PR #216 and #219); ST-59 (`dayplan.rs`: slipped, overflow, push); ST-09 (`agenda.rs`, `calendar_day`); PR 1a (`block.rs`, `capacities`); issue #72. Written in English.

## Pilot's framing (2026-12-07; wins over the v3 sheet)

The core of the agenda is arbitrating the daily load on top of the week plan. Each morning the day is the week plan's current day, re-arbitrated. Five things change it: what **slipped** (planned before today, not done), the **new gestures** that arrived (his own tasks and the agents' requests waiting for him, no day yet), what the **calendar** changed (capacity now lower or higher), **overflow**, and **urgency** (urgent or overdue items, which the week plan does not place).

The tool shows a **proposal of what moves**: which items stay today, which go to which later day of the week, which urgent item comes in today and what it pushes out. The pilot accepts it, or adjusts (accepts only some moves, or edits a day by hand and asks again). The week plan is **amended by that day's choices**: only the planned day of items on today's list is written, nothing is recomputed from scratch.

Where the tool cannot decide, it **asks a question instead of guessing**: an urgent item that does not fit the day, an overflowing item with no room left in the week, an item made invalid by a merge. A question is an item of type decision in the foundation stack with a deterministic key (RG-13.7).

This story is the interactive path, on demand, on a simulated or absent calendar. The overnight recompute (ST-11) comes later.

## Where this differs from the v3 sheet
- **The day is arbitrated as a whole, not only questioned.** v3 asked a question for every urgent item and every overflowing day and moved nothing otherwise. Here a deterministic proposal carries the routine moves (slipped, new, urgent that fits, pushed-out items with room); a question exists only where the tool has two or more real choices and no right answer (RG-13.5 needs two concrete choices).
- **Urgent item that fits comes in as a proposal line**, not a question (RG-13.3's "question, not placed" now applies to an urgent item that does not fit the day). Nothing is written until the pilot accepts, so "not placed automatically" still holds.
- **One question per item and day**, not one per overflowing day (RG-13.4): each has its own options and its own effect. The key carries the date, so a question never comes back after an answer and a new day asks again.
- **Not on a schedule**: RG-13.4's morning trigger and RG-13.6 belong to ST-11. The proposal is computed when asked, from the stored data, the calendar and the clock.
- **No expiry and no ordering rule for questions (RENVOI-6)**: an open question stays open until answered or until its situation is gone (then the tool retires it). All open questions are shown, by key order.
- **Answer by the interface only**: answering is `pilot_only` (an agent session must not decide for the pilot); applying a proposal is open to any caller, like `plan.push`.
- **No placement at times inside the day** (a timeline around calendar events and blocks): deferred, YAGNI (A-1). The proposal only needs days; times belong to the block plan (ST-14, ST-15a). Frame 04's day calendar stays greyed.
- **Interface in a third PR** (A-2), Gen zone.

## Target user
The pilot, each morning (or when his day changed), at the terminal or on the Today screen.

## User Stories

### US-1: See what my day became
**As** the pilot, **I want** the proposal for today (what stays, what moves where, what comes in), **so that** I decide the day in one look.

- [ ] AC-1.1: The proposal lists today's items with a reason each: `slipped`, `new`, `urgent`, `planned` (already planned today); and the moves: item, reason (the same four words), the day it leaves (if any) and the day it goes to (today for a slipped or new item that stays, a later day for a pushed one).
- [ ] AC-1.2: Items planned on a later day are never moved (INV-54); a later day's load counts in where pushed items fit.
- [ ] AC-1.3: Today's capacity is net of calendar events and recurring blocks (ST-09, ST-12) and the proposal shows load before and after against it.
- [ ] AC-1.4: With no urgent, slipped or new item the moves are exactly what `plan.overflow` shows today, except that the day they go to is the first later day of the week with room (not always tomorrow), and a closed day keeps nothing (`plan.overflow` keeps the first task even then).
- [ ] AC-1.5: The result depends only on stored data, the calendar and the clock, not on the device (AC-1.5 of ST-12).

### US-2: Accept it, or adjust
**As** the pilot, **I want** to accept all of it or only some of it, **so that** I stay the one who decides.

- [ ] AC-2.1: Applying writes only the planned days I accepted; each accepted move must be in the proposal computed now, else the whole call is refused and nothing is written (`proposal_changed`).
- [ ] AC-2.2: Applying twice changes nothing the second time.
- [ ] AC-2.3: From the terminal the list may be omitted: the apply then accepts the whole proposal computed now.

### US-3: Be asked when the tool cannot decide
**As** the pilot, **I want** a question with concrete choices where there is no right answer, **so that** the tool never guesses.

- [ ] AC-3.1: An urgent or overdue item that does not fit today (even with every other item pushed out) produces one question when it has two or more choices: plan it today anyway (over capacity), or plan it on the first later day where it fits.
- [ ] AC-3.2: An item pushed out of today with no room left in this week produces one question when a day after the week has room: keep it today (over capacity), or move it to that day. With no such day there is no question, a warning instead (`too_long` or `no_room`), and the item stays.
- [ ] AC-3.3: An item invalid after a merge (title empty, dated commitment without due date) produces one question, with two choices that need no typed value.
- [ ] AC-3.4: While a question is open, nothing related to its item moves; the other moves of the proposal still apply.
- [ ] AC-3.5: Answering applies the chosen effect, closes the question and changes nothing else, in one write; answering a closed question is refused.
- [ ] AC-3.6: Two devices computing the same situation produce the same question id; after a merge there is one question. The same situation never gives two open questions (RG-13.7).

### US-4: See and answer it on the Today screen (third PR)
**As** the pilot, **I want** the proposal and the questions on the Today screen, **so that** I need no terminal.

- [ ] AC-4.1: Today shows the proposal with a control per move, **Accept** (the checked moves) and the load before and after.
- [ ] AC-4.2: Open questions are listed with their options as buttons; the generic choose on the item is refused with a pointer to `arbitre.item.answer`.
- [ ] AC-4.3: Offered only when the catalogue has the actions (greyed otherwise); no calendar needed.

## Difference from AC-13.4 and 13.5 of the v3 story
AC-13.4 says an urgent item or an overflowing day provokes a question and the tool never settles it alone. Here routine overflow and an urgent item that fits are **proposal lines**: nothing is written until the pilot accepts, and a question exists where the tool cannot decide. AC-13.5 and 13.6 (an open question moves nothing related, concrete choices, immediate answer) hold for every question.

## Out of scope (stated)
- Overnight and scheduled recompute, first worked day of the week (ST-11, RG-13.6, 13.8).
- Times inside the day, calendar blocks, privacy preview (ST-14, ST-15a); a block moved by hand (RG-12.3, ST-16).
- Pulling an item from a later day into today when capacity grew (A-5): the answer shows the free minutes.
- A question option that needs a typed value (a new duration, a due date, a title): the pilot fixes it with `plan.edit`, the situation then disappears and the tool retires the question (RG-7.3 stays an existing action).
- Expiry, grouping or ordering of questions (RENVOI-6).
- `replan` of the week (ST-12 A-12).
