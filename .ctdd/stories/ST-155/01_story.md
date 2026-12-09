# ST-155: Knowledge screen on the two-stage graph

Chantier 6, epic E6-C. Audit Part III chantier 6 item 3 (links `project <-> global:<env>`, ABox promotion); chantier 3 Deferred ("chantier 6 uses `sides` in `questions.ts` and shows promotion and cross links in `Knowledge.tsx`"). Needs chantier 3 ST-124 (`question.show.sides`, cross edges), ST-125 (`arbitre.memory.propose_promotion`, `note_promotion` questions), ST-126 (`arbitre.memory.read {hops}`).

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| UI cannot show both sides of a contradiction | confirmed | `questions.ts:57-58` `sidesOf` needs `motif === 'explicit'` and one project; ST-124 gives `sides: [{id, kind, scope:{project, environment}, statements}]` for every motif |
| no cross links in the UI | confirmed | `Knowledge.tsx` reads `arbitre.memory.search` only (`:33,37`); no `hops` read |
| no promotion action in the UI | confirmed | no `propose_promotion` in `src/`; `Questions.tsx:29` answers with `{question, option}` only |
| `domain`/`codomain` refused on `memory.answer` (audit 5.6) | server side, chantier 5 | the UI input is `{question, option}` (`Questions.tsx:29`); ST-150 checks it |

## Rules
**RG-155-1** `sidesOf(q, show)` returns `[labelA, labelB]` from `show.sides` for every motif; `null` only when `sides` is absent. `sideLabel(side)` is `<project>: <first statement>` for a project scope, `global <environment>: <first statement>` otherwise, plus ` (+N more)` for N further statements.
**RG-155-2** `linkLine(n)`: out edge `applies → global:employer`, in edge `overrides_locally ← project:bulq`. `groupLinks(neighbours)` returns `{project, global}`.
**RG-155-3** `promoteInput(project, id)` is `{project, id}`; `canPromote(note)` is false for a `global:*` scope or a withdrawn note; `promotionLine(q)` words a `note_promotion` question.
**INV-155-1** Without `arbitre.memory.read` and `propose_promotion` in `st.can`, the sections show one "not available" line.

## Acceptance criteria
AC-1 tests; AC-2 "Keep first/second" buttons show both statements with their scope for an implicit-motif question (manual).
