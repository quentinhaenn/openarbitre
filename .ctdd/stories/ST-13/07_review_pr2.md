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
