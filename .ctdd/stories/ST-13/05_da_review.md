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

# Independent read (iteration 2)

Second pass by a separate reader, adversarial, on `01` to `04` v2 and the merged code (`crates/plan/src/{week,weekplan,dayplan,day,lib,item}.rs`, `crates/core/src/{item,catalog,module}.rs`, `crates/cli/src/wiring/arbitre_pilot.rs`, `crates/cli/src/serve/{gate,routes}.rs`, `CONTRIBUTING.md`). Verdict: **PASSES WITH RESERVATIONS**; one blocking finding, proved by running it. Fixes the reader was sure of are applied to `02` to `04` (plan v3); choices are in `arbitrations.md` A-4, A-12, A-13.

## Blocking

#### B-1: the action name `arbitre.plan.answer` makes the catalogue refuse the module `plan`
- **Proof**: `Catalog::build` reserves the first command word of every foundation action (`command_path` drops the leading `arbitre`, so `arbitre.plan.answer` reserves `plan`) and refuses a module whose id is reserved. A scratch test (not committed) returned `module id "plan": reserved by foundation action "arbitre.plan.answer"`. The binary would not start. `arbitre.memory.*` and `arbitre.item.*` work because `memory` and `item` are in `RESERVED_WORDS` and no module has those ids.
- **Fix (applied)**: the action is `arbitre.item.answer` (the word `item` is already reserved), the error id `use_item_answer`, the code lives in `arbitre_pilot.rs` next to `choose` (no new wiring file). T-6 gets a test that builds the real catalogue with the module `plan`.

## Major

- **M-1 Late items are pushed silently** (`02` RG-ST13-2). `d*(e)` was measured on later items only, and today's own list is not in `load`, so `d*` is always today: a non-marked item due tomorrow, ranked last, is pushed to a day after its due date without being urgent. ST-12 does not have the hole because its `rem` counts items planned today. **Fix (applied)**: "late by push" fixpoint (a pushed item whose destination is after its due date, or none, joins the urgent set; at most `|L|` rounds); `due < T` is already covered by the shared rule; case 55.
- **M-2 Retire on a failed calendar read loses a question for the day** (RG-ST13-5, case 32). On a port error the capacity is the setting's, the derived set differs, the apply retires the open urgent question (`Deleted`, id taken); the next good read derives the same id, finds it taken, and the urgent item stays over capacity with no question. **Fix (applied)**: retire only when `agenda` is `none` or `read`; case 56; wrong case added. Case 57 documents the same flapping without a calendar problem (shorten, lengthen: no second question, warning only).
- **M-3 "Held" is dead logic** (RG-ST13-5, case 22, F-8, a wrong case). An item with a derived question is `unfit` or without a day, so it never has a change; an item that gets a change has no derived question. The filter could never drop anything. **Fix (applied)**: removed (glossary, rule, `after`, archi, plan); AC-3.4 holds by construction; case 22 rewritten (shorten the item: question retired, move applied).
- **M-4 Case 18 had a wrong expected value**. Cap 360, urgent 60 stays, the 480 is not kept by the lone-task rule (`stay` not empty) but no day has 480 free: it is not "pushed", it stays with `too_long`; `after` 540, `over` 180. **Fix (applied)**.
- **M-5 PR 2 ships questions that nothing can answer** (A-4). The answer is pilot-only and the screen is PR 3; the terminal has no route (below). **Fix**: A-4 states it; merge PR 2 and PR 3 back to back, or hold question creation behind PR 3.
- **M-6 Friday asks five questions** (A-12). The week window ends Sunday with a closed weekend: every pushed item has "no room in the week" and gets an `overflow` question. Decision for Quentin; recommendation: look for room in T+1 to T+7.

## Minor

- **m-1 Authorization, checked (the asked point 1)**. A pilot-only wiring action that applies as the pilot and edits a foreign item is the ST-A1 / ST-34 D-6 / ST-42 pattern: `pilot_only` descriptor, `check_pilot` (author `UiUser`), the presence window of `serve/gate.rs` `go` (it also reads `id` as a gesture card: a non-gesture id returns `None`, as for `arbitre.item.choose`). It changes no frozen type, no gate and no presence code. What it needs is bookkeeping: ST-50 recorded `use_orchestrator_start` in the "Frozen contract" list of `CONTRIBUTING.md`, so T-6 now adds the ST-13 line (error ids and the action), under the `ci-change` label.
- **m-2 A-4's "no answer from the terminal" is real and its escape was wrong**. No CLI pilot route exists; `serve/routes.rs` refuses `pilot_only` on the generic route and conformance check 7 keeps them out of CLI and MCP. Quentin at the terminal can settle a situation with `plan.edit`, `plan.move`, `plan.push`, but not "today anyway". A-4 now says so and gives option (d).
- **m-3 FNV is a third copy and has no collision handling**. `fnv1a64` lives in `agents/key.rs` (the plan crate cannot depend on `agents`) and inline in `core::item_id`; AGENTS.md asks a shared helper at the third copy. Item ids are free text, so the key itself is a valid id: **applied**, `plan-q-urgent-<T>-<item id>` etc. (readable, unambiguous, no hash, no collision, nothing to reuse).
- **m-4 `Pile::questions()` already exists** (all open decisions of the stack). The predicate is renamed `Pile::is_plan_question`.
- **m-5 `plan.edit` and `plan.move` reach a question item** (the module created it); retyping it turns it into work. Accepted, Known consequence.
- **m-6 Case 47's `pilot_only`** is enforced by the dispatcher, not by `execute`; the test goes through the dispatcher (as the memory answer test). Noted in the case.
- **m-7 T-4 is said to run beside T-1** but PR 2 waits for PR 1 and for `Pile::is_plan_question`; run it after.

## Checked, no flaw

- **Atomicity and ids (point 2)**: `Create` on a taken id fails in memory (`plan_ops`), before any write, so the all-status existence check is the right guard. Two processes that both pass it write the same fields (merge per field): no duplicate. Two devices: same id, one item. A Deleted question keeps its id: never recreated (documented).
- **ST-12 consistency (point 3)**: `plan.arbitrate.apply` only writes `planned` for items of `L` (none, undecodable, or `≤ T`), plus the pushed ones: later items are read as load only. `kept` in `plan_week` is `planned ≥ today`, so after an apply `plan.week` finds nothing to place. Fill mode and the week's candidate filter are not touched except for the question predicate. The two paths (`plan.week` first fit in stack order, `plan.arbitrate` prefix) differ by design (A-3).
- **Cases (point 5)**: 1, 2, 9, 13, 15, 17, 19, 33 (360 - 180), 40 (Saturday window to next Sunday), 42, 45 checked against the code: correct. 18 fixed, 22 rewritten; 55 to 57 added.
- **Size (point 4)**: PR 1 (T-1 to T-3) is the value and ships alone; each task names cases and a wrong case. What to cut, in order: `invalid` (the only part that edits foreign items), then `overflow`; see A-13. Not cut by the reader: it is Quentin's call.

## Changes applied (plan v3)
`arbitre.item.answer` and `use_item_answer` everywhere; `Pile::is_plan_question`; ids = keys; late-by-push fixpoint; held removed; retire only on a trusted read; cases 18, 22, 42, 47 fixed and 55 to 57 added; T-6 catalogue test and CONTRIBUTING line; wrong cases added; A-4 rewritten, A-11 closed, A-12 and A-13 added.
