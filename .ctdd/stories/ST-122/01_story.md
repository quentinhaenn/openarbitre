# ST-122: knowledge graph v2, actions and questions (chantier 3)

Specs: `kg-model.md` sections 5 to 7, `kg-traversal.md` sections 5 to 7. Needs ST-120, ST-121.

## Need
Agents and the pilot use the knowledge graph through catalogue actions; what the store cannot refuse (merged writes) reaches the pilot as a Question.

## Acceptance criteria
- AC-1 Actions (`arbitre.memory.*`, through the Dispatcher): `node.add` (a node and its triples, one batch), `link`, `unlink`, `supersede`, `withdraw`, `restore`, `read {id, hops}`, `search` (full text over `R(c)`, paged by `(rank, id)`), `context_for`, `lineage`, `question.list`, `question.show`, `question.answer` (writes a `Decision` that `answers` it; pilot only). New names beside the v1 ones; ST-123 removes v1.
- AC-2 Every write: reach (ST-120), single-fact validation (ST-120), then the store's transaction checks (ST-121); refusals keep their ids.
- AC-3 Violations returned by a merge become one `Question` each, written as `system`, id = hash of the sorted conflicting triple ids, that `raises` the nodes involved; the same merge applied on two stores yields the same Question id; applying it twice writes no second one.
- AC-4 The CLI implements ST-121's `Anchors` over codegraph (`code.symbol` / the project index), so `context_for` reports real freshness.
