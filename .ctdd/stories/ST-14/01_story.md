# Requirements: ST-14, Block plan and privacy preview

Sources: `.ctdd/cadre/history/04_plan_v3.md` "ST-14" (US-10 AC-10.1 to 10.4; US-11 AC-11.1 to 11.4; RG-10.1 to 10.3, 11.1 to 11.5; INV-42 to 49; CONFLIT-9, CONFLIT-11; RENVOI-1, 2, 4, 5, 8); `.ctdd/cadre/02_specs.md` SPEC-US-10, SPEC-US-11; `.ctdd/cadre/04_plan.md` v4.3 epic 5 row 7 (blocks drawn, with what a calendar will show); ST-12 (`week.rs`, `weekplan.rs`: window, `plan.week` shape), ST-13 (`arbitrate.rs`, `dayarb.rs`: the arbitrated day), ST-09 (`day.rs` `calendar_day`: free intervals), ST-10 (`crates/calendar`: the `own` marker `openarbitre.block`); issue #73. Written in English.

## Cycle: full

Not light (`docs/decisions/light-cycle.md`): the files are zone `Full` (the privacy rule is the product's promise to colleagues, "Per rule" in the plan and "forte" in v3), so the light cycle's zone condition fails. Size M. No frozen-contract change (`arbitre-plan` only). In doubt, full.

## Need

Today the plan lives as a planned day per item (ST-12, ST-13). A colleague sees nothing of it, and the pilot cannot yet see what a calendar would show. This story **draws** the plan as time blocks and **previews exactly what a calendar viewer would see**, before any write exists. Writing is ST-15b; reconciling with what is already in the calendar is ST-15a. Here: pure logic on the simulator, read-only, one action.

The privacy rule is the point: a colleague sees **only** `{title, start, end, busy}`; the title is `Focus — <public subject>`, or a neutral `Focus` when the pilot gave no public subject. The item's own title, description, due date and type never reach a block (AC-11.2).

## Where this differs from the v3 sheet
- **No second block model.** The thing drawn is the port's existing `agenda::Block`, which gains one field, `key` (added by ST-15a PR 1, on `main` before this story's code: A-14). The visible set is `{title, start, end, busy}`; `key` is not part of it and reaches the answer's `view` through no code path (`view()` is the one constructor, A-14). `block.rs`'s `Recurring` is a different thing (routines that take minutes from capacity) and is not drawn here (A-9).
- **No default subject taken from the title** (RG-11.5, RENVOI-4): neutral `Focus`, never a derivation of the title (A-1).
- **Times come from here**, not from ST-12/13 (which place days only, ST-13 A-1 deferred times to this story): a work window, the calendar's free intervals, a 15-minute grid (A-3, A-10).
- **No split of an item** over several slots (RENVOI-1, 2): an item with no continuous slot is reported, not cut (A-5, A-7).
- **Preview only**: no action writes a block. `plan.blocks` is not mutating; its one mutating neighbour is `plan.edit --public`, the public subject (A-2).

## Target user
The pilot, before trusting the tool with his calendar; later ST-15a/15b, which consume the drawing.

## User Stories

### US-1: See my day as blocks
**As** the pilot, **I want** my planned items drawn as blocks between my meetings, **so that** I see the day the calendar would hold.

- [ ] AC-1.1: Each active item planned on a day of the window, with duration >= 30 min, gets one block of exactly its duration on that day (AC-10.1, 10.2).
- [ ] AC-1.2: Items under 30 min do not get their own block: one daily block per day, of `max(30, sum of their minutes)` (AC-10.3).
- [ ] AC-1.3: No block overlaps a counted calendar event (meeting, tentative, no response; not declined, not "available", not all-day) or another block (AC-10.4), and each lies inside the work hours of its day.
- [ ] AC-1.4: Blocks follow the stack order: the higher an item, the earlier it is placed; the result depends only on stored data, the calendar, the clock and the work hours, not on the device (AC-1.5 of ST-12).
- [ ] AC-1.5: An item that finds no continuous slot is listed as unplaced with the reason `no_slot`; nothing is cut or squeezed.
- [ ] AC-1.6: Today's blocks start no earlier than now; a day that is closed (weekend, absence) holds no block.

### US-2: See what a colleague would see
**As** the pilot, **I want** the exact title, start, end and status a colleague sees for each block, apart from what I see, **so that** I can judge it before anything is written.

- [ ] AC-2.1: Each block carries a `view` object with `title`, `start`, `end` and `status` (`busy`) and nothing else: this is the whole visible set (AC-11.1, 11.2).
- [ ] AC-2.2: `view.title` is `Focus — <public subject>` when the item has a valid public subject, else exactly `Focus`; the title of the item, its id and its type appear in no field of `view` (AC-11.2, RG-11.5).
- [ ] AC-2.3: The daily block's title is the constant `Focus — small tasks`, whatever the small items say (AC-11.4).
- [ ] AC-2.4: The pilot's own side (which items a block stands for, their titles) is in separate fields, never inside `view`.
- [ ] AC-2.5: The answer says whether the calendar was really read (`agenda`, `writable`): blocks drawn on an unread calendar are a preview only.

### US-3: Choose what a colleague reads
**As** the pilot, **I want** to set a public subject per item, independent of its title, **so that** the block says "Focus — HR" while the item says what it says (AC-11.3).

- [ ] AC-3.1: `plan.edit --public "<subject>"` sets it, `--remove-public` clears it; it is a field of the item's plan record, distinct from the title; changing it changes the block title and nothing else.
- [ ] AC-3.2: A subject is 1 to 40 characters of letters, digits, spaces and `- _ . , & / ( ) ' +`, no leading or trailing space; anything else is refused at set time.
- [ ] AC-3.3: A stored subject that does not satisfy AC-3.2 (merged from another device, hand-edited) is treated as absent: the block gets the neutral `Focus`, never the title.

## Out of scope (stated)
- Writing, moving or deleting calendar events; the Google write scope; the marker as a property of a real event (ST-15b, S3-V). Which existing events to keep, create or delete; hand-moved blocks (ST-15a, ST-16).
- Drawing the recurring blocks of ST-12 (A-9); a work-hours setting (A-3); splitting an item (A-5, A-7); stable times across recomputes (A-8, ST-15a); a screen for the preview (A-11).
- Several calendars and accounts (BL-2).

## Boundary with ST-15a and ST-15b
| | ST-14 (this story) | ST-15a | ST-15b |
|---|---|---|---|
| Gives | `Drawn {date, kind, items, block}` per block (`block: Block {key, title, start, end}`), `draw_days(...)`, `plan.blocks`, the public subject, an opaque deterministic `key` | consumes `Drawn.block` as the expected plan (`Vec<Block>`) | consumes the same, writes it |
| Adds | | `Block.key` (PR 1, merged first), `OwnBlock`, `Agenda::own_blocks`/`update`; `reconcile(window, wanted, own) -> ops` (create, update, delete); keys matched to calendar events; pins: existing own blocks that are still valid are placed first, an extra argument of `draw_days` (additive, ST-15a PR 3); PROP-14, 15, 16 | Google adapter write, scope `calendar.events`, marker `openarbitre.block` = key (opaque if S3-V finds it visible), `transparency` opaque, no description, no attendees; PROP-14 at the adapter; S3-V real visibility test |
| Never | writes, reads existing own events, touches the `Agenda` trait or `Event` | draws | decides titles or times |

The one contract between them: **the writer writes `Drawn.block` (title, start, end) plus status busy plus the marker (an opaque form of `key`), and no other field**, and writes only when `writable`: the caller of ST-15a's `sync` is the one that checks it (ST-15b's wiring), because a wanted list drawn on an unread calendar would move or delete real blocks.
