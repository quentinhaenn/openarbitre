# ST-156: Today, the daily arbiter

Chantier 6, epic E6-D. Audit 6.3 (UI half), Part III chantier 6 item 4 ("capacite nette vs base propre"); pilot UX notes: task add not scoped to the project, sync preview "Calendar already matches the plan" while a task has no slot, calendar event contrast. Needs chantier 5 (net and base capacity in `plan.day`, `plan.capacity.set` writing the base only): pending, see the epics file.

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| `- / +` overwrite the permanent capacity with the day's net remainder | confirmed | `Today.tsx:110,112` post `plan.capacity.set {minutes: stepCapacity(day.capacity, -1|1)}`, and `day.capacity` is the day's capacity after meetings (`day.ts:40-45`) |
| task add not scoped to the project in the sidebar entry | confirmed | the route carries the project (`route.ts:6,14`) but `Today.tsx:24` starts `project` at `''`, never from the route |
| sync preview hides unplaced tasks | confirmed | `calendarSync.ts` counts only operations; `plan.blocks` gives `unplaced` (`week.ts:9,30`) and the preview never reads them |
| blocks placed outside work hours (pro on work hours only, perso outside) | server side | `draw.rs`, chantier 5; no UI change |
| low calendar contrast | to measure | shares `contrastRatio` and `EVENT` colours with ST-154 T-4; this story applies them in `Today.tsx` and `Timeline.tsx` |

## Rules
**RG-156-1** `Day` gains `base?: number` (permanent capacity). With `base` the buttons act on it: `capacityInput(day, dir)` is `{minutes: stepCapacity(day.base, dir)}`; without `base` the controls are disabled with the reason `This server does not report the permanent capacity.` (`capacityControls`). `capacityWords(day)` is `<net> today of <base>` (`hm`).
**RG-156-2** `scopeOf(route)` is the route project or `''`; Today's project select starts there and `addInput` receives it.
**RG-156-3** `syncHeadline(sync, unplaced)`: no operation and no `no_slot` task gives `Calendar already matches the plan.`; N `no_slot` tasks give `No slot today for N task(s): move to tomorrow?` whatever the operations; `tomorrowIds(unplaced)` are the ids offered.
**INV-156-1** The `- / +` buttons never send a value derived from the net capacity.

## Acceptance criteria
AC-1 tests; AC-2 with base 480 and net 300, `+` sends 510 (manual, pilot).
