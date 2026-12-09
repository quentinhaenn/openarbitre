# ST-157: Gantt and terminal

Chantier 6, epic E6-D. Audit 6.4 (UI half), 5.5 (UI half), Part III chantier 6 item 4; pilot UX note "Gantt ugly: packed on about 7 days in a corner, milestone and story labels overlap, not full width". Needs chantier 5 (`arbitre.roadmap.forecast` per project and per repo; `terminal/<id>/out` as a long poll): pending, see the epics file.

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| foreign milestones in a project Gantt | confirmed | `gantt.ts:41` the axis reads every `f.milestones`; `:66` diamonds and `:77` table rows are built from all of them; only the epics are filtered by `scope` (`:46-49`) |
| Gantt packed in a corner | confirmed to measure | `Gantt.tsx:9` fixed `COL = 22`, SVG width `x(g.days)+8` (`:31`): a short plan is narrow whatever the container |
| terminal polls every 80 ms | confirmed | `TerminalDock.tsx:14` `POLL_MS = 80`, `:93` sleeps after every reply, long or not |
| zombies, `WouldBlock` truncation, worker saturation | server side | chantier 5 (`terminal.rs`, `tiny_http` pool); the UI half is the loop below |
| `xtermCsp` style leak | see ST-151 T-4 | this story removes the xterm style element on dispose if xterm does not |

## Rules
**RG-157-1** `buildGantt(..., scope)` keeps only the milestones named by the in-scope declared epics (`GEpic.milestone`); the axis (`from`, `days`), diamonds, `noTarget` and the table use that set only. No scope keeps all.
**RG-157-2** `scaleFor(width, days, gutter)` is `clamp(floor((width - gutter - 8) / days), 14, 48)` px per day; the SVG is at least the container width; labels of bars and diamonds sit outside the shape (right of a bar, above a diamond) and are shortened with an ellipsis at `maxChars(span, col)`.
**RG-157-3** `pollDelay(errors)`: 0 after a reply (the server holds the request), then 250, 500, 1000, 2000 ms for 1, 2, 3, 4 or more consecutive failures. `outInput(from, waitMs)` is the `terminal/<id>/out` body.
**INV-157-1** The loop never sleeps after a successful reply, and never runs two requests for one terminal at once.

## Acceptance criteria
AC-1 tests; AC-2 a one-month plan fills the card width, labels readable (manual, ST-159 journey); AC-3 an idle terminal makes one request per server hold, not 12 per second.
