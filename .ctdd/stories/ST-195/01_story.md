# ST-195 — Hand a "To refine" note to an agent (light cycle)

Light cycle (size S, zone Gen: `crates/web/ui/**` only; no frozen-contract, authorization, presence or executor file touched: the hand-off reuses `agents.story.draft` and its existing disabled reasons).

## Origin

Pilot friction: "To a story" moves a note to "To refine", and there the row no longer offers "Hand to an agent". Component interaction pass (2026-12-13).

## Need

The pilot triages a note `story` first and decides later to have an agent draft it. Today only "To triage" rows carry the hand-off (`Inbox.tsx`, `Row` gets `hand` for `fresh` only), so a note in "To refine" cannot be handed without going back.

## Acceptance criteria

- AC-1 `handOffered(f)` is true for a `new` row, and for a `story` row with no link (`ref`); false for a `story` row that has a link (it already became a story or a PR), and for `backlog`, `drop` and `done` rows.
- AC-2 A "To refine" row offers "Hand to an agent" exactly when `handOffered` holds, in its "More actions" menu, with the same box (`HandBox`, `agents.story.draft`) and the same disabled reasons (`handWhy`) as a "To triage" row.
- AC-3 "To triage" rows keep their hand-off (unchanged); "Backlog and dropped" and "Done" rows offer none.

## Tasks

- T-1 `src/inbox.ts`: `handOffered(f: Friction): boolean` (AC-1). Tests first in `inbox.test.ts`.
- T-2 `src/screens/Inbox.tsx`: `Row` shows the hand-off from `handOffered(f)` instead of `triage && hand`; the "To refine" rows get `hand={{ why: handWhy, open: () => setHanding(f) }}` (AC-2, AC-3).

## Out of scope

- A "already handed" mark: no friction field names the story-writer session that took it (sessions carry a role, not a friction id), and handing triages the note `story` with no `ref`, so a handed note is indistinguishable from one moved by "To a story". Handing twice stays possible until a link exists; a `ref` (set by Refine) hides the action.
- Any server change.
