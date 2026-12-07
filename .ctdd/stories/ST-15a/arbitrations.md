# Arbitrations for Quentin: ST-15a

Defaults below are taken and the work continues; a different answer is cheap to apply unless said otherwise. **Needs your eye: A-2, A-4, A-5** (they decide what the pilot sees when he edits the calendar by hand). A-1 is an assumption on the parallel ST-14 session.

## A-1: Interface expected from ST-14 (assumption)
- **Assumed**: ST-14 hands over, for a window `[from, to)`, a `Vec<Block>` (the port's type, now with a `key`):
  - `key`: unique per block, stable across runs and devices (item id; `daily/<date>` for the daily block), opaque to this story;
  - `title`: the final visible title (privacy already applied, RG-11.*); this rule never composes or inspects a title;
  - `start`/`end`: epoch ms, whole minutes, `end` excluded, inside the window;
  - times of day and meeting avoidance (RG-10.3) already decided; this rule only converges.
- **If ST-14 differs**: another type is one conversion in the caller; non-unique keys, non-minute spans or spans outside the window make `reconcile` return `Err` with nothing written (safe and visible). Reconcile when both are on `main`.
- **Default**: as assumed.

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

## A-9: Window edge
- **Default**: the caller reads and plans the same whole-day window; wanted blocks must be inside it (`OutsideWindow` otherwise) and own blocks that are not inside are ignored (never deleted for being out of view). A block the pilot drags beyond the window is seen again when the window reaches it (RG-ST15-6, ceiling).
