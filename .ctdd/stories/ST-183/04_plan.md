# ST-183 plan

Red tests first (commit `ST-183: sheet, skeleton, red tests`), then a fresh coder makes them green without touching a test.

- T-1 `src/prs.ts` `toPrList`: read `group`, `impact`, `difficulty`, `decisions` (optional; absent or unknown value: left out).
- T-2 `src/review.ts`: `sortRows`, `groupRows`, `scoreWords` (skeleton in place). Reuse `locatorParts`.
- T-3 `src/screens/Review.tsx`: sort menu (`<select>` over `SORT_MODES`), headings, score on rows. One `<ul>` for all sections, so an open row keeps its state when it moves.
