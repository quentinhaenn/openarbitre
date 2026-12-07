# Arbitrations for Quentin: ST-15a

Defaults below are taken and the work continues; a different answer is cheap to apply unless said otherwise. **Needs your eye: A-2, A-4, A-5** (they decide what the pilot sees when he edits the calendar by hand). A-1 is settled with the parallel ST-14 session. **New: A-10 (pins, changes the size), A-11, A-12.**

## A-1: Interface with ST-14 (settled with the ST-14 folder, its A-14 and A-15)
- **Settled**: ST-14 hands over, for a window `[from, to)`, a `Vec<Block>` (the port's type, with a `key` field added by this story's PR 1, which merges first; ST-14 PR 1 follows):
  - `key`: unique per block, stable across runs and devices, **opaque** (`<date>/<hex FNV-1a 64 of the item id>`; `<date>/daily` for the daily block): the clear item id can embed a seed, and the key becomes the marker and the event id (CONFLIT-11);
  - `title`: the final visible title (privacy already applied, RG-11.*); this rule never composes or inspects a title;
  - `start`/`end`: epoch ms, whole minutes, `end` excluded, inside the window;
  - times of day and meeting avoidance (RG-10.3) already decided; this rule only converges.
- **If ST-14 produces something else**: non-unique keys, non-minute spans or spans outside the window make `reconcile` return `Err` with nothing written (safe and visible).
- **Default**: as settled. Reversible until PR 1 merges.

## A-2: What is a block "moved by hand", and what does the rule do with it? (the ST-16 boundary)
- **Question**: the plan may move a block (new meeting, day changed) and the pilot may move it. From the calendar alone the rule cannot tell which of the two moved it.
- **Options**:
  - (a) always restore the wanted span: simple, but the pilot's drag is undone every morning and contradicts ST-16 case 2 ("same day, other hour: stack unchanged");
  - (b) keep any block that is on the wanted day, whatever its time or length: simple, but a block the plan wants to re-slot or shrink (the daily block 40 to 30 minutes) never moves;
  - (c) the marker keeps the span the tool last wrote (`written`): equal means the tool may move it, different means someone moved it and the place is theirs.
- **Default**: (c). It costs one field in the marker (a private extended property on Google, ST-15b) and nothing in the store. Consequence: a touched block is never moved or resized by the plan again (title still follows, A-4); ST-16 can re-arm it by an operation that rewrites `written` (not built here, `ponytail:` in the code).
- **Boundary** (RG-ST15-7): this rule never edits the stack. ST-16 reads a block on another day as the new planned day *before* the wanted list is drawn, so wanted and calendar agree and this rule finds nothing to do; "out of capacity", "late" and the overflow question are ST-16's.
- **Recommendation**: (c). Fallback to (b) is a smaller marker (no `written`) and a loss of plan-side resizing.

## A-3: Wire the rule into `plan.recompute` now?
- **Question**: the v3 sheet says "wired into the recompute"; the plan row says "pure rule, on the simulator".
- **Options**: (a) library function and tests only; ST-15b wires it to the Google adapter; (b) wire it now to the simulator-backed agenda used by the conformance tests.
- **Default**: (a). Production has one real agenda, read-only (ST-10), and ST-14's output is not wired: a wired loop would only produce `Refused`. A catalogue action would also be a frozen-contract surface for nothing yet.
- **Recommendation**: (a).

## A-4: A block's title edited by hand
- **Question**: the pilot renames a block of the tool in his calendar.
- **Options**: (a) the plan's title always wins, restored on the next run; (b) a hand-edited title is kept like a hand-moved span.
- **Default**: (a). What a colleague sees is the plan's privacy decision (RG-11.1 to 11.3); (b) would let a stale or sensitive title survive. Cost: the pilot's rename is lost; if he wants a custom title it must come from the stack (ST-14's public subject).
- **Recommendation**: (a).

## A-5: A block deleted by hand
- **Question**: the pilot deletes a block (RENVOI-3).
- **Options**: (a) the rule recreates it (the plan still wants it); (b) the rule leaves it deleted (needs a stored tombstone per key); (c) ST-16 decides by filtering the key out of the wanted list.
- **Default**: (a) in this story, which is compatible with (c): ST-16 can filter upstream without any change here. (b) is a store record and a lifetime question for that record; not before there is a use.
- **Recommendation**: (a) now, (c) when ST-16 is specified; decide with ST-16's own arbitration.

## A-6: How the port grows
- **Options**: (a) `own_blocks` and `update` join `Agenda`, `Block` gains `key`; (b) a second trait for writing agendas; (c) `Event` gains the marker fields.
- **Default**: (a). Every implementor already carries the whole trait and answers `Refused` for writes; (b) is a trait with one real implementation; (c) widens `Event`, which ST-10's `CalEvent` mirrors field for field.
- **Recommendation**: (a).

## A-7: PR split
- **Default**: two PRs, port and simulator first (it edits a port shared with every implementor and must merge fast), then the rule and the loop. A single PR would mix a compile-breaking port change with the rule's review.

## A-8: Two devices: refuse an existing key at `create`
- **Question**: PROP-16 asks for at most one block per key with two devices.
- **Options**: (a) `create` refuses a key that already exists (Google: a client-chosen event id gives a 409), plus removal of extra copies on the next pass; (b) only the next-pass cleanup, with a short window of duplicates.
- **Default**: (a), set as a port contract and in the simulator now; ST-15b builds the Google side (event id derived from the key) and must confirm Google behaves so (real check in ST-15b).
- **Recommendation**: (a). If ST-15b finds Google cannot do it, the contract falls back to (b) and the specs' cases 30 and 31 relax to "converges after one more pass".

## A-10: Who owns the pins (changes the size) **needs your eye**
- **Question**: ST-14 draws from scratch and ignores the tool's own events, and says ST-15a adds pins; this story's first draft did not. Without pins, today's blocks are rewritten at every grid step of the clock and at every upstream change, and a wanted block can overlap a hand-placed one.
- **Options**: (a) ST-15a PR 3 adds `pins` to `draw_days` (RG-ST15-8); (b) leave it to ST-15b (Gen zone, Google write: the wrong place for pure logic); (c) no pins: accept a calendar rewritten at each recompute, with a debounce somewhere.
- **Default**: (a). Cost: this story grows from about 2.5 h to about 3.5 h, a PR 3 after ST-14 PR 1; the pair together about 1 h over the plan's rows 7 and 8.
- **Recommendation**: (a).
- **Decision (Quentin, 2026-12-07):** yes, pins as a third PR.

## A-11: With pins, is the `written` stamp still worth it? (reopens A-2's cost)
- **Question**: pins already keep a hand-moved block where it is when it still fits; the stamp then only matters for a hand *resize* and for a block the pilot put on a meeting, and it costs a two-field marker (a Google private property, unverified until ST-15b), `Option<written>`, the touched rule and cases 8 to 10, 12, 17.
- **Options**: (a) keep A-2 (c) as arbitrated; (b) drop the stamp: any span that differs from the wanted one is patched, a drag survives through the pin, a resize or a drop onto a meeting is put back; (c) as (b) plus an explicit "keep" gesture later.
- **Default**: (a): already arbitrated, and AC-4.1 promises that a resize stays. (b) is the smaller code and the smaller marker.
- **Recommendation**: (a) until ST-15b shows whether Google stores the stamp cheaply; if it does not, (b) with ST-16's say on resize.
- **Decision (Quentin, 2026-12-07):** the hand-resize stamp (`written`) kept.

## A-12: A block of the tool that gained an attendee
- **Question**: the pilot invites someone to a Focus block; the marker stays; the item is done; `Delete` would cancel an event with a guest.
- **Options**: (a) such an event is not an own block (RG-ST15-2): the rule never touches it; (b) it stays own and the delete goes out.
- **Default**: (a). **Recommendation**: (a). The Google adapter reads the attendee list in ST-15b; the simulator has a flag.

## A-9: Window edge
- **Default**: the caller reads and plans the same whole-day window (never cut by the clock: a block earlier today is inside it); wanted blocks must be inside it (`OutsideWindow` otherwise) and own blocks that are not inside are ignored (never deleted for being out of view). A block the pilot drags beyond the window is seen again when the window reaches it (RG-ST15-6, ceiling).
