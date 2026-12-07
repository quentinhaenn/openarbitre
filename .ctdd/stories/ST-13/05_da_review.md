# Devil's advocate review: ST-13, Arbitrate the day

Applied by the cycle itself, adversarially, with the `devil-advocate` skill's axes and format (the skill returns instructions only). Inputs: `01_story.md`, `02_specs.md`, `03_archi.md`, `04_plan.md` v1, the v3 sheet and SPEC-US-13, and the code read for this pass (`crates/core/src/item.rs`, `crates/plan/src/{lib,dayplan,day,item}.rs`, `crates/cli/src/wiring/{arbitre_pilot,sources,arbitre_memory}.rs`, ST-12 PR #216). Not an independent read: a second, independent pass is advisable before the code starts (as ST-12 did).

## Iteration 1

### Verdict
PASSES WITH RESERVATIONS. The shape holds (pure day function, question as an existing item type, answer as a pilot wiring action). Two findings were blocking-grade for the build and are fixed in v2; the rest are fixed or accepted below.

### Findings

#### [BLOCKING] F-1: the answer action is named inside the module's namespace but lives in the wiring
- **Axis**: Coherence. **Source**: `crates/cli/src/wiring/arbitre_memory.rs` (`arbitre.memory.*`), `arbitre_pilot.rs` (`arbitre.item.*`); archi decision 5; T-6.
- **Description**: v1 called it `plan.question.answer`. Wiring actions in the repo are all `arbitre.<area>.<verb>`; a `plan.*` name implies the action belongs to module `plan`'s catalogue and its `Module` implementation, which cannot do the work (it cannot `Choose`, nor edit a foreign item: `may_edit`, `Choose` needs `Actor::Pilot`).
- **Proof**: `item.rs` `choose` refuses any actor but the pilot; `plan/item.rs` `check_edit` refuses foundation edits on items the module did not create.
- **Resolution (v2)**: renamed **`arbitre.plan.answer`** everywhere; descriptor in the wiring, `pilot_only`.

#### [BLOCKING] F-2: creating an already-taken question id would refuse the whole write
- **Axis**: Edge cases, Error cases. **Source**: `item.rs` `create` ("item id is empty or taken" for any status), RG-ST13-5, case 45; T-4, T-5.
- **Description**: `plan.arbitrate.apply` writes accepted moves, creations and retirements in one atomic apply. A derived key whose id exists as `Done` or `Deleted` (answered or retired) makes `ItemOp::Create` fail, and with it the pilot's accepted moves. The spec says "not recreated" but the plan names no test that would catch a check limited to active items.
- **Resolution (v2)**: T-4 states the existence check runs over **all stored statuses** (the pile holds deleted items; `view.items()` returns every record); wrong case added ("check only active questions"); case 45 asserts the accepted moves are still written.

#### [MAJOR] F-3: the generic-route guard is keyed on an id prefix
- **Axis**: Security. **Source**: archi row `arbitre_pilot.rs`; RG-ST13-6; `guard` of `arbitre_pilot.rs`.
- **Description**: v1 refused `plan-q-` ids by prefix. Any module can create an item with a chosen id (`ItemOp::Create { id: Some(..) }`, as `source-already-done-` does), so a foreign decision named `plan-q-…` would be unanswerable by the generic route, and the guard would not match the predicate used elsewhere.
- **Resolution (v2)**: the guard calls the same predicate as `Pile::is_question` (creator `plan`, type decision, id prefix) and the answer action checks it too (`not_a_question`). Squatting an id before the tool creates its question (suppressing it) stays possible for a module that guesses the key hash: accepted, agents are semi-trusted (errors and traceability, not hostile sessions, memory rule); listed in Known consequences.

#### [MAJOR] F-4: v3 AC-13.4 and 13.5 say the tool never settles urgency or overflow alone
- **Axis**: Completeness (business). **Source**: `.ctdd/cadre/01_story.md` AC-13.4, 13.5, 13.6; SPEC-US-13 RG-13.3, 13.5.
- **Description**: the proposal routes routine overflow and an urgent item that fits as moves, not as questions. Read literally, AC-13.4 ("a day that overflows provokes a question") is not met.
- **Resolution (v2)**: stated in `01_story.md` as a deliberate change of the pilot's framing: a proposal is not a settlement, nothing is written until the pilot accepts it, and a question exists where the tool cannot decide. AC-13.5 holds for the questions (open question: nothing related moves).

#### [MAJOR] F-5: urgent items planned on a later day are silently kept
- **Axis**: Edge cases. **Source**: RG-ST13-2 ("only items of `L` move"), story framing ("which urgent item comes in today").
- **Description**: an urgent or overdue item the pilot (or an earlier apply) planned after today is a later item: never moved, no warning, even when planned after its due date.
- **Resolution (v2)**: accepted and listed in Known consequences. A day the pilot chose is a decision (INV-54); a `late` warning is deferred (A-9) until a use needs it.

#### [MAJOR] F-6: `after` and `held` counting is unclear for items that stay unplaced
- **Axis**: Coherence. **Source**: RG-ST13-3, case 31.
- **Description**: v1 listed unfit, held and no-room items in `after` without saying why: ST-59 counts an unplanned item in today's list.
- **Resolution (v2)**: RG-ST13-3 now says so; case 31 uses literal minutes including an unfit item.

#### [MAJOR] F-7: scope and size against the plan sheet
- **Axis**: Over/under-engineering. **Source**: `04_plan.md` v4.3 epic 5 ("Questions, ≈ 2.5 h").
- **Description**: the widened story carries a day algorithm, three question kinds, the invalid scan, a wiring action, a guard and a screen.
- **Resolution (v2)**: kept, because the invalid question is a v3 completion criterion and the pilot asked for the day proposal; cut by PR (three PRs, each useful alone) and by deferral (times, pull-forward, grouping, typed answers, expiry). Re-sized to size L, about 6 h of active session (≈ 2 + 2.5 + 1.5), against 2.5; the roadmap sheet is for Quentin to amend (A-8).

#### [MINOR] F-8: held items and the room others get
- **Axis**: Edge cases. **Source**: RG-ST13-5 Held.
- **Description**: other moves are computed as if a held item moved; it does not, so the day can stay over.
- **Resolution**: documented as a Known consequence (already in v1); `after` shows it.

#### [MINOR] F-9: one wrong case was missing for the squat and the closed-key rules
- **Resolution (v2)**: wrong cases added to `04_plan.md`: existence check over active only; guard keyed on the prefix.

#### [MINOR] F-10: `Pile::is_question` touches `day_list`
- **Axis**: Regressions. **Source**: `dayplan.rs` `day_list`, ST-59 tests.
- **Description**: `plan.day`, `overflow` and `push` change only when a question item exists; no existing test has one. `plan.current` is unaffected: `Pile::eligible` already drops open decisions.
- **Resolution**: PR 2 (T-5) adds a regression case per action (case 41) next to the unchanged ST-59 tests.

### Axes with no flaw found
- **Determinism and idempotence**: RAS. The day function is pure and ordered by `(rank, id)`; after apply the changed items are planned today or later, so a second run is empty (case 26); pinned and held come from stored items only.
- **Frozen contract**: RAS. Existing item type and fields; no new record category; error ids add-only; the module never edits a foreign item.
- **Coverage of v3 rules**: RG-13.3, 13.5 (closed-question refusal, no related move, two concrete choices), 13.7, INV-55, 56, CONFLIT-1, AMB-22 each have a case; RG-13.4 timing and RG-13.6 are ST-11.

### Recommendation
Back to the planner for F-1, F-2, F-3, F-4, F-6 and the wrong cases (done in v2: see below). Then a second, independent pass is recommended before PR 1's code; F-5 and F-7 are for Quentin (A-8, A-9).

## Iteration 1 changes applied (plan v2)
Renamed the answer action to `arbitre.plan.answer` in all files; guard and answer use the question predicate; T-4 states the all-status existence check; wrong cases added; story states the AC-13.4 change; RG-ST13-3 explains `after`; Known consequences completed.
