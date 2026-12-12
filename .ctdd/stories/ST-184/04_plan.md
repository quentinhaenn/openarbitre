# ST-184 plan

Red tests first (commit `ST-184: sheet, skeleton, red tests`), then a fresh coder makes them green without touching a test.

- T-1 `crates/cli/src/wiring/calendar_snapshot.rs`: `force` input (enum `yes`), read as the string.
- T-2 `ui/src/snapshot.ts`: `toCalendarMeta`, `calendarRefreshInput`, `calendarProblem`, `createCalendar` (load, open, refresh). Reuse `toMeta`, `shouldRefresh`.
- T-3 `ui/src/week.ts` `agendaNote` words `empty`; `ui/src/cockpit.ts` `slotsEmpty`.
- T-4 `ui/src/store.tsx`: one calendar provider (load on `gen`/`conn` and every `POLL_MS` while visible, `reload` after a write), `useCalendar()` opens on mount; `screens/Agenda.tsx` (button, age, problem), `screens/Cockpit.tsx`, `screens/Project.tsx` call it.
