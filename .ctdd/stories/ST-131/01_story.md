# ST-131: ctdd, 100 percent traceability before the pilot reviews

Chantier 4, epic E4.1. Audit 4.1.1, 4.1.2, Design C pass 1. Needs ST-130.

## Need
A sheet can reach the pilot with an invariant no task covers, a rule no test case exercises, a task that cites an id the story never defines, or a devil's-advocate attack nobody answered. Only "RG in no task" is refused today.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 4.1.1 RG/INV may be omitted from `02_specs.md` without blocking | confirmed for INV and CASE | `precheck.rs:27-36` loops `sheet.rules` only |
| 4.1.2 tasks may not cover 100% of RG/INV | confirmed for INV; RG by design already refused | `rule_not_planned` exists (`precheck.rs:34`); no `invariant_not_planned` |
| DA attack without resolution | confirmed | no reader of `05_*.md` in `crates/agents` |

## Rules
**RG-131-1 Every rule and invariant is planned.** Each RG and INV is in the `Covers` of at least one task, else a gap `rule_not_planned` / `invariant_not_planned` at the item's line.

**RG-131-2 Every rule and invariant has a case.** Each RG and INV is in the `Covers` of at least one CASE, else `rule_without_case` / `invariant_without_case`. A story with no CASE at all is checked the same way (all gaps).

**RG-131-3 No ghost.** A task or case that covers an id the story does not define gets `covers_unknown` at the task's or case's line.

**RG-131-4 Attacks answered.** Each DA has a non-empty `Resolution`, else `attack_unresolved` at its line. Checked at the `da` submit, not at the `sheet` submit.

**INV-131-1 Same gaps, same order.** `trace` returns gaps sorted by (line, rule), so two runs print the same refusal.

## Acceptance criteria
- AC-1 `ctdd::trace(&contract)` returns the gaps; empty means 100% traced.
- AC-2 A `sheet` submit with a gap is refused `precheck_failed` with the gap's rule id and line, existing findings unchanged.
- AC-3 A `da` submit with an unresolved attack is refused the same way.

## Out of scope
Judging whether a case is good (the pilot's review); `02_specs.md`/`05_*.md` file layout beyond the ids (story-level docs name the DA file `05_devil.md` or `05_da_review.md`: both are read).

## Dependencies
ST-130. Chantier 1: none. Authorization-adjacent (a submit gate), so full cycle.
