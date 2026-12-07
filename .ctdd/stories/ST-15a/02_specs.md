# Functional specifications: ST-15a, Block reconciliation

Sources: `01_story.md`, SPEC-US-10 (RG-10.4 to 10.7), SPEC-US-12 (RG-12.1, RENVOI-3), PROP-10, 14, 15, 16, `crates/plan/src/agenda.rs` at `ba02ff2` (port, `SimAgenda`), `crates/cli/src/wiring/calendar.rs`, `crates/calendar/src/events.rs` (own marker). Written in English.

## Glossary
| Term | Definition |
|---|---|
| wanted block | the port's `Block { key, title, start, end }` (`key` added by PR 1), produced by ST-14's `Drawn.block`; `key` is ST-14's opaque id (`<date>/<hex>` per item, `<date>/daily` for the daily block), never a clear item id; `start`/`end` epoch ms, `end` excluded. |
| window | `[from, to)`, epoch ms: what the caller read and planned. |
| own block | `OwnBlock { id, key, title, start, end, written }`: an event of the tool as the port reads it. `id` is the calendar's event id; `key` the wanted key it was written for; `written` the `(start, end)` the tool last wrote, `None` when the marker does not give it. |
| touched | an own block whose `(start, end)` differs from `written`, or whose `written` is `None`: someone changed its place after the tool wrote it. |
| foreign event | any event that is not an own block: meetings, personal events, an event flagged `own` whose marker has no well-formed key, an event of the tool that has since gained an attendee. Never an input of the rule. |
| operation | `Create(Block)`, `Update { id, title: Option, span: Option<(start, end)> }`, `Delete { id }`. |

## RG-ST15-1: Inputs are checked first `@Invariant`
`reconcile(window, wanted, own)` returns `Err` and no operation when, checked in this order on the keys in sorted order, the first offending key is:
1. `BadSpan`: `end <= start`, or `start` or `end` not a whole minute (`% 60_000 != 0`; Google stores seconds, a whole minute round-trips exactly);
2. `DuplicateKey`: two wanted blocks with the same key;
3. `OutsideWindow`: `start < from` or `end > to`.
The error names the key, never the title.

## RG-ST15-2: Ownership (PROP-14, blocking) `@Property`
- The rule receives own blocks only; foreign events do not reach it (the port's `own_blocks` returns only events with a well-formed marker key: non-empty, of the shape `<YYYY-MM-DD>/<token>`, and with no attendee other than the pilot, so that a delete never sends a cancellation to someone; `Event` has no attendee field today, so the Google adapter reads it in ST-15b and the simulator models it with a flag; A-12).
- Every `Update` and `Delete` carries an `id` of a given own block: `ids(ops) ⊆ ids(own)`.
- An own block whose span is not inside the window is left alone: no operation (it is not in this run's picture).
- Defense in depth: the simulator's `update` and `delete` refuse a foreign id (`Refused`); the Google adapter will do the same (ST-15b).

## RG-ST15-3: Convergence per key (RG-10.1, 10.2, 10.4) `@Property`
For each key `k`, with `E` the own blocks of key `k` inside the window and `w` the wanted block of `k` if any:
- no `w`: `Delete` every block of `E` (item done or deleted, RG-6.5, 10.4; a touched block too).
- `w`, `E` empty: `Create(w)`.
- `w`, `E` non-empty: keep one **survivor**: touched blocks first, then the smallest `id` (byte order); `Delete` the others (extra copies, AMB-22). On the survivor `s`:
  - `title` differs from `w.title`: patch the title (always, touched or not);
  - `s` not touched and `(s.start, s.end) != (w.start, w.end)`: patch the span (a day change or a resize decided by the plan, e.g. the daily block 40 to 30 minutes);
  - `s` touched: its span is never patched (AC-4.1).
  - Title and span patches of one survivor are one `Update`.
- Patching a span re-arms `written` (the port writes `written = (start, end)` with it); patching only the title does not, so a touched block stays touched.

## RG-ST15-4: Minimality `@Property`
- No operation for a key already as wanted.
- At most one operation per own block and at most one `Create` per wanted key; a key never gets a `Create` and a `Delete` in the same run.
- `|ops| <= |wanted| + |own|`.

## RG-ST15-5: Idempotence and determinism `@Property`
- After the operations are applied to a calendar (simulator), a second `reconcile` over the re-read calendar returns no operation, including the touched cases and the extra-copy case.
- The result does not depend on the order of `wanted` or of `own`. Order of the result: all `Delete`, then `Update`, then `Create`, each by `(key, id)`.

## RG-ST15-6: Apply, failure and resume (RG-10.6, PROP-15) `@Property`
`apply(agenda, ops)` runs the operations in order and returns `Applied { done, skipped, stopped }`:
- `Unreachable` or `CredentialsUnavailable` on an operation: **stop**, the rest is not tried; the error is in `stopped`.
- `Refused` on an operation: skip it (event gone since the read, create of a key that exists) and go on; it is listed in `skipped`.
- Nothing is written to the store; the stack is unchanged whatever happens (the rule has no handle on it).
- A later run (`read` then `reconcile` then `apply`) completes the work from the re-read calendar: a create that succeeded before the failure is seen and not repeated.
- Port contract added here: `create` of a block whose key already exists among the own blocks is `Refused`, as Google refuses a client-chosen event id that exists (ST-15b). Two devices applying from the same plan then cannot both create.
- Same reason, `create` of a block whose key is not well-formed (`<YYYY-MM-DD>/<token>`) is `Refused`: `own_blocks` would never return it, so every run would create it again (case 34).
- `sync` precondition (caller's duty, ST-15b's wiring): `wanted` was drawn against a calendar that was really read (ST-14 `writable`), and the window is whole local days, never cut by the clock. A wanted list drawn on a bare calendar would move or delete real blocks.
- Known ceiling: a block of key `k` that the pilot moved **outside the read window** is not seen, so `create` of `k` is `Refused` on each run and `k` shows in `skipped` until the window reaches it (then it is seen, touched, kept). Nothing is duplicated; ST-16 decides what such a move means.

## RG-ST15-7: Boundary with ST-16 (hand-moved block) `@Invariant`
This rule converges the calendar to the wanted list it is given and respects the place of a touched block. It does not know *why* a block is touched and never edits the stack. ST-16 (RG-12.1 to 12.5) owns:
- reading a block moved to another day as a new planned day, **before** the wanted list is computed, so that the wanted day equals the block's day and this rule finds nothing to do;
- the "out of capacity", "late" and overflow-question consequences;
- what a block **deleted by hand** means. This rule sees an absent block and recreates it (convergent default, RENVOI-3 left to ST-16). ST-16 may filter that key out of the wanted list; the rule needs no change.
Order of a recompute, for ST-16 and ST-15b: read own blocks, ST-16 absorbs moves into the stack, ST-14 draws the wanted list, `reconcile`, `apply`.

## RG-ST15-8: Pins (ST-14 A-8) `@Property`
`draw_days` gains `pins: &[(key, start)]`, built by the caller from `own_blocks` of the window (touched or not).
- For each day, before the normal placement, the blocks to draw whose key has a pin are tried at their pinned start: the block `[start, start + m)` (`m` the length the plan gives: item minutes, or `max(30, sum)` for the daily block) is **valid** when it lies inside the day's free time **before the "now" cut** (work hours and counted events only) and is disjoint from the pins already placed (stack order). A valid pin is placed there and consumed from the free time; an invalid pin is dropped and its block is placed by ST-14's rule. The remaining blocks are placed by ST-14's rule on what is left, with the "now" cut.
- A pinned block keeps its place even when it lies before now: the plan does not re-slot work the calendar already holds (RG-12.1: the calendar is the truth for "when").
- `pins = []` gives exactly ST-14's output (ST-14 case 19 is the guard). A pin whose key is not drawn is ignored (the rule then deletes the block, RG-ST15-3).
- Result, with RG-ST15-3: a valid block costs no write; a daily block that shrinks keeps its start and gets an `Update{span}`; a block put on a new meeting is re-placed and moved (an untouched one) or left where the pilot put it (a touched one, A-2).

## Case matrix

| # | Case | Input | Expected |
|---|---|---|---|
| 1 | Empty calendar, one wanted | w(k1, 10:00-12:00) | `[Create(w)]` |
| 2 | Already as wanted | own(k1, 10:00-12:00, written same), w same | `[]` |
| 3 | Run twice | case 1 then applied | second run `[]` |
| 4 | Item done | own(k1), no wanted | `[Delete(id1)]` |
| 5 | Item done, block touched | own(k1) written 10-12, now 15-17, no wanted | `[Delete]` |
| 6 | Daily block shrinks 40 to 30 | own(d1, 40 min untouched), w(d1, 30 min) | `[Update{span}]` |
| 7 | Day changed by the plan | own(k1, Wed, untouched), w(k1, Thu) | `[Update{span: Thu}]` |
| 8 | Moved by hand (other hour) | own(k1, written 10-12, now 15-17), w(k1, 10-12) | `[]` |
| 9 | Moved by hand to another day | own(k1, written Wed, now Thu), w(k1, Wed) | `[]` (ST-16 will have set the wanted day to Thu) |
| 10 | Resized by hand | own(k1, written 10-12, now 10-11), w(k1, 10-12) | `[]` |
| 11 | Title edited by hand | own(k1, title "Meeting with X", untouched span), w(k1, "Focus") | `[Update{title}]` |
| 12 | Title edited and moved by hand | as 11 and span touched | `[Update{title}]`, span untouched, still touched next run |
| 13 | Public subject changed | own(k1, "Focus - HR"), w(k1, "Focus - Admin") | `[Update{title}]` |
| 14 | Deleted by hand | wanted k1, calendar has no block | `[Create]` (RG-ST15-7) |
| 15 | Extra copy, both untouched | own(k1,"a"), own(k1,"b") | `[Delete("b")]` |
| 16 | Extra copy, one touched | own(k1,"a" untouched), own(k1,"b" touched) | `[Delete("a")]` |
| 17 | Marker without `written` | own(k1, written None), span differs from w | `[]` (treated touched) |
| 18 | Foreign events only | meetings, personal events | `[]`, no id of theirs anywhere |
| 19 | Mixed origins | meetings, 2 own blocks, 1 wanted | ops only on the own ids |
| 20 | Own-flagged event with no key, or a malformed key | event `own` but marker lacks key or holds `x` | not an own block: never an operation (port filter) |
| 21 | Own block outside the window | own(k9) starts after `to`, no wanted | `[]` |
| 22 | Wanted end before start | w(end <= start) | `Err(BadSpan(k))`, no operation |
| 23 | Span not a whole minute | w(start % 60_000 != 0) | `Err(BadSpan(k))` |
| 24 | Duplicate wanted key | two w(k1) | `Err(DuplicateKey(k1))` |
| 25 | Wanted outside the window | w ends after `to` | `Err(OutsideWindow(k))` |
| 26 | Order of inputs | wanted and own shuffled | same operations, same order |
| 27 | Outage mid-run | 3 creates, `Unreachable` after the 1st | `stopped = Unreachable`, 1 done; rerun makes 2 creates, calendar has 3 blocks, 1 per key |
| 28 | Create succeeded, answer lost | simulate: block exists, run again | `[]` (seen on re-read) |
| 29 | Event gone since the read | update of an id the calendar no longer has | `skipped`, run goes on |
| 30 | Two devices, same plan | A and B read the empty calendar, both apply | one block per key (B's creates `Refused`) |
| 31 | Two devices, extra copies exist | calendar has copies of k1 from before | both devices delete the same copies, the second `Delete` is `Refused` and skipped |
| 32 | Simulator refuses foreign id | `update` or `delete` of a meeting | `Refused`, calendar unchanged |
| 33 | Create of an existing key | `create` with the key of an own block | `Refused` |
| 34 | Create with `end <= start` | existing ST-09 rule | `Refused` (unchanged) |
| 35 | Moved out of the window by hand | own(k1) now past `to`, w(k1) in window | `[Create]` proposed, `Refused` at apply, `skipped` (ceiling in RG-ST15-6) |
| 36 | Own block that gained an attendee | event with marker key and an attendee, no wanted | not an own block: no `Delete` (port filter, simulator flag) |
| 37 | Pin valid | 2 items, a new item above them, pins = the 2 blocks | the 2 keep their starts, the new one goes around them; `reconcile` = `[Create(new)]` only |
| 38 | Pin invalid | a meeting now covers the pinned span | the block is re-placed by the normal rule; untouched: `Update{span}` |
| 39 | Pin of a touched block | hand-placed at 15:00, free | drawn at 15:00, no overlap with the others, `reconcile` = `[]` |
| 40 | Today, clock advanced | blocks written at 14:15; draw again at 14:40 with the pins | same blocks (pin is checked before the now cut), `reconcile` = `[]` |
| 41 | Daily block shrinks, pinned | pin(d1, 10:00), 40 to 30 min | wanted 10:00-10:30, `[Update{span}]` |
| 42 | Empty pins | any input | output equals ST-14's (guard: ST-14 case 19) |
| 43 | Pin with no drawn key | pin(k9), no item k9 | ignored; `[Delete]` of k9's block by RG-ST15-3 |

## Properties (T-3, deterministic generator, no new dependency)
Over several hundred seeded random calendars (mixed origins, touched and untouched own blocks, extra copies) and random wanted lists:
- **P-1 ownership**: `ids(ops) ⊆ ids(own)`; after applying, every foreign event is identical.
- **P-2 idempotence**: apply then `reconcile` again gives `[]`.
- **P-3 convergence**: after apply, for each wanted key exactly one own block exists with the wanted title; untouched survivors have the wanted span; touched ones keep theirs; no own block in the window has an unwanted key.
- **P-4 minimality**: `|ops|` equals the number of keys not already as wanted plus extra copies plus unwanted blocks (computed independently in the test from the definition, not by calling the rule).
- **P-5 determinism**: shuffling inputs does not change the result.
- **P-6 failure**: failing at each possible position then rerunning ends in the same calendar as an uninterrupted run, with no duplicate.
- **P-7 stability (T-4)**: for random stacks, calendars and a clock moving forward: draw with the pins read from the calendar, `reconcile`, `apply`, then advance the clock and do it again: the second `reconcile` is `[]` unless the stack or a meeting changed; no wanted block overlaps another wanted block or a counted event.

## Not specified here
Times of day inside a day, the daily block's content, overlap avoidance with meetings (RG-10.3: ST-14 places, this rule only converges), the marker format on Google (ST-15b), attendees, reminders.
