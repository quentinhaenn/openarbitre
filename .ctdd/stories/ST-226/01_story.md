# ST-226 - Needs you says what each entry is

Light cycle, size M, zone Gen (interface only). Asked by the pilot on 2026-12-22, from the first real use (P1).

## Need
Needs you lists what waits for the pilot, but every entry looks the same: a title, a cause, buttons. He cannot tell at a glance a pull request to review from a session waiting for a permission or a spec to validate.

Every entry shows at once: the nature of the intervention, the question asked, the project and the work item, what acting does, what waiting does (when known), and the action that handles it.

## Rules
- **R-1 nature.** Closed list, from served data only, no model and no text parsing:

| Nature | Read from |
|---|---|
| Authorization | a session `waiting_permission`; an `authorize` request whose scope is not `merge` |
| PR review | an `authorize` request of scope `merge`; phase `review`, `code` or `impl` to validate with a pull request; `merged_outside`, `rejection_outstanding`, `pr_patch_changed` |
| Spec validation | phase `sheet`, `story`, `specs` or `archi` to validate |
| Plan validation | phase `plan` to validate; `law_changed_since_plan` |
| Step validation | any other phase to validate |
| Arbitration | a `decision` request; a memory question; a session `waiting_answer`; an abandoned or missing prerequisite |
| Session intervention | a lost, silent, unobservable or resultless session; a refused launch; an unknown condition |
| Uncertain delivery | a message whose delivery is not confirmed; `delivery_failed` |
| By hand | a `by_hand` request |

- **R-2 one entry per question.** A work item that asks two things (a permission and an uncertain message) shows two entries under its one name. Session troubles show only when the item asks nothing else: the engine's condition already covers them.
- **R-3 honest consequences.** A consequence is written only when the engine guarantees it (`docs/contract/ST-216.md`, `ST-217.md`); otherwise the line is absent. An unknown condition is shown verbatim, with no consequence.
- **R-4 action.** The served gestures stay the way to act (`VerbBar`, `Settle`). An entry with none carries one link to the page that handles it.
- **R-5 not by colour alone.** Each nature has its word and its icon; colour only groups them.
- **R-6 a declared step is named.** A story that waits on its specs no longer reads "The plan waits for your review".

## Out of scope
- Listing every open pull request whose review is requested: they stay counted in the side card and listed in Review.
- Delivery of a result ("ready to read"): ST-224. It reuses this entry with its own natures, apart from interventions.

## Tasks
- T-1: `needs.ts` (pure classifier) and its tests; `phase`, `pr`, `refusal` read in `view.ts`; `waitingStep` in `progress.ts`.
- T-2: `screens/Need.tsx` and the list of `screens/Cockpit.tsx`.
- T-3: fixture entries for each nature, captures at 1440 and 390.
