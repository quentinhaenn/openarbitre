# ST-122: knowledge graph v2, actions, questions, removal of v1 (chantier 3)

Specs: `kg-model.md` sections 5 to 8, `kg-traversal.md` sections 5 to 7. Needs ST-120, ST-121.

## Need
Agents and the pilot use the knowledge graph through catalogue actions; what the store cannot refuse at write (concurrent writes, merges) reaches the pilot as a Question; the v1 knowledge code is gone.

## Acceptance criteria
- AC-1 Actions (`arbitre.memory.*`, through the Dispatcher): `node.add` (a node and its triples, one batch), `link`, `unlink` (retire a triple), `supersede`, `withdraw`, `restore`, `read {id, hops}`, `search` (full text on statements over `R(c)`, paged by `(rank, id)`), `context_for`, `lineage`, `question.list`, `question.show`, `question.answer` (writes a `Decision` that `answers` it, pilot only).
- AC-2 Every write calls ST-120's reach and validation, then ST-121's graph checks on a caught-up index.
- AC-3 A violation found at catch-up (a write that passed its own checks but conflicts with another write, local or merged) creates one `Question` that `raises` the nodes involved; catching up again creates no second one.
- AC-4 v1 knowledge code and actions are removed: `vocabulary*`, `classify`, `reconcile`, `confirm`, `seen`, `correct`, `assert`, `answer` and the modules `tbox`, `vocab`, `reconcile`, `part`, `contradict`, `promote`, `fresh`, `key`, the knowledge part of `ops`, `record`, `answer`. Registry, membership and pilot groups are untouched and their callers still compile and pass.
- AC-5 Old tests of the removed code are deleted, each file citing in the PR the model section that replaces its contract.
