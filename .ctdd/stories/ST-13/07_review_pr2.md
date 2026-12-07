# Review, PR 2: questions when the tool cannot decide (T-4 to T-7)

Applied by the cycle itself with the axes of the `reviewer` skill and the format of `ponytail:ponytail-review` (both return instructions only). Inputs: the diff of `st-13/questions`, `02_specs.md`, `03_archi.md`, `04_plan.md` v4, `arbitrations.md`.

## Verdict: APPROVED (defaults A-14, all reversible)

## Specs

| Rule | Status | Where |
|---|---|---|
| RG-ST13-4 (question per item, ids = key, two options) | covered | PR 1 seeds; `question::create`; case 15 stores id, creator, recipient, `origin_object`, options |
| RG-ST13-5 (open, closed never recreated, retire, no retire on port error, pinned) | covered | `question::derive`, `pinned`; cases 22-25, 43-45, 54, 56, 57 |
| RG-ST13-6 (not work) | covered | `is_plan_question` in `day_list`, `candidates`, `plan.day` `later`; case 41; guard case 49 |
| RG-ST13-8 (`arbitre.item.answer`) | covered | `arbitre_pilot.rs`; cases 46-48; `pilot_only` via `check_pilot` and the CLI refusal in `tests/pilot.rs` |
| Two devices, one question | covered | case 42 (two stores exchange writes) |
| Frozen contract | untouched | line added to `CONTRIBUTING.md`; `crates/core/` unchanged |

## Findings
- None blocking. Create on a taken id would refuse the whole atomic write: `derive` checks every stored status first (wrong case: closed treated as new).
- The guard reads all items on each pilot `done`/`reopen`/`choose`; acceptable (interactive, small piles).
- `question_stale` also covers a vanished item (A-14).

## Ponytail
- No new type, no trait, no dependency; one predicate shared by the plan crate and the wiring. `today` made public for the wiring rather than a second date helper.

## Independent review

Read adversarially on authorization: `arbitre.item.answer` is `pilot_only` and mutating, so the CLI and MCP (`check_pilot`), the generic GUI route (`presence_required`) and `/api/pilot` (presence window, `UiUser`) all gate it like the other pilot actions; it sits under `item`, so the module-enabled check sees `arbitre`. The apply is as the pilot with two writes only (planned day of the question's stored `origin_object`, `Choose` on the question); the item and the day come from the stored question, never from the input.

- Finding (fixed): the `question_closed` refusal for a reopened question (active with a choice) was not covered; removing `|| q.chosen.is_some()` left every test green. Added `a_reopened_question_is_closed_and_cannot_be_answered_again` (fails under that mutation).
- Checked, no finding: `item.done/reopen/choose` on a question return `use_item_answer`; derive checks every stored status before `Create`; retire only when the agenda is `none` or `read`; `full_catalogue_builds` passes with the `plan` module; the CONTRIBUTING line is the only contract change.
- Finding (fixed, from the interface author): `plan.list`, `plan.edit`, `plan.move`, `plan.show`, done items and the unique-prefix helper still treated a question as work. The exclusion now lives in one place, a plan-local `is_work` (core `is_work` and not `is_plan_question`) used by `member`, `resolve` and the other readers; the per-call-site filters in `dayplan`/`weekplan` are gone. Case 41 now asserts a question is absent from `plan.list` and refused by `plan.edit`/`plan.move` (wrong case tried: with the exclusion removed, case 15, case 41 and the generated-days property fail); case 15's count of unplanned items drops from 2 to 1.
