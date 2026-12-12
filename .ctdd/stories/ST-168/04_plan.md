# ST-168: plan

One PR, light cycle. Red tests by the owner (commit `ST-168: red tests`), one fresh coder, `git diff --name-only` guard. Checks: `cd crates/web/ui && npm test && npm run build`.

## T-1 pure logic
Files: `route.ts` (PAGES, legacy aliases, default `cockpit`), `scope.ts`, `cockpit.ts`, `usage.ts` (`mode`), `prs.ts` (`reviewRequested`), `day.ts` (`requestLink` pages).
Red tests: `route.test.ts` (pages list, old hashes, default); `scope.test.ts` (4); `cockpit.test.ts` (queue x4, PR counts x3, capacity read/step, date, next slots); `usage.test.ts` (mode); `prs.test.ts` via cockpit (`reviewRequested`).

## T-2 wiring
`App.tsx` sidebar + top bar filter and quota; `screens/Cockpit.tsx` thin on `store.tsx`; rename every `page:` use to the new pages; delete `screens/Overview.tsx`.
Wrong case to try: queue ignores the project filter; `queue` tests fail.
