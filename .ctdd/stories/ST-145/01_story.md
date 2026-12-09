# ST-145: inputs that conform, a setting read right, an accept that keeps its target

Chantier 5, epic E5-B. Light cycle (size S, zone Std, nothing of authorization). T-1 must merge no later than chantier 1 ST-107.

## Need
The UI is refused `input_invalid` where its input is reasonable, a valid setting is reported corrupt, and an accepted proposal loses where it was going.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 5.6 `plan.capacity.show` | confirmed | input `vec![]` (`plan/src/lib.rs:949-954`); `environment` among the output props (`dayplan.rs:253`) but `capacity_show` never returns it (`:268-285`); sent by `GetStarted.tsx:18`, `Environments.tsx:207` and `arbitre_forecast.rs:442`; ST-107 will check that inter-module input |
| 5.6 `memory.search` `states`, `memory.answer` `domain`/`codomain` | confirmed on main, root fix in chantier 1 | `many()` is required (`arbitre_memory.rs:170-173`, `arbitre_memory_vocab.rs:161-162`); `Questions.tsx:29` sends `{question, option}` |
| 6.3 `capacity-personal = 0` corrupt | confirmed | `plan/src/lib.rs:1067` `decode_capacity` (1..1440) on every settings record; `personal` may be 0 (`dayplan.rs:50-56`) |
| 6.5 `inbox.accept` loses `proposal_to` | confirmed gap; documented ("status stays new", `inbox/src/lib.rs:736`) | `accept` copies text and ref only, `clear_proposal` drops the target (`:529-585`) |

## Acceptance criteria
- AC-1 `plan.capacity.show` declares `environment` as an optional input and no longer as an output; `{environment:"personal"}` conforms on HTTP, CLI, MCP and inter-module.
- AC-2 `arbitre.memory.search` without `states` and `arbitre.memory.answer` without `domain`/`codomain` succeed through `/api/` and `/api/pilot/`.
- AC-3 `revalidate` accepts `minutes = 0` on `capacity-personal` and keeps refusing it on `capacity`.
- AC-4 `inbox.accept` sets the status to `proposal_to` when it is `story`, `backlog` or `drop` (question 4).

## Contract change (thawed until v2)
`plan.capacity.show` input and output schemas; `inbox.accept` descriptor text and effect.

## Tasks
T-1 show input, T-2 HTTP regressions, T-3 revalidate, T-4 accept target. See `04_plan.md`.

## Out of scope
The UI-input guard (chantier 6); the base against net capacity (ST-147).
