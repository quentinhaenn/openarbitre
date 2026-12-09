# ST-125: promoting a project note to the global knowledge (chantier 3, epic 3C)

Audit 2026-12-09 ch.3.1 point 2; Design A point 1 ("vraie promotion ABox"). Needs ST-124 (the `promoted_to` cross edge).

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 3.1.2 promotion only promotes vocabulary | confirmed | `answer.rs:163-183` the `Promotion` branch writes a `Change::Add/Refuse` TBox version; `promote.rs` (`candidate`, `proposal`) works on class and relation names counted in usages; no code path writes a note into `Scope::global(E)` |

## Acceptance criteria
- AC-1 `arbitre.memory.propose_promotion { project, id }`: any caller allowed to write `project` (ST-120 rules) opens a question `kind = note_promotion`, `key = <note id>`, in state open. Refused: unknown or withdrawn note (`memory_not_found` / `memory_withdrawn`), a note of `global:*` (`memory_invalid`), a note with an active `promoted_to` edge (`memory_already_promoted`), a second open question on the same note (`memory_promotion_pending`).
- AC-2 The pilot answers (pilot-only, as every question): `accept` copies the note to `global:E` (same statement unless `statement` is given, kinds, `concerns` re-keyed in the global partition), writes `promoted_to(note -> copy)` attested by the pilot (`user`, verified), keeps the source note; `refuse` closes it with no write. A refused note may be proposed again after its question is closed.
- AC-3 One batch, one transaction: copy, its attestation, its keyed individuals and the edge appear together or not at all.
- AC-4 The question appears in the same stack as vocabulary promotions and contradictions (`question.list`, `states`), with `scope` and the note's statement; it counts in N like the others.
- AC-5 The promotion never crosses the wall: the copy lands in `global:<environment of the note's scope>`.
