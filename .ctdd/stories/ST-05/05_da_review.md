# Devil's Advocate Review — ST-05 (plan v1)

## Overall verdict
**PASSE AVEC RÉSERVES.** The plan covers every RG-ST05 / INV-ST05 and the seam with ST-A1 is explicit. No blocker; four majors are gaps in rules the plan leaves to the implementer, none touches the core need (create, change, finish, list through the catalogue). Fold them into plan v2; no second iteration needed.

## Findings

### [MAJOR] F-1: R-4 / P-4 contradict the specs on the cost of a late Q1
- **Axis**: Consistency
- **Source**: `02_specs.md` Q1 ("must be decided now … adding it later is a foundation amendment"); plan R-4 ("Low … one action plus one transition (if ST-A1 froze it)"); A1-R6.
- **Tasks**: T-0, T-1, T-3
- **Description**: the plan rates a late Q1 as low risk while the specs say the transition table is frozen by ST-A1 PR 1. If PR 1 merges before Q1 is answered, `reopen` needs a foundation amendment, not "one action".
- **Proof**: R-4 vs specs Q1 recommendation text.

### [MAJOR] F-2: Extension record missing at write time is not specified
- **Axis**: Edge cases
- **Source**: RG-ST05-7.5 (reads default), 4.4 (`minutes`/`priority`/`urgent` on any pilot item, e.g. an agent's gesture), D-3.
- **Tasks**: T-2 (`encode`), T-3 (`edit`)
- **Description**: `plan edit --priority high` on an agent gesture without a record writes a record: all four fields, or only `priority`? With a partial record, `duration_origin` absent is neither `proposed` nor `fixed` for `revalidate` (`bad_origin`) and decode. No case row covers the first write of an extension on a foreign item.
- **Proof**: US-4 matrix row 6 tests `minutes` only; no row reads back the other three fields.

### [MAJOR] F-3: Read-then-apply window for the "who may / finished" checks
- **Axis**: Security and integrity
- **Source**: RG-ST05-4.4, 4.5, 5.2, INV-ST05-7, 8; archi (`items()` read then `apply`).
- **Tasks**: T-3
- **Description**: `edit` reads the item (status, creator), decides, then applies. Between the two, sync can bring the item to `done`/`deleted`. The plan says the foundation validates the closure rule on `SetStatus`, but nothing says the `Update` op re-checks status, so an edit of a finished item could land. The plan names no test or reliance.
- **Proof**: INV-ST05-8 check lists only the simulated failure of one apply.

### [MAJOR] F-4: Status transitions between done and deleted are not in the matrix
- **Axis**: Edge cases
- **Source**: RG-ST05-5.1, 5.3, 6.1, 7.4 (resolve excludes deleted, includes done).
- **Tasks**: T-3
- **Description**: `delete` on a done item (allowed?), `done` on a deleted item (`not_found` by resolve, fine), `delete` twice (`not_found`, but `done` twice succeeds). The first is undefined by specs and not asked of ST-A1 (A1 requests cover `done → active` only for reopen).
- **Proof**: US-5 to 7 matrix rows 1 to 5 have no done→deleted row; A1-R5 and A1-R6 do not mention it.

### [MINOR] F-5: Two rules have no test row
- **Axis**: Completeness
- **Source**: AC-6.2 / RG-ST05-6.1 (`logged_as: delete`), RG-ST05-G.3 (no network destination).
- **Description**: traceability maps US-6 to T-3 only; descriptors are laid in T-1 but no red test asserts the deletion declaration or the absence of a network destination (conformance may cover the latter, not the former).

### [MINOR] F-6: P-3 makes red tests depend on an unknown
- **Axis**: Consistency
- **Source**: P-3, AC-7.6, RG-ST05-7.1 ("ties by id").
- **Description**: order tests differ by branch (creation order vs id). Settled at T-0, but T-1 must write only the branch T-0 found.

### [MINOR] F-7: No bound on title length or control characters
- **Axis**: Security
- **Source**: RG-ST05-1.1, UX human output.
- **Description**: a title with escape sequences is echoed to a terminal; a huge title is stored. No rule, no refusal.

### [MINOR] F-8: Registering `plan` may move existing tests
- **Axis**: Regression
- **Source**: `crates/cli/tests/{modules,codes,signals}.rs` and `support/conformance.rs` enumerate the registry; T-1 says only "existing tests green except conformance".
- **Description**: help output, module lists and the all-subsets check 5 (≤ 6 modules) grow with `plan`; the plan does not name which assertions to re-verify.

### [MINOR] F-9: Id prefix rule assumes id entropy at the start
- **Axis**: Edge cases
- **Source**: D-5, A1-R3 (recommended `H(device, hlc)`).
- **Description**: if ST-A1 ids are time-ordered, a 4-character prefix is ambiguous for a whole day. Not checked at T-0.

## Axes without findings
- Completeness of RG/INV mapping: otherwise covered by the traceability tables.
- Over/under-engineering: skipping `wiring/plan.rs`, id index and duration parser is right; `Extension::of` public for ST-06 is justified by the cadre.
- Error cases: store failure, refusals and revalidate problems are covered.

## Recommendation
Return to the Planner for F-1 to F-4 (decide or ask lane F), fold F-5 to F-9 as one-line plan notes. No further DA iteration required if those reserves are folded.
