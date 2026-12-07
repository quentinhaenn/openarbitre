# Arbitrations for Quentin: ST-14

Defaults below are taken and the work continues; each is reversible before or after the code (most are one constant or one rule in `draw.rs`). Marked **needs you** where the answer is yours and not a technical call.

## A-1: Title when there is no public subject (RENVOI-4) **needs you**
- **Question**: what does a colleague read when you set no subject?
- **Options**: (a) the bare neutral marker `Focus`; (b) `Focus — busy` or another fixed word; (c) no block is drawn until a subject exists; (d) a truncated item title.
- **Default**: (a). It carries nothing from the item and reads naturally. (d) leaks; (c) makes the plan invisible until every item is labelled; (b) adds a word for no gain.
- **Recommendation**: (a). The neutral title is one constant (`NEUTRAL`).

## A-2: Who may set a public subject, and is the title guarded? **needs you**
- **Question**: `plan.edit --public` decides what colleagues read. `plan.edit` is open to any caller (ST-12 A-8); an agent session could set a subject, even the item's own title.
- **Options**: (a) open, like every `plan.edit` field; the real gate is ST-15b, which shows the exact titles it is about to write and writes only on your go; (b) `pilot_only` (interface only, no CLI, no MCP) for the subject; (c) open, plus a refusal when the subject contains the item's title.
- **Default**: (a). Nothing is visible to colleagues until ST-15b writes, and the preview shows it. (b) costs a new wiring action and a UI before the terminal user can label anything; (c) polices a case the pilot may want and is bypassed by one letter.
- **Recommendation**: (a) now, and make ST-15b's write confirmation show every title (a condition recorded in ST-15b's story). If you want pilot-only, it is a separate change to the foundation's author rules.

## A-3: Work hours **needs you**
- **Question**: ST-09 counts the whole local day; a block needs a time of day.
- **Options**: (a) fixed 09:00 to 18:00 local, constants; (b) a setting (`plan.hours.set`, default 09:00 to 18:00); (c) derive from the capacity setting (a day starting at 09:00 and lasting capacity plus lunch).
- **Default**: (a): one pair of constants (`WORK_START`, `WORK_END`). Your real hours are the only input; (b) is an action, a record and a screen for a value that may never change.
- **Recommendation**: (a), and tell me your hours if not 09:00 to 18:00. (b) is a small follow-up when a second value exists.

## A-4: Today's blocks and the clock
- **Options**: (a) nothing before now (rounded up to the grid) is free; (b) ignore the time of day.
- **Default**: (a). (b) would draw the morning's blocks at 09:00 when you arbitrate at 14:00.
- **Cost**: today's blocks move with the clock; on two devices at different minutes the answers differ. ST-15a's pinning (A-8) is what stops the calendar from being rewritten at each call.
- **Recommendation**: (a).

## A-5: No continuous slot (RENVOI-2)
- **Options**: (a) the item is listed `no_slot`, not drawn, no question; (b) split it into several blocks; (c) ask a question (ST-13 style).
- **Default**: (a). (b) breaks "one block per item" (RG-10.7) and makes reconciliation heavier; (c) would put a stack question in a story that otherwise only reads.
- **Recommendation**: (a). If it hurts, (b) is a change in `place` only, with its own key suffix.

## A-6: The daily block of small items (RENVOI-5)
- **Options**: size `max(30, sum)` as specified, no cap; or a cap with several daily blocks. Placement last or first. Title constant.
- **Default**: no cap, placed after the large items, title `Focus — small tasks`, none when there are no small items. The empty-block and moved-block cases (RENVOI-5) belong to ST-15a and ST-16.
- **Recommendation**: as default.

## A-7: Item longer than a day or than the work hours (RENVOI-1)
- **Default**: not split, `no_slot`; the week plan already warns `too_long` upstream (ST-12).
- **Recommendation**: as default.

## A-8: Stable times across recomputes (pins)
- **Question**: a new top item shifts every later block of the day, so drawing from scratch would make ST-15b rewrite the calendar at each change.
- **Options**: (a) ST-14 draws from scratch; ST-15a adds `pins` (existing valid own blocks stay put) as an additive argument; (b) put pins in ST-14 now, fed by an empty list.
- **Default**: (a). The existing events are ST-15a's input, and case 19 keeps the extension additive. (b) is a parameter nothing calls.
- **Recommendation**: (a). Known cost until ST-15a: the drawing is a proposal, not a quiet diff.

## A-9: Recurring blocks of ST-12
- **Options**: (a) not drawn, not reserved; (b) drawn as blocks (their title would reach colleagues); (c) reserved as free-time slack.
- **Default**: (a): they lower capacity already; drawing them needs its own privacy decision (a "Lunch" title).
- **Recommendation**: (a).

## A-10: 15-minute grid
- **Default**: starts on a 15-minute grid anchored at the local midnight (`GRID = 15`; `1` turns it off). Costs up to 14 minutes after a meeting that ends off-grid.
- **Recommendation**: keep.

## A-11: A screen for the preview
- **Options**: (a) none in this story: CLI and MCP only; (b) a third PR, Gen zone, a day timeline in the Today card.
- **Default**: (a). The timeline (frame 04's greyed calendar) is more useful once ST-15b writes; the answer already has the structure (`view` apart from `items`).
- **Recommendation**: (a); (b) as its own story after ST-15b if you want it.

## A-12: Drawing on an unread calendar
- **Default**: drawn anyway (a fallback calendar with no meetings), flagged `writable: false`; ST-15b writes only when `writable`. Refusing to draw would hide the preview when the calendar is down.
- **Recommendation**: as default.

## A-13: Placement order
- **Options**: (a) first fit with consumption (a small later item may take an earlier gap), as `plan_week` (ST-12 A-2); (b) a cursor that never goes back (strict chronological order of the stack, gaps unused).
- **Default**: (a): fewer `no_slot`, same rule as the week plan.
- **Recommendation**: (a).
