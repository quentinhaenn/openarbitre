# Functional specifications: ST-14, Block plan and privacy preview (v2, after the devil's advocate pass)

Sources: `01_story.md`; SPEC-US-10 and SPEC-US-11 of `.ctdd/cadre/02_specs.md` (RG-10.1 to 10.3, 11.1 to 11.5; INV-42 to 49); ST-12 specs (`week::window`, `plan.week`); ST-13 (the arbitrated day is the stored planned day); `crates/plan/src/{agenda,day,dayplan,week,weekplan,item,lib}.rs`; `crates/calendar/src/events.rs`. Written in English.

## Glossary
| Term | Definition |
|---|---|
| today `T`, now `N` | the clock's local date and instant, read once and threaded through. |
| window `W` | the days `(from, n)` of `week::window(T, from, span)`: same default, same bounds and errors as `plan.week` (ST-12 RG-ST12-1). |
| day list `D(d)` | the active stack members of the pilot (not question items, `is_plan_question(&Item)`) whose **decoded** planned day is `d`, `d` in `W`, in stack order `(rank, id)`. Items without a day, with a day before `T` or with a day outside `W` are not drawn; their count is `undrawn`. |
| small / large | `duration < 30` / `duration >= 30` (`MIN_BLOCK = 30`). `S(d)` = small items of `D(d)`, `L(d)` = large ones. |
| work hours | `[09:00, 18:00)` local, constants `WORK_START = 540`, `WORK_END = 1080` minutes after local midnight (A-3). |
| grid | 15 minutes, anchored at the local midnight of the day (`GRID = 15`, A-10). `ceil(t)` rounds an instant up to the grid. |
| `free(d)` | `calendar_day(...).free` of ST-09 (counted events removed, tool-own events ignored, empty on a closed day), intersected with the work hours of `d`, and for `d = T` with `[ceil(N), +inf)` (A-4). With no agenda or a port error the calendar is the bare day (ST-09, ST-12: weekends closed). |
| `Drawn` | `{date, kind (Item or Daily), items: [item id], block: agenda::Block}`; the only block type, wrapping the port's `Block {key, title, start, end}` (`key` added by ST-15a PR 1, A-14). The key lives in `block.key` and nowhere else. |
| view | `{title, start, end}` of `Drawn.block` plus the status `busy`: the whole set a colleague sees. `block.key` is not in it. |
| public subject | a stored text per item, independent of the title (RG-ST14-5). |
| `writable` | `agenda = read`: the drawing was made against a calendar that was really read. |

## RG-ST14-1: What is drawn `@Invariant`
- Every day of `W` is drawn from `D(d)` only; `plan.blocks` draws the plan **as stored** (items' planned days): it never moves an item, never asks, never writes (ST-12, ST-13 own that).
- The drawing is independent of any event the tool wrote before (they are `own`, not counted in `free`): it is the **expected** plan, from scratch. What to do with existing own events is ST-15a (A-8).
- One agenda read for `W` through `read_days` (as `capacities`); `agenda` is `none`, `read` or the port error id.
- Deterministic: order by `(rank, id)`; nothing depends on the device, on insertion order or on the calendar's event order.

## RG-ST14-2: Free time `@Invariant`
- `free(d)` as in the glossary. Intervals are in epoch milliseconds, end excluded; work hours are built from the local date in the clock's zone (a 23 or 25 hour DST day keeps its 09:00 and 18:00; a work hour that does not exist that day is resolved by the zone's rule, as `day_bounds` does).
- The work hours are clipped to the day: a free interval outside them is not used. Meetings outside the work hours are not counted by this story's placement (they are outside `free`'s window) and still count in ST-09's capacity (A-3).
- Today: nothing before `ceil(N)` is free. `N` after the end of the work hours: `free(T)` is empty.

## RG-ST14-3: Placement `@Invariant`
For one day, with `F` = `free(d)` as an ordered list of intervals:
```
for e in L(d) in stack order:      place(e.duration, key(e))
if S(d) is not empty:              place(max(30, sum(duration of S(d))), key(daily))
place(m, key):  find the first interval [a,b) of F with ceil(a) + m <= b,
                start = ceil(a); block = [start, start + m);
                F := F minus block (the interval splits in two); none found: unplaced(no_slot)
```
- A block's length is **exactly** the duration (large item) or `max(30, sum)` (daily block): never shorter (AC-10.2), never longer (INV-42, INV-43). No cap on the daily block (RENVOI-5, A-6): a daily block too long for any slot is `no_slot` with all its small items.
- Large items are placed first, in stack order, each at the earliest start where it fits whole (first fit with consumption, the rule of `plan_week`, A-13); the daily block goes last.
- No block overlaps a counted event or another block (RG-10.3, INV-44): by construction, the blocks only use `F`.
- A closed day: `F` empty, every item `no_slot` (an item the pilot planned on a weekend by hand is reported, not drawn).
- An item with a day inside `W` but whose duration exceeds any slot (longer than the work hours included, RENVOI-1): `no_slot`, never split (A-5, A-7).
- Placement does not look at capacity: capacity was settled upstream (ST-12, ST-13). A day over capacity simply runs out of slots.

## RG-ST14-4: The visible set and the title `@Invariant`
- `view(b) = {title, start, end, status: "busy"}`, built by one function from a `Drawn`, copying those three fields and nothing else; no description, deadline, type, item title or item id exists as a field of `Drawn.block` (the type has no place for them), and `block.key`, the one non-visible field, is left out by `view()` (AC-11.2, INV-46: by the constructor, and tested on the real action output).
- `title(e)` for an item block: `"Focus — " + subject` when `e` has a valid public subject (RG-11.1, INV-45), else exactly `"Focus"` (RG-11.5, INV-49: never `"Focus — "` followed by the item's title, never a part of it).
- `title(daily)` is the constant `"Focus — small tasks"` (RG-11.4, INV-48): it does not depend on any small item, nor on any subject.
- Constants: `NEUTRAL = "Focus"`, `DAILY_TITLE = "Focus — small tasks"`, prefix `"Focus — "`. A subject cannot contain the em dash (RG-ST14-5), so a title is never ambiguous.
- `status` is `busy` for every block: the writer must send it explicitly (not left to the calendar's default).

## RG-ST14-5: The public subject `@Invariant`
- Stored as a field `public_subject` of the item's `plan/item/<id>` record, next to `planned_day` (`item::public_change`, `item::public_of`). Absent or empty text: no subject.
- Valid: 1 to 40 characters, each a letter or digit (`char::is_alphanumeric`), a space, or one of `- _ . , & / ( ) ' +`; no leading or trailing space. An allowlist, not a denylist: control, format (bidi, zero width), newline and em dash characters are all excluded (AC-3.2).
- `plan.edit` gains `public` (text) and `remove_public` (`yes`), excluding each other, like `planned` and `remove_planned`; an invalid subject is refused `public_invalid` (a refusal), nothing written. `plan.show` and `plan.list` output it as `public` when set.
- **Fail closed**: at draw time a stored subject is re-validated; an invalid one (merged from another device, written by another version) counts as absent, so the block is neutral. It is never replaced by the title (AC-3.3).
- The subject is the pilot's explicit act: it may equal or contain the item's title; this story does not police that (A-2 notes the guard that lives in ST-15b: the writer shows the titles it will write).

## RG-ST14-6: Block identity `@Invariant`
- `key(item block) = "<date>/<h>"` with `<h>` = the 16 lowercase hex digits of FNV-1a 64 over the item id's bytes; `key(daily) = "<date>/daily"`; `<date>` is `YYYY-MM-DD`. Deterministic, unique per day (`|blocks(e)| <= 1`, `|daily(d)| <= 1`: RG-10.7, AMB-22, same on every device). A hash collision between two items of one day (2^-64) makes ST-15a's `DuplicateKey` refuse the run: safe and visible.
- **The key is opaque by construction**: it carries nothing of the item (CONFLIT-11). ST-15b stores it as the marker and derives the calendar event id from it; both are fields a colleague who can read the event may see (S3-V decides the marker, nothing decides the event id), so a key holding the item id (`core::item_id` = `<8 hex>-<seed>-<n>`, the seed may name a source) would leak it. A hash applied later, in the adapter, would break the join: `own_blocks` would return the hash while the wanted key is the clear one. So the opacity is here, once.
- The key is internal: it is **not** in `view`. `plan.blocks` shows it on the pilot's side (`key`).
- ponytail: the hash is a private 5-line function in `draw.rs` (a second copy of `item_id`'s loop); a third copy calls for a shared helper in core (frozen contract, so a foundation amendment).

## RG-ST14-7: Action `plan.blocks` `@Invariant`
- Input `{from?, span?}` exactly as `plan.week` (`week_props`, same `week_window_invalid` refusal, checked before anything is read). Not mutating, except first-sight ranks like `plan.day` and `plan.week`.
- Answer (all keys sorted as in the other plan answers):
```
{ agenda, writable, from, to, hours: {start: "09:00", end: "18:00"}, undrawn,
  days: [ { date, closed,
            blocks:   [ { key, kind: "item"|"daily", minutes, subject: "public"|"none"|"daily",
                          view: { title, start, end, status },
                          items: [ { id, title, minutes } ] } ],
            unplaced: [ { key, kind, minutes, reason: "no_slot", items: [ {id, title, minutes} ] } ] } ],
  warnings }
```
- `start` and `end` are RFC 3339 with the zone's offset (`2026-01-12T09:30:00+01:00`); `warnings` = number of unplaced entries. `view` is the **only** place a colleague-visible value lives; `items`, `key`, `subject` are the pilot's side (AC-2.4). `subject` says how the title was made, so the pilot sees which blocks fall back to the neutral title.
- `writable` is `agenda = read`. On `none` or a port error id the blocks are drawn against a bare calendar (meetings unknown): a preview, and nothing may reconcile it into the calendar (RG-10.6, A-12). The check lives in the caller of ST-15a's `sync` (ST-15b's wiring, a condition of its story): `sync` takes a plain `Vec<Block>`, which cannot say how it was drawn.
- A day of `W` with no item has `blocks: []`; `days` has one entry per day of `W`.

## RG-ST14-8: Nothing else `@Invariant`
- No new action writes; this story adds no port method, no `Event` field, no `Agenda` change. It uses `Block.key`, added by ST-15a PR 1 (A-14); the rest is ST-15a/15b's (boundary table of `01_story.md`).
- Recurring blocks (ST-12) are neither drawn nor reserved (A-9): the work-hours slack and the capacity already net them out.

## Cases
| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Monday, no events, items 120 and 60 planned Monday | blocks 09:00-11:00 and 11:00-12:00, in stack order | 3 |
| 2 | meeting 10:00-11:00, item 120 | block 11:00-13:00 (does not fit before the meeting) | 2, 3 |
| 3 | meeting 10:00-11:00, items 45 then 30 | 09:00-09:45 for the first; the second at 11:00 (the 15 minutes left before the meeting are too short) | 3 |
| 4 | item exactly 30 | its own block of 30 | 3 |
| 5 | items 10, 10, 10 | one daily block of 30, title `Focus — small tasks` | 3, 4 |
| 6 | one small item of 10 | daily block of 30 | 3 |
| 7 | small items totalling 75 | daily block of 75 | 3 |
| 8 | small items of 29 and 29 (58) | daily block of 58; the large of 30 has its own block | 3 |
| 9 | no small item | no daily block | 3 |
| 10 | item with a valid subject `HR` | title `Focus — HR`, `subject: "public"` | 4, 5 |
| 11 | no subject, item title `negotiate the raise of Z` | title exactly `Focus`; the string `raise` and the item id in no field of `view` | 4 |
| 12 | stored subject `a\nb`, `x—y`, 41 characters, ` HR`, bidi override U+202E | all treated as absent: `Focus`, `subject: "none"` | 5 |
| 13 | subject `HR` then changed to `Admin` | only `view.title` changes; times, key, items equal | 5 |
| 14 | `plan.edit --public ""`, `--public "a\nb"`, both `--public` and `--remove-public` | refusals `public_invalid` / exclusion; nothing written | 5 |
| 15 | daily block with small items that have subjects | title is the constant, subjects absent | 4 |
| 16 | `view` of every block of a random plan | exactly the keys `title, start, end, status`, `status` `busy` | 4, 7 |
| 17 | all-day event, declined meeting, event marked free | not blocking; counted ones block | 2 |
| 18 | tentative and no-response meetings | block placement (as ST-09 counts them) | 2 |
| 19 | tool-own event in the calendar at 09:00 | ignored: the drawing is the same with and without it | 1 |
| 20 | closed day (Saturday, absence) with a hand-planned item | `blocks: []`, item in `unplaced` | 3 |
| 21 | item 600 min (longer than the work hours) | `unplaced` `no_slot`, never split | 3 |
| 22 | free time fragmented (meetings every 90 min), item 120 | `no_slot` although the free minutes suffice | 3 |
| 23 | today at 14:07, items planned today | blocks start at 14:15 or later | 2 |
| 24 | today at 18:30 | every item of today `no_slot` | 2 |
| 25 | today before 09:00 | work hours start at 09:00 | 2 |
| 26 | meeting 07:00-09:30 and work hours 09:00 | block starts 09:30 (grid-aligned) | 2, 3 |
| 27 | meeting ends 10:20 | next block starts 10:30 | 2, 3 |
| 28 | spring-forward and fall-back days | work hours stay 09:00 and 18:00 local; no block in a skipped hour; offsets right | 2 |
| 29 | item planned yesterday, undated item, item planned after `W` | not drawn; `undrawn` counts them | 1 |
| 30 | done or deleted item with a day | not drawn | 1 |
| 31 | question item (`plan-q-`) with a day | not drawn | 1 |
| 32 | same data, two insertion orders, same events in two orders | identical output | 1 |
| 33 | the plan twice | identical output (idempotent, no state) | 1 |
| 34 | two items, same day: keys `d/<h1>`, `d/<h2>` (`h` = FNV-1a 64 hex of the id: literal values pinned in the test); daily `d/daily` | unique, same on any device; the item id (and its seed) occurs in no key | 6 |
| 35 | agenda unreachable | bare calendar, `agenda` = port error id, `writable: false`, answer still given | 7 |
| 36 | no agenda wired | `agenda: "none"`, `writable: false` | 7 |
| 37 | `from` before today, `span` 0 or 15, `from` not a date | `week_window_invalid`, before any read | 7 |
| 38 | week with 3 days of items | `days` has one entry per day of `W`, empty days `blocks: []` | 7 |
| 39 | `plan.blocks` run, then the store compared | unchanged except first-sight ranks | 7 |
| 40 | recurring block 60 min declared | not drawn; capacity unchanged by this story | 8 |

## Properties (generated stacks, calendars, clocks)
- **P-1 (no overlap)**: blocks of a day are pairwise disjoint and disjoint from every counted event (INV-44).
- **P-2 (length)**: each item block is exactly its item's minutes; each daily block is `max(30, sum)`; no block under 30 (INV-42, 43).
- **P-3 (window)**: each block lies within the work hours of its day, on the grid, and starts at or after `ceil(N)` on today.
- **P-4 (privacy)**: for every block, `view` has exactly four keys; with no subject the title is `Focus` or the daily constant; with a subject it is `Focus — ` plus that subject; no item title, item id or key occurs in any `view` value, and no item id occurs in any `key` (INV-45 to 49, CONFLIT-11).
- **P-5 (identity)**: keys are unique in the answer; the multiset of `(key, start, end, title)` is the same for any permutation of the inputs (RG-10.7).
- **P-6 (completeness)**: every item of `D(d)` is in exactly one of `blocks` (alone or inside the daily block) or `unplaced`.

## Known consequences (not defects)
- Times shift when the plan upstream changes (a new top item moves everything after it) and, on today, with the clock (`ceil(N)`): from scratch each time. ST-15a's pinning of valid existing blocks (PR 3) is what keeps the calendar quiet (A-8); without it, reconciling this drawing would rewrite today's blocks at every grid step.
- An item that becomes `no_slot` has no wanted block, so ST-15a deletes the block it had: the drawing says what the plan wants, and nothing more.
- A drawing on an unread calendar can overlap real meetings; it says so (`writable: false`).
- A day over capacity or fragmented leaves items `no_slot`; nothing is moved or asked here.
- A meeting outside 09:00 to 18:00 still lowers capacity (ST-09) while the work hours ignore it: on a day with a 07:00 meeting capacity is a little conservative.
- The pilot can set a subject equal to a sensitive title; the story does not stop him (A-2).
- Colleagues also see times and lengths: the size of an item leaks through the block (AC-11.2 allows start and end).
