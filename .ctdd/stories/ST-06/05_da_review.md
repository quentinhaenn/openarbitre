# Devil's Advocate Review — ST-06: The sorted stack, the score, one gesture at a time

- Inputs: `04_plan.md` v1 (`history/04_plan_v1.md`), `02_specs.md`, `01_story.md`, `01b_ux.md`, `03_archi.md`; code read: `crates/plan/src/lib.rs`, `crates/core/src/{module,value,catalog}.rs`. The "Arbitrages de Quentin" sections of `.ctdd/cadre/` are binding and were not challenged.
- Iteration 1 of at most 3.

## Overall verdict
**PASSE AVEC RÉSERVES.** No blocking flaw: every RG, INV and PROP has a task, the PR cut is sound, and nothing touches `arbitre-core`. Three major reserves (a consumed announcement, an insertion bypass, an injection through titles) and five minor ones; none changes the design, all are folded into plan v2 and specs v2, no second iteration needed.

## Flaws

### [MAJEUR] F-1: `plan now` by an assistant eats the pilot's announcement
- **Axis**: Edge cases / Coherence
- **Source**: `01_story.md` US-5/AC-5.5 ("not lost if the pilot does not look right away"); `02_specs.md` RG-ST06-5.3 (`shown` is per device); `crates/core/src/module.rs` `Context.caller` (a session identity exists).
- **Tasks**: T-8, T-9
- **Description**: the view record is per device. An assistant (MCP, ST-07) or an agent session running on the same device calls `plan now`, receives the announcement and overwrites `shown`; the pilot's next `now` finds `shown = current` and prints nothing.
- **Proof**: AC-5.5 and the "once per device" rule only hold if one caller reads it; the plan has no row where the caller is not the pilot, and `Context.caller` is not mentioned in the specs or the plan.

### [MAJEUR] F-2: a reopened item bypasses "never above the current gesture"
- **Axis**: Edge cases
- **Source**: `02_specs.md` matrix US-3 row 15 ("returns at its old rank") vs RG-ST06-3.1 (insertion never above the current, unless urgent) and `01_story.md` AC-3.2.
- **Tasks**: T-4, T-5
- **Description**: `plan.reopen` (ST-05) puts a done item back; with its old rank it can land above the current gesture without any insertion rule, urgent or not. The spec row blesses it, the rule forbids the same effect for new items.
- **Proof**: AC-3.2 is the pilot's guarantee that nothing lands above what he is doing; row 15 contradicts it for one more way to enter the stack. No task tests reopen against the current gesture.

### [MAJEUR] F-3: titles embedded in `announcement` and `hint` forge lines
- **Axis**: Security and integrity
- **Source**: `crates/core/src/value.rs` `walk`: strings are printed verbatim, no escaping; `.ctdd/stories/ST-05/state.json` open point "control characters in titles not stripped (surfaces escape)"; `01b_ux.md` § 4 (`announcement` carries both titles, `hint` carries a command).
- **Tasks**: T-7, T-8
- **Description**: a title containing a newline followed by `hint: arbitre plan done --id …` prints as a second `hint` line in the pilot's view. Titles of agent items (ST-33) are semi-trusted input. The ST-05 note assumed surfaces escape; the generic renderer does not.
- **Proof**: the specs forbid nothing here and the plan has no task or test for it; the `hint` is the one line a pilot copies and runs.

### [MINEUR] F-4: key growth ceiling has no behaviour
- **Axis**: Cas d'erreur
- **Source**: `03_archi.md` A-1 ("a key longer than 64 characters: `apply` is the rebalancing and the surface says so"); T-2 tests 200 insertions at one point.
- **Description**: nothing says what the action does when a key would pass 64 characters, nor what "the surface says so" means; the plan has no row for it.

### [MINEUR] F-5: `planned` can never carry a day
- **Axis**: Complétude
- **Source**: `01_story.md` AC-1.2, AC-1.3; `02_specs.md` RG-ST06-1.2; the ST-05 extension has four fields and no planned day.
- **Description**: nothing in ST-06 or ST-05 stores a planned day, so only the "not planned" branch is testable. The plan does not say so; a reader expects the other branch.

### [MINEUR] F-6: specs and archi disagree on `add`'s transaction; UX-8 is stale
- **Axis**: Cohérence
- **Source**: `02_specs.md` RG-ST06-3.2 ("in the transaction of `add`") vs `03_archi.md` Flow 2 (second transaction); `01b_ux.md` UX-8 ("writes nothing") vs specs H-7.
- **Description**: the plan follows the archi; the specs and the UX still say otherwise.

### [MINEUR] F-7: `inconnu` items are "marked" in the glossary, nowhere else
- **Axis**: Complétude
- **Source**: `02_specs.md` glossary "Pilot's stack" (unknown-status items included and marked, RG-19.10); no rule, no matrix row, no task.
- **Description**: marking needs a source freshness input that no module supplies before ST-34; the spec states a behaviour the plan cannot produce.

### [MINEUR] F-8: announcement reasons miss "left your stack"
- **Axis**: Edge cases
- **Source**: `02_specs.md` RG-ST06-5.3 reason list.
- **Description**: a `shown` gesture that is still active but no longer the pilot's (recipient changed, CONFLIT-22) falls into "the order changed", a wrong reason.

## Axes without a flaw
- Completeness of the matrices: US-34 cases 1 to 6 of the cadre are rows 1 to 6 of US-5; PROP-47, PROP-46, INV-149 to 152 each map to a task.
- Regressions: the ST-05 tests that assume creation order are named in T-5; no lane F file is touched; `modules.rs` unchanged.
- Over/under-engineering: the skips (crate, rebalancing, capacity setting, table renderer, stored current) are right; the two-PR cut follows user value.
- Sizing: 430 min against 419, +3 %, no hidden mutation.

## Recommendation
Back to the Planner for F-1 to F-3 (specs and plan), minors folded in the same pass; no second DA iteration (the reserves do not touch the core need).
