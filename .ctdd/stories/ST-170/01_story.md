# ST-170: Agenda

Chantier 6, track U (UI only). Light cycle (size M, zone Gen, nothing of authorization). Spec: `.ctdd/cadre/refonte-6-epics.md`.

## Need
Today, Day, Week, Timeline and CalendarSync are five screens that ignore the environment; the capacity shows no base and no override.

## Acceptance criteria
- AC-1 Timeline 08:00 to 20:00 with a now line (`slot`, `nowTop`).
- AC-2 Capacity reads `<net>/<base>` and flags an override (`capacityText`); week days show load against the capacities in scope (`weekDayLoad`).
- AC-3 Recurring blocks carry and filter by `environment` (`toBlocks`, `blocksInScope`, `blockSetInput`).
- AC-4 The sync drawer groups `plan.blocks.preview` operations by environment, filtered by scope, and says an item without a slot (`syncView`); Apply stays behind Touch ID.
- AC-5 Task add and list follow the scope's project and environment (`projectsInScope`, `addDefaultProject`, `itemsInScope`).
- AC-6 `screens/Agenda.tsx` replaces Today, Day, Week, Timeline, CalendarSync (deleted).

## Tasks
T-1 `agenda.ts` and `week.ts` pure logic. T-2 `screens/Agenda.tsx` and wiring in `App.tsx`. T-3 delete the old screens.

## Out of scope
Per-environment load (items carry no environment in the engine).
