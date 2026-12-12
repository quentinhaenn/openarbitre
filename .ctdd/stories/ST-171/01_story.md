# ST-171: Review, PR list (chantier 6, light cycle)

Need: the Review view lists the pull requests of the global scope on the left; the pilot sees at once which wait, what state they are in and whether checks exist.

Acceptance criteria
- AC-1: the list follows the global scope (environment, project) from `src/scope.ts`.
- AC-2: state icon draft / open / merged / closed (no "queued"); "no checks" is distinct from "checks running".
- AC-3: the last known list shows at once, a background read refreshes it; a failed read keeps the old list, marked old.
- AC-4: decision counts (rejected, accepted, to review) are shown for the selected PR only.

Tasks: T-1 `review.ts` list logic (red tests in `review.test.ts`); T-2 `screens/Review.tsx` list side, replacing `screens/Prs.tsx` in `App.tsx`.
