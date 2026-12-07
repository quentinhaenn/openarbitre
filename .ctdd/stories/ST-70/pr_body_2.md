# Session states as the wireframe lists them: the Sessions screen (2/2, interface first)

Story ST-70, tasks T-5 and T-6 (plan, PR 2). `crates/web/ui` and `crates/web/dist` only, plus the story files.

## What changes
- The Sessions panel reads the word of each session from `shown` (frame 03a): Working, Waiting for your permission, Waiting for your answer, Silent, Idle, Finished, plus Not found and Unknown (A-4).
- Five filters with counts: All, Waiting for you, Working, Silent, Idle or finished.
- A silent row says "No sign of activity for N min" (floored minutes; wording deviation of A-1).
- A row without `shown` takes the word of its `state`, so this PR works against today's server. Until the server PR lands, the Waiting-for-answer and Silent counts stay at what `state` can say: Silent reads 0.
- The orchestrator line and card keep the server words (A-5).

## Trade-offs and where to look
- Pure functions in `crates/web/ui/src/model.ts` (`SHOWN`, `shownOf`, `SESSION_FILTERS`, `inFilter`, `silentLine`), tested in `model.test.ts` with `node --test`. No new module: they sit next to `Session` and `STATE`.
- The row badge stays neutral, only the dot is coloured by state.
- `Project.tsx` is untouched: its list is the shared `SessionRow`.

## Checks
`npm test` (88 pass), `npm ci && npm run build`, `crates/web/dist` committed. `scripts/ci.sh` not run locally.

Wrong cases tried (10, each fails a named test): `waiting_answer` out of Waiting; Silent filter holding working; Idle or finished without unknown; fallbacks inactive and stopped changed; `state` before `shown`; unknown word kept; minutes rounded; silent line on a non-silent row; `silent_secs` not read. See `07_review.md`.

No visual check: no server returns `shown` yet.
