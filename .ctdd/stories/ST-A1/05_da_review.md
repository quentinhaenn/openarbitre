# Devil's Advocate review — ST-A1 (iteration 3, plan v3)

- Inputs: `01_story.md`, `02_specs.md` v2.1, `03_archi.md`, `04_plan.md` v3; history in `history/05_da_review_v1.md`, `history/05_da_review_v2.md`.

## Global verdict
**PASSE AVEC RÉSERVES.** F-9 to F-12 of iteration 2 are resolved; the remaining reserves are minor and leave the core rules untouched.

## Iteration 2 findings: status
- F-9: resolved (`via` field, `may_edit` disjunct, specs row 10b, T-2).
- F-10: resolved (`options`/`chosen` decoded in PR 1, action in PR 2; Q1 (b) drops both, local to T-2/T-4/T-9).
- F-11: resolved (check 5 compares item and edge records, T-5).
- F-12: resolved (`actor_forbidden` everywhere).

## Findings

### [MINOR] F-13: `via` validity not stated
- **Axis**: Edge cases
- **Source**: RG-STA1-1.1 (validity list), RG-STA1-6.2
- **Tasks**: T-2
- **Description**: `valid(e)` does not say that `via` is present only when `creator = user` and names a module of the build; a stored `via` that left the build decodes (RG-STA1-1.6 spirit) but nothing says it then edits nothing.

### [MINOR] F-14: Check 5 on item records and arrival stamps
- **Axis**: Edge cases
- **Source**: `conformance.rs` check 5 comment ("stamps differ")
- **Tasks**: T-5
- **Description**: item records compared must use the same `(record, change)` projection as namespace data, or the check fails on stamps alone.

## Axes without findings
- Completeness, Coherence, Error cases, Security, Regressions: RAS after v3.

## Recommendation
Pass to Skeleton once F-13, F-14 are noted in the plan (done as minors; no further DA iteration).
