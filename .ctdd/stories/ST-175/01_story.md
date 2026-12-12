# ST-175: Knowledge v2, data and list

Light cycle (`docs/decisions/light-cycle.md`): size M, zone Std, UI only.

## Need
Knowledge today speaks the v1 memory (`arbitre.memory.*`). The engine has the knowledge graph (`arbitre.kg.*`). The pilot needs to find, read, follow and edit nodes, and to answer the questions the graph raises. The SVG ego-graph comes later (pilot).

## Acceptance criteria
- AC-1 Search lists nodes (`arbitre.kg.search`), next page on demand (`next` token), words trimmed.
- AC-2 Scope modes: All, Environment-level only, Project (+ inherited environment level); the global filter (`src/scope.ts`) sets the default; a node whose scope is not read yet is shown.
- AC-3 Class pills with counts; the polarity shows after the class.
- AC-4 Inspector from `arbitre.kg.read`: statement, class, provenance (`by`), scope, freshness, withdrawn.
- AC-5 Neighbours (hops 1 to 3) as a list: each id once at its nearest hop, clickable, re-centres the inspector. Lineage (`arbitre.kg.lineage`) as cross links.
- AC-6 Actions: add node, link / unlink, supersede, withdraw / restore, with inputs checked as the engine does.
- AC-7 Questions: `question.list`, `question.show`, `question.answer` (a Decision; pilot only).
- AC-8 R-UI-5: no `arbitre.memory.(assert|search|read|...)` call left in `crates/web/ui`; `Needs.tsx` and `Questions.tsx` deleted, nothing dropped (see the PR body).

## Tasks
T-1 `kg.ts` read model and inputs. T-2 Knowledge screen. T-3 setup writes through `node.add`. T-4 delete `Needs.tsx`, `Questions.tsx`; ledger and fixture.
