# Arbitrations for Quentin: ST-14

Defaults below are taken and the work continues; each is reversible before or after the code (most are one constant or one rule in `draw.rs`). Marked **needs you** where the answer is yours and not a technical call.

## A-1: Title when there is no public subject (RENVOI-4) **needs you**
- **Question**: what does a colleague read when you set no subject?
- **Options**: (a) the bare neutral marker `Focus`; (b) `Focus — busy` or another fixed word; (c) no block is drawn until a subject exists; (d) a truncated item title.
- **Default**: (a). It carries nothing from the item and reads naturally. (d) leaks; (c) makes the plan invisible until every item is labelled; (b) adds a word for no gain.
- **Recommendation**: (a). The neutral title is one constant (`NEUTRAL`).
- **Decision (Quentin, 2026-12-07):** neutral title `Focus` kept.

## A-2: Who may set a public subject, and is the title guarded? **needs you**
- **Question**: `plan.edit --public` decides what colleagues read. `plan.edit` is open to any caller (ST-12 A-8); an agent session could set a subject, even the item's own title.
- **Options**: (a) open, like every `plan.edit` field; the real gate is ST-15b, which shows the exact titles it is about to write and writes only on your go; (b) `pilot_only` (interface only, no CLI, no MCP) for the subject; (c) open, plus a refusal when the subject contains the item's title.
- **Default**: (a). Nothing is visible to colleagues until ST-15b writes, and the preview shows it. (b) costs a new wiring action and a UI before the terminal user can label anything; (c) polices a case the pilot may want and is bypassed by one letter.
- **Recommendation**: (a) now, and make ST-15b's write confirmation show every title (a condition recorded in ST-15b's story). If you want pilot-only, it is a separate change to the foundation's author rules.
- **Decision (Quentin, 2026-12-07):** open to any caller, on the condition that ST-15b's write confirmation shows every title.

## A-3: Work hours **needs you**
- **Question**: ST-09 counts the whole local day; a block needs a time of day.
- **Options**: (a) fixed 09:00 to 18:00 local, constants; (b) a setting (`plan.hours.set`, default 09:00 to 18:00); (c) derive from the capacity setting (a day starting at 09:00 and lasting capacity plus lunch).
- **Default**: (a): one pair of constants (`WORK_START`, `WORK_END`). Your real hours are the only input; (b) is an action, a record and a screen for a value that may never change.
- **Recommendation**: (a), and tell me your hours if not 09:00 to 18:00. (b) is a small follow-up when a second value exists.
- **Decision (Quentin, 2026-12-07):** work hours 09:00 to 18:00 as constants.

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
- **Decision (Quentin, 2026-12-07):** kept.

## A-11: A screen for the preview
- **Options**: (a) none in this story: CLI and MCP only; (b) a third PR, Gen zone, a day timeline in the Today card.
- **Default**: (a). The timeline (frame 04's greyed calendar) is more useful once ST-15b writes; the answer already has the structure (`view` apart from `items`).
- **Recommendation**: (a); (b) as its own story after ST-15b if you want it.
- **Decision (Quentin, 2026-12-07):** CHANGED. Option (b), narrowed: the block preview is shown in Today's existing day view (wireframe frame 04), not as a separate timeline story. A small Gen-zone PR is added to the plan as PR 3 (`04_plan.md`), after PR 1 (the preview data) and independent of PR 2.

## A-12: Drawing on an unread calendar
- **Default**: drawn anyway (a fallback calendar with no meetings), flagged `writable: false`; ST-15b writes only when `writable`. Refusing to draw would hide the preview when the calendar is down.
- **Recommendation**: as default.
- **Decision (Quentin, 2026-12-07):** kept.

## A-13: Placement order
- **Options**: (a) first fit with consumption (a small later item may take an earlier gap), as `plan_week` (ST-12 A-2); (b) a cursor that never goes back (strict chronological order of the stack, gaps unused).
- **Default**: (a): fewer `no_slot`, same rule as the week plan.
- **Recommendation**: (a).

## A-14: Where the block key lives, who adds it, in which order (settled with ST-15a)
- **Question**: ST-14 and ST-15a were written in parallel and disagreed (a `Drawn.key` beside the port's `Block`, `Event` and `Agenda::create` growing a key, versus `Block.key`).
- **Options**: (a) `agenda::Block` gains `key`; `Drawn` has no key of its own; the field is added by ST-15a PR 1 (the port PR), which merges first; (b) `Drawn.key` plus a conversion to a keyed `Block` in ST-15b's wiring; (c) the key on `Event`.
- **Default**: (a). One type from the draw to the write, no conversion, no second place for the key; `Event` and the `Agenda` trait keep their shape (`create` already takes a `Block`). The cost: the privacy-by-type argument weakens from "`Block` is exactly the visible set" to "`Block` has no field for an item title or id, and `view()` drops the key"; the tests on the real output carry it. (b) keeps the type pure but duplicates the key and adds glue; (c) widens a type that ST-10's `CalEvent` mirrors.
- **Order**: ST-15a PR 1, then ST-14 PR 1, then ST-14 PR 2 and ST-15a PR 2 in any order, then ST-15a PR 3 (pins, which edits `draw_days`), then ST-15b.
- **Recommendation**: (a). Reversible until ST-15a PR 1 merges.

## A-15: The key is opaque (CONFLIT-11)
- **Question**: ST-15b stores the key as the marker and derives the event id from it; ST-14's first key held the clear item id, whose seed may name a source.
- **Options**: (a) opaque key from the start: `<date>/<hex FNV-1a 64 of the item id>`; (b) clear key, hash in the adapter if S3-V finds the marker visible; (c) a stored random per-item token.
- **Default**: (a). (b) breaks the join (the calendar returns the hash, the wanted list holds the clear key) and does not cover the event id; (c) is a new record for what a pure function gives.
- **Recommendation**: (a). The daily key `<date>/daily` holds nothing of any item. Only the date remains, which `start` shows anyway.

## Other items
- **Decision (Quentin, 2026-12-07):** every other technical default (A-4 to A-9, A-13 to A-15) kept.
