# Story: Correct durations, the tool learns (ST-08, issue #64)

Sources: `.ctdd/cadre/history/04_plan_v3.md` "ST-08"; `.ctdd/cadre/02_specs.md` SPEC-US-7 (RG-7.3, 7.5, 7.6), AMB-9, MANQUE-5. Written in English.

## Need
The proposed duration of a new item should get closer to what the pilot corrected on similar items, without AI and without ever touching a duration the pilot fixed. The day placement (ST-09 and after) reads these durations.

## User story
**As** the pilot, **I want** to correct a duration once and see the next similar item proposed closer to it, **so that** I stop correcting the same estimate.

- [ ] AC-1 : Fixing a duration (`--minutes`) makes it `fixed`; no later proposal, edit of the type, or new correction elsewhere changes it (RG-7.3, case 9).
- [ ] AC-2 : A new item with no minutes given is proposed from the fixed durations of similar items: same type and close title (RG-7.5, 7.6); without a similar item, the default of its type (RG-7.4, case 1).
- [ ] AC-3 : Adding one correction moves the proposal toward it, never past it (PROP-11).
- [ ] AC-4 : A close title of another type is not similar (case 4). "Similar" is deterministic, symmetric, insensitive to case and accents, and uses no AI (case 8).
- [ ] AC-5 : An already attributed proposed duration never changes by itself (AMB-9).

## Out of scope
Recomputing proposals of existing items; proposing again when the type is edited (stays the type default); weighting by recency; an AI-improved duration (RG-4.4).

## Tasks
T-1 `duration.rs` pure rules (tokens, `similar`, `propose`) with unit tests. T-2 wire `plan.add` (history from the pile). T-3 convergence generator test and integration tests (fixed never rewritten, learning through `plan.add`). T-4 review.
