# ST-182 plan

Red tests first (commit `ST-182: sheet, skeleton, red tests`), then a fresh coder makes them green without touching a test.

- T-1 `src/snapshot.ts` (pure, no React): `toMeta`, `moved`, `shouldRefresh`, `snapshotLabel`, input builders, `createSnapshot` (load, poll, open, refresh). Reuse `toPrList`, `nextList`, `outcomeLine`.
- T-2 `src/store.tsx`: one provider holding a `createSnapshot` per environment with a login (re-load on `gen`/`conn`, poll every `POLL_MS` while visible); `usePrLists` reads it.
- T-3 `src/screens/Review.tsx`: drop its read and 60 s timer; open on mount, refresh button, age labels. `src/review.ts`: drop `cache`, `remember`, `recall`.
