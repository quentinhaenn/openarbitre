# ST-185 plan

Red tests first (commit `ST-185: sheet, skeleton, red tests`), then a fresh coder makes them green without touching a test. All paths under `crates/web/ui/src`.

- T-1 `counters.ts` (skeleton in place): implement. Reuse `reviewRows` (`review.ts`), `inScopeRows` (`inbox.ts`), `sessionsInScope` (`projects.ts`), `shownOf` (`model.ts`).
- T-2 `App.tsx` (badges, Projects list), `screens/Cockpit.tsx` (KPI, sessions card), `screens/Project.tsx` (title), `screens/Sessions.tsx` (header), `screens/Inbox.tsx` (kept read); `store.tsx` gets `useReviewCounts` and `useLastRead`.
- T-3 Remove `prsWaiting` (`prs.ts`), `prKpis` (`cockpit.ts`), `waitingCount` (`inbox.ts`), `runningLine` (`model.ts`).
