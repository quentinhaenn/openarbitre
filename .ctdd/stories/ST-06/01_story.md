# Requirements — ST-06: The sorted stack, a score you can explain, one gesture at a time

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-06; `01_story.md` US-9 (AC-9.1 to 9.6) and QD-1; `02_specs.md` SPEC-US-9 (RG-9.1 to 9.7), SPEC-US-34 (RG-34.1 to 34.5), CONFLIT-2, 10, 19, N-10, N-16; every "Arbitrages de Quentin" section of `.ctdd/cadre/` (binding: [ARB-DA 4] the score changes a rank only on insertion and on "apply"; the stack is the authority for order); `03_archi.md` "Extension du 2026-12-05" § "Planning : un geste à la fois". Merged and consumed: ST-A1 PR 1 (`Item`, `Edge`, `playable`, `unblocks`), ST-05 (`arbitre-plan`: the planning extension, `plan.add/edit/done/delete/reopen/list/show`).

Names follow the `CONTRIBUTING.md` glossary. New terms:

| Spec term (French) | Code name |
|---|---|
| pile | stack |
| rang | rank (a fractional key, `plan/item/<id>.rank`) |
| ordre proposé, score | proposed order, score |
| facteurs : priorité, temps disponible, urgence, temps nécessaire, débloque | factors: `priority`, `fits`, `urgency`, `short`, `unblocks` |
| poids | weights |
| appliquer | apply |
| geste courant | current gesture |
| question épinglée | pinned question |
| saut de file | queue jump (an announced change of the current gesture) |

## Context
Today the list of items is in creation order and nothing says what to do first. Quentin runs several agent sessions in parallel and loses the thread: gestures arrive while he is on another one, the order shifts under him, and a question asked earlier gets buried. ST-06 gives one sorted stack that he orders, an order the tool can propose and explain but never imposes, and a view that shows one gesture at a time with its question kept in front of him.

## Target users
- **The pilot (Quentin)**, alone, in a terminal between agent runs: reads the stack, moves an item, asks "what now?", answers a question.
- **An assistant** (MCP, later): same actions, structured result.
- **Agents** never rank and never see the stack: they only create items through their own module (ST-33); ST-06 inserts those items in the stack when the planning first sees them.

## User Stories

### US-1: See the whole stack in one order (US-9, AC-9.1 to 9.5)
**As** the pilot, **I want** to list all my active items in a single order, **so that** I decide myself what goes first.

**Acceptance Criteria:**
- [ ] AC-1.1: The stack lists every active item of the pilot, planned or not, in one order, whatever their number (a stack of 1,000 is listed whole, none dropped).
- [ ] AC-1.2: Each line shows the item's position, type, duration, due date if any, and planned day if any.
- [ ] AC-1.3: An item with no planned day carries a visible "not planned" mark, also in the structured output.
- [ ] AC-1.4: Moving an item to a position puts it exactly there, leaves the relative order of the others unchanged, and the new order is kept after the tool is closed and reopened.
- [ ] AC-1.5: Moving to a position that does not exist (0 or beyond the end), or moving an item that is done, deleted or unknown, is refused with a message that says why; nothing changes.
- [ ] AC-1.6: Changing the agenda, the clock, a duration or any other input of the score never changes a position.
- [ ] AC-1.7: An empty stack prints a message that names the next step, with a success exit code.

**Nominal:** On Monday the pilot lists a stack of 20 and moves a subject from 14th to 1st; items 1 to 13 are now 2 to 14, the rest has not moved.

**Edge cases:**
- Two devices move different items offline, then meet: the stack still has one total order (no two items at one position, none lost) and the user sees the resulting order.
- An item created by an agent (not through `plan add`) appears in the stack at the first planning action after its creation, never silently missing.
- Done and deleted items never show; done items stay in history (`plan list --status done`).

### US-2: Let the tool propose an order, and see why (AC-9.6, RG-9.6)
**As** the pilot, **I want** a proposed order made of five factors I can weigh, with the breakdown for each item, **so that** I can trust or contest it.

**Acceptance Criteria:**
- [ ] AC-2.1: Each item has a score from five factors (priority, time available, urgency, time required, what it unblocks); the score is a weighted sum.
- [ ] AC-2.2: The pilot reads the weights and changes any of them; a negative weight is refused and nothing changes.
- [ ] AC-2.3: For any item, the pilot sees per factor its value, its weight and its contribution, and the total. Human and structured outputs carry the same numbers.
- [ ] AC-2.4: With no agenda connected, the time-available factor is 0 and is shown as "capacity unknown", not as a silent zero.
- [ ] AC-2.5: Two items with equal scores are ordered by a fixed tie-break (identifier), so the proposal is identical every time.
- [ ] AC-2.6: The proposed order can be read without applying it.
- [ ] AC-2.7: "Apply" reorders the whole stack to the proposed order, says how many items moved, and (with insertion and move) is the only way a position changes.

**Nominal:** The pilot lists with scores, sees an item at position 9 whose score is the highest because it unblocks four others, reads its breakdown, then either moves it up by hand or applies the proposal.

**Edge cases:**
- All weights zero: every score is 0, the proposal is the identifier order, and the breakdown says so.
- A manual move after an "apply" stays: nothing re-sorts it later.

### US-3: A new item lands where it should, never above what I am doing (AC-9.6, RG-9.7, N-10)
**As** the pilot, **I want** a new item to take a place by its score without disturbing the others or the gesture I am on, **so that** the order does not move under my hands.

**Acceptance Criteria:**
- [ ] AC-3.1: A new item is placed just above the first item whose score is strictly lower, or last if none; all other items keep their relative order.
- [ ] AC-3.2: It is never placed above the current gesture, except if it is marked urgent; an urgent item goes in front and the pilot is told (US-5).
- [ ] AC-3.3: Items created by agents are placed the same way, at the first planning action after they appear, in creation order, with the score of that moment.
- [ ] AC-3.4: After insertion, a change of any score input (a blocker done, urgency flipped, time available) changes no position.
- [ ] AC-3.5: "This item blocks many others but sits low" may be shown as a suggestion; it changes no position.

**Nominal:** Items score 0.9, 0.4, 0.8 at positions 1 to 3 and a new item scores 0.7: it takes position 2 (just above the first strictly lower score is 0.4, at position 2), the others keep their order. If position 1 is the current gesture, the new item still lands at position 2 or below, never above it.

**Edge cases:**
- Empty stack: the item takes position 1.
- Several items appear at once (an agent batch): inserted one by one in creation order, each seeing those before it.

### US-4: One gesture at a time (US-34, RG-34.1, 34.5)
**As** the pilot, **I want** to see only my current gesture, **so that** I act on one thing instead of reading the pile.

**Acceptance Criteria:**
- [ ] AC-4.1: The current gesture is the first playable item in stack order (no active blocker, in no loop).
- [ ] AC-4.2: The view shows that gesture only (title, type, duration, due date, and one line on why it is first), not the stack.
- [ ] AC-4.3: When nothing is playable, the view says how many items wait ("3 items are waiting on others").
- [ ] AC-4.4: Done items never appear in this view.
- [ ] AC-4.5: The pilot can ask for the whole stack from this view, with the breakdown of every item.

**Nominal:** "What now?" answers with one item; the pilot does it, marks it done, asks again and gets the next.

**Edge cases:**
- Empty stack: "nothing to do", success code.
- Everything blocked: the waiting message, no current gesture, no error.

### US-5: A question stays in front of me; a jump is announced (US-34, RG-34.2, 34.4)
**As** the pilot, **I want** an open question to stay pinned and any change of my current gesture to be announced, **so that** nothing is buried and nothing changes silently.

**Acceptance Criteria:**
- [ ] AC-5.1: At most one question is shown at a time; it stays until answered; an arrival never replaces it unless it is inserted above it in the stack (Q2 (b): the first question in stack order is shown, with the count of the others).
- [ ] AC-5.2: An urgent item is never hidden by a pinned question: both are shown, the urgent one announced.
- [ ] AC-5.3: If the current gesture changes without the pilot acting on it (an urgent item arrives, a blocker is added, a source closes it), the next view says what it was, what it is now and why. The pilot's own `done`, `delete` or move of the current gesture is not announced.
- [ ] AC-5.4: Score inputs varying (time available 14:00 to 14:05, a blocker done elsewhere) change neither the current gesture nor the pinned question, and produce no announcement.
- [ ] AC-5.5: An announcement is shown once per device and is not lost if the pilot does not look right away.

**Nominal:** Three agent reports arrive while a question is open: the same question stays on screen with "2 more questions waiting" under it.

**Edge cases:**
- An urgent item arrives while a question is pinned and gesture A is current: the view shows the urgent item, the question, and "jumped ahead of A: marked urgent".
- Two devices: each announces on its own view.

## Business rules (global)
- The stack is the authority for order (RG-9.4): no agenda event, duration change or score input moves a rank.
- A rank changes in exactly three ways: insertion, a move by the pilot, "apply". A manual order is final.
- Weights are the user's settings; defaults are a product choice (Q1).
- The planning never reads another module's namespace; agents never call the planning (RG-5.3).
- A read may insert items not yet ranked (authored `System`); it never touches ranks already set.

## Out of scope
- Placing items in days or agenda blocks (ST-08 and after): the planned day is displayed when it exists; nothing in ST-06 writes it.
- Reading an agenda: time available stays unknown until an agenda module exists; the factor is wired, its input is not.
- Questions raised by other modules (reports, batches, "already done?"): ST-06 pins the pilot's open decisions only; other sources plug into the same rule later.
- Graphical view, evening recap, notifications outside the terminal (ST-36, B10).
- Customer urgency, zone criticality, due-date-driven urgency (backlog): urgency is the "marked urgent" flag of ST-05.
- Changing the five factors or their formulas (fixed by the specs).

## Hypotheses
- [HYPOTHESIS] The pilot's stack is the active work items whose recipient is the pilot (CONFLIT-22).
- [HYPOTHESIS] The pinned question is an open decision of the pilot; with several, the first in stack order is pinned (Q2 (b), arbitrated 2026-12-05; was "oldest" in the first draft).
- [HYPOTHESIS] The current gesture excludes the pinned question: the question is shown beside it.
- [HYPOTHESIS] Time available is "capacity unknown" in V1 (N-16); no daily-capacity setting is added.

## Open questions
- Q1 (product): default weights.
- Q2 (product): which open decision is pinned when there are several (RENVOI-6).
