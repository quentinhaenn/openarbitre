# Today: quick filters and drag to reorder (light cycle, follow-up of ST-46)

Closes a drift from wireframe frame 04 (`.ctdd/stories/ST-45/wireframe/`, items 3 and 4). Size S, zone Gen (`crates/web/**`, ST-35 `zones.toml`), no frozen contract, no authorization. Light cycle: `docs/decisions/light-cycle.md`.

## Need

The pilot narrows the day's list to what matters (mine, from agents, urgent or high) and drags a task to its place, or does the same from the keyboard on a handle. Without this the list can only be reordered one step at a time.

## Acceptance criteria

- **AC-1 Filters.** Four toggle buttons above the list, each with its count: All, Mine (creator is not `agents`), From agents (creator `agents`), Urgent or high (`urgent` flag or priority `high`). Client-side over the loaded `plan.list`; the overflow line and the push count stay on the whole day.
- **AC-2 Drag.** A row can be dragged onto another row; the drop calls `plan.move` with the stack position of the row it lands on (the call the buttons make). The dragged row and the target row are visibly marked.
- **AC-3 Keyboard.** Each row has a focusable handle: up and down arrows move the row; the result is announced ("X moved to row N of M"). The labelled up/down buttons stay (AC-4.2 of ST-45: no drag-only interaction).
- **AC-4 Filtered moves.** Under a filter, a move lands on the position of the visible neighbour, so hidden tasks do not swallow it.
- **AC-5 Tests.** Filter logic and move target are pure functions in `model.ts`, tested; each test fails when its code is broken.

## Tasks

| Task | Status |
|---|---|
| T-1 `filterItems`, `positionAt` (replaces `neighbourPosition`) and tests | done |
| T-2 Today screen: filter buttons, drag, handle, announcement | done |
| T-3 dist rebuilt, review | done |

## Decisions and trade-offs

- "Critical" is not a server priority (`high`, `normal`, `low`); the filter is labelled "Urgent or high" and uses the server's `urgent` flag (AC-3 of ST-46: nothing guessed).
- Handle keys move the row at once (no grab-then-drop mode of frame 04's "Space, arrows"): one server call per key, same as the buttons, no extra state. Add a grab mode if keyboard users ask for batching.
- Native HTML5 drag and drop on the row, no dependency. It does not work on touch screens; the handle keys and buttons remain (desktop only per the wireframe).
- The over-capacity line is hidden under a filter, since it only makes sense on the full list.

## Review (phase 8)

`reviewer` and `ponytail:ponytail-review` skills returned instructions only; applied by hand to the diff.

Reviewer: APPROVED. AC-1 to AC-5 covered; `node --test` 33 pass. Noted, not changed: an arrow at the first or last row does nothing and says nothing (the buttons are disabled there); drag has not been exercised in a browser here, only the pure logic and the build.

Ponytail: `neighbourPosition` became dead once buttons used `positionAt`: deleted with its test (folded into the new one). No other cut found. net: -6 lines taken.

Wrong case tried: dropping the `urgent` term of the "high" filter fails `quick filters split the list`; removing the `to === from` guard of `positionAt` fails `a move goes to the stack position`.
