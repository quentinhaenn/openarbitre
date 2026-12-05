# Devil's Advocate review — ST-A1 (iteration 2, plan v2)

- Inputs: `01_story.md`, `02_specs.md` v2, `03_archi.md`, `04_plan.md` v2; previous review `history/05_da_review_v1.md`; codebase at `cf1cd60`.

## Global verdict
**PASSE AVEC RÉSERVES.** F-1 to F-8 of iteration 1 are resolved in the plan and the specs. One new major reserve (F-9) touches the frozen editing rule and needs a one-line decision; the others are minor.

## Iteration 1 findings: status
- F-1 (check 4): resolved (RG-STA1-7.3, T-5; wrong case `arbitre/settings` named).
- F-2 (`Status` clash): resolved (`ItemStatus`, P-8, T-2).
- F-3 (field edits): resolved in principle (RG-STA1-6.2, `may_edit`, T-2/T-4); see F-9 for a side effect.
- F-4 (restore closes a loop): resolved (RG-STA1-2.3, row 12, T-3/T-4).
- F-5 (bad stored records): resolved (RG-STA1-1.6, rows 10-11, T-2/T-4/T-5).
- F-6 (precedence): resolved (RG-STA1-9.3, row 3b, T-8).
- F-7 (test item action): resolved (fake module `item-add/-block/-close`, T-5).
- F-8 (CI-1 ordering): resolved (T-12).

## Findings

### [MAJOR] F-9: A module cannot edit an item it created on behalf of the user
- **Axis**: Coherence
- **Source**: RG-STA1-1.2 (`Create.creator ∈ {Self, User}`), RG-STA1-6.1 (any module may close a `user` item), RG-STA1-6.2 (`may_edit` excludes modules for `creator = user`).
- **Tasks**: T-2, T-4
- **Description**: when `plan` creates an item "on behalf of the user", the stored creator is `user`. Under 6.2 no module, including `plan`, can later retitle it, change its due date, recipient or parent; only the pilot can. Under 6.1 the same module can close it. A planning module that reschedules or reparents what it created for the user (ST-05) is blocked, and the asymmetry between 6.1 and 6.2 is unexplained.
- **Proof**: RG-STA1-6.2 formal clause lists `Module(creator(e))` only; `creator = user` never matches a module actor.

### [MINOR] F-10: `Item.options`/`chosen` and `Choose` placed in PR 1, layout declared PR 2
- **Axis**: Coherence
- **Source**: `03_archi.md` "Record layout" (`options`, `chosen` "from PR 2"); plan T-4 (`plan_ops` handles `Choose`, PR 1) vs T-9 (PR 2).
- **Tasks**: T-2, T-4, T-9
- **Description**: the decoding and the `Choose` op are built in PR 1 while the fields are frozen in PR 2; if Q1 is (b) the fields leave PR 1 code.

### [MINOR] F-11: Check 5 does not compare item records
- **Axis**: Edge cases
- **Source**: `conformance.rs` check 5 compares `namespace(m)` only; INV-STA1-11.
- **Tasks**: T-5
- **Description**: fake modules now write `arbitre/item`; the subset-independence check ignores those records, so an item written differently with another module disabled goes unseen.

### [MINOR] F-12: One error id for two rules
- **Axis**: Coherence
- **Source**: RG-STA1-6.2 (`status_forbidden` for field edits)
- **Description**: a refused retitle reports `status_forbidden`; the id name misleads callers. Frozen at merge.

## Axes without findings
- Completeness, Error cases (bad records, loops, atomicity), Security (`check_pilot`, pre-parse refusal, Choose pilot-only), Regressions (`ItemStatus`, check 4): RAS.

## Recommendation
Back to the Planner for F-9 (one rule); F-10 to F-12 folded as minors.
