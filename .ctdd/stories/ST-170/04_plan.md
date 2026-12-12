# ST-170: plan

Red tests: `crates/web/ui/src/agenda.test.ts`.

## T-1 pure logic
New `agenda.ts` (AC-1, 2, 4, 5); `week.ts` `toBlocks` gains `environment` (default `employer`). Reuse `hm` (`model.ts`), `byEnvironment` (`calendarSync.ts`), `inScope` (`scope.ts`).

## T-2 screen
`screens/Agenda.tsx`: day (timeline from `plan.day.timeline`, capacity per environment via `plan.capacity.show/set {date, environment}`), week (`plan.week`), tasks (`plan.list`), blocks, sync drawer. Wire `App.tsx`.

## T-3 delete
`Today.tsx`, `Day.tsx`, `Week.tsx`, `Timeline.tsx`, `CalendarSync.tsx` once unimported; drop dead exports only if no test uses them.
