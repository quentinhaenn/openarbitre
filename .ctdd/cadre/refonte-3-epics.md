# Chantier 3: knowledge graph v2, stories

Specs: `.ctdd/cadre/kg-model/kg-model.md` (model, INV-KG-1 to 13) and `kg-traversal.md` (index, automata, search, validation). Both were worked out with the pilot on 2026-12-09; the PDFs are built from them. A plan cites their sections and invariants instead of restating them.

This replaces the plan of PR #383 (ST-120 to ST-126, written against the v1 memory). ST-123 to ST-126 are withdrawn; ST-120 to ST-122 are reused for the three stories below.

## Pilot decisions (2026-12-09)
- Model and traversal: the two documents above.
- Supersedes chains: index rows keyed under the chain's head (choice a).
- `LocalCli` reads the whole environment; it writes only into a named project or at environment level, never without an explicit scope.
- v1 knowledge data is not migrated: the store starts empty for the knowledge graph (it was mostly interface findings).
- Fewer stories: three, one coder each.

## Stories
| Story | Content | Depends on |
|---|---|---|
| ST-120 model and validation | classes, relations, provenance, facts in the store, pure validation, `R(c)` from the principal | chantier 1 (`Principal`) |
| ST-121 index and traversal | local index (`key`, `node`, `adj`), heads, catch-up, algorithms 1, 2, 4, the three automata, `context_for` | ST-120 |
| ST-122 actions, questions, removal of v1 | catalogue actions, `Question` nodes, violations found at catch-up become Questions, v1 knowledge code and actions removed | ST-120, ST-121 |

## Kept untouched in `crates/memory`
The project registry (`project.set/list/remove`), membership (`membership.rs`, used by plan, forecast, pilot) and pilot groups (`record::Group`, `answer::is_group_item`). They are not knowledge; the model references `Project` from this registry.

## Out of scope (later chantiers)
- Interface: `Knowledge.tsx` and the questions screen call v1 actions; they break until chantier 6, which rebuilds them on the v2 actions.
- `code.slice` and the prompt pack calling `context_for`: chantier 4.
- Promotion of a project node to the environment: no relation in the model yet; added when a use needs it.
