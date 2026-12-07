# Requirements: ST-15a, Block reconciliation (pure rule, on the simulator)

Sources: `.ctdd/cadre/history/04_plan_v3.md` "ST-15a" (US-10 AC-10.5, 10.6 logic; US-6 edge "item deleted with a block"; RG-10.4 to 10.7, 6.5; PROP-10, 14, 15, 16; AMB-22); `.ctdd/cadre/02_specs.md` SPEC-US-10, SPEC-US-12 (RG-12.1, RENVOI-3); `.ctdd/cadre/03_archi.md` ("Declarative reconciliation", port `Agenda`); `.ctdd/cadre/04_plan.md` v4.3 epic 5 row 8; ST-09 (`Agenda` port, `SimAgenda`), ST-10 (Google read, `own` marker read); issue #74. Written in English.

## Pilot's framing
The plan will draw blocks on the calendar (ST-14: what the plan wants, with the title a viewer sees). This story is the rule that makes the calendar match that wish with the fewest writes, and that never touches what the tool does not own. It is pure and runs on the simulator; the Google write is ST-15b, the hand-moved block following the stack is ST-16.

## Cycle
**Full.** Zone `Full` (PROP-14 is blocking, the rule decides which calendar events get written or deleted, and it edits the `Agenda` port that ST-10 and ST-15b share). The light cycle needs zone `Gen` or `Std` for every file; not the case. Size M to L: with the pins of US-5 (PR 3) about 3.5 h with agents, 1 h more than row 8 of the plan says (arbitrations A-10).

## Dependencies
- ST-14 (block plan, parallel session): the interface is settled in both folders (`arbitrations.md` A-1, ST-14 A-14): the port's `Block {key, title, start, end}`, the `key` field added by **this story's PR 1**, which merges first; ST-14 fills it with an opaque key `<date>/<hex>` (`<date>/daily` for the daily block). PR 1 and PR 2 need nothing else from ST-14; PR 3 (pins) edits ST-14's `draw_days` and needs its PR 1 on `main`.
- ST-09 (`Agenda`, `SimAgenda`) and ST-10 (read adapter) are on `main`.

## User stories

### US-1: The calendar follows the blocks the plan wants
**As** the pilot, **I want** the blocks in my calendar to match what the plan wants, **so that** my agenda says what I will do.

- [ ] AC-1.1: A wanted block with no block of the tool in the calendar is created.
- [ ] AC-1.2: A block of the tool that no wanted block asks for (item done or deleted, day changed) is removed, and a daily block that shrinks is updated (RG-10.4).
- [ ] AC-1.3: A block already as wanted costs no write; running the rule twice gives no operation the second time.
- [ ] AC-1.4: The title of a block of the tool is always the wanted one, even if it was edited by hand (what a viewer sees is the plan's decision).

### US-2: Nothing that is not mine is touched
**As** the pilot, **I want** the tool to write only its own events, **so that** colleagues' meetings and my personal events are safe.

- [ ] AC-2.1: With events of mixed origins (meetings, personal events, blocks of the tool), no operation targets an event that is not a block of the tool (PROP-14).
- [ ] AC-2.2: The simulator refuses an update or a delete of an event that is not the tool's.

### US-3: Failure and two devices do not create doubles
**As** the pilot, **I want** an outage or two computers to leave at most one block per item and per day, **so that** the calendar stays clean.

- [ ] AC-3.1: When the calendar fails in the middle of a run, a later run completes the work with no duplicate (PROP-15); the stack is untouched either way.
- [ ] AC-3.2: Two devices that reconcile from the same plan end with at most one block per key (PROP-16), by a create that refuses an existing key, and by removing extra copies on the next pass.

### US-4: A block I moved or removed by hand
**As** the pilot, **I want** the tool to respect where I put a block, **so that** the calendar is mine.

- [ ] AC-4.1: A block moved or resized by hand is never moved or resized back by this rule (its title still follows AC-1.4).
- [ ] AC-4.2: The boundary with ST-16 is written (specs, RG-ST15-7): this rule neither reads nor writes the stack; ST-16 acts on the stack and on the wanted list upstream.

### US-5: The draw keeps the blocks that are still valid (pins)
**As** the pilot, **I want** the blocks already in my calendar to stay where they are as long as they still fit, **so that** a new item or the passing minutes do not rewrite my day.

- [ ] AC-5.1: `draw_days` takes `pins` (key, start) read from own blocks; a pinned block whose span still lies in the day's free time (before the "now" cut) is drawn at its pinned start, with the length the plan gives; the others are placed as ST-14 specifies, around the pins.
- [ ] AC-5.2: With an empty `pins` the output is exactly ST-14's.
- [ ] AC-5.3: Draw, apply, draw again with the pins read back: the same blocks, so `reconcile` returns no operation, whatever the clock did in between (today included).
- [ ] AC-5.4: A hand-placed (touched) block is pinned like any other: the wanted list agrees with the calendar and no wanted block overlaps it.

## Tasks (summary; detail in `04_plan.md`)
T-1 port and simulator; T-2 the pure rule; T-3 the apply loop and the properties on the simulator; T-4 pins in `draw_days`.

## Out of scope (stated)
- Computing the wanted blocks, titles, times of day, the daily block (ST-14); only the pins argument of US-5 touches that code.
- Writing to Google, the marker as an extended property, a client-chosen event id, S3 checks (ST-15b).
- Reading a hand move into the stack, "out of capacity", late items, the overflow question (ST-16).
- A catalogue action, the `plan.recompute` wiring, any record in the store: this story adds no action (A-3).
