# Chantier 3: knowledge graph v2, stories

Specs: `.ctdd/cadre/kg-model/kg-model.md` (model, INV-KG-1 to 13) and `kg-traversal.md` (index, automata, search, validation). Both were worked out with the pilot on 2026-12-09; the PDFs are built from them. A plan cites their sections and invariants instead of restating them.

This replaces the plan of PR #383 (ST-120 to ST-126, written against the v1 memory). ST-124 to ST-126 are withdrawn; ST-120 to ST-123 are reused for the four stories below.

## Pilot decisions (2026-12-09)
- Model and traversal: the two documents above.
- Supersedes chains: index rows keyed under the chain's head (choice a).
- `LocalCli` reads the whole environment; it writes only into a named project or at environment level, never without an explicit scope.
- v1 knowledge data is not migrated: the store starts empty for the knowledge graph (it was mostly interface findings).
- Fewer stories: four, one coder each (the removal of v1 split out after the devil's advocate).
- The graph index lives in the store's database, updated in the write's transaction, behind a foundation port; graph constraints are checked there (devil's advocate B4, B5; pilot, 2026-12-10).
- The agents setup and the knowledge screens stay broken until chantier 6 (no compatibility `assert` action).

## Stories
| Story | Content | Depends on |
|---|---|---|
| ST-120 model and validation | classes, relations, scope `(environment, project?)`, `by`, traces, facts in the store, single-fact validation, `R(c)` from the principal | chantier 1 (`Principal`) |
| ST-121 index and traversal | foundation port and store-kept index (`key`, `node`, `adj`), heads, graph constraints in the write's transaction, full-text on statements, algorithms 1, 2, 4, the three automata, `context_for` | ST-120 |
| ST-122 actions and questions | catalogue actions over v2, `Question` nodes, merge violations become Questions | ST-120, ST-121 |
| ST-123 removal of v1 | v1 knowledge code, actions, groups, v1 text index and facets, agents prompts and allowed actions, snapshots, old tests | ST-122 |

## Kept untouched in `crates/memory`
The project registry (`project.set/list/remove`) and membership (`membership.rs`, used by plan, forecast, pilot). They are not knowledge; the model references `Project` from this registry. Pilot groups go with v1: their only producer is the v1 reconcile.

## Out of scope (later chantiers)
- Interface: `Knowledge.tsx`, the questions screen and the agents setup (`setup.ts` publishes through `arbitre.memory.assert`) call v1 actions; they break until chantier 6, which rebuilds them on the v2 actions.
- `code.slice` and the prompt pack calling `context_for`: chantier 4.
- Promotion of a project node to the environment: no relation in the model yet; added when a use needs it.

## For the pilot at the end of the chantier
- ST-121 part 1: a local `supersedes` write that re-keys a chain already involved in a merged violation is refused as if the violation were new (SQLite collects the "before" set from the triples the write touches, not from the whole chain). Withdrawing a node, the tested way to resolve, works. Options: widen the "before" set to the re-keyed chain, or accept.
- ST-121 part 2: freshness reads the revision of the `concerns` triples written on the picked node itself; a `concerns` written on an older version of its `supersedes` chain is checked for existence only (`ponytail:` in `kg/context.rs`). Upgrade: rows carry the triple's real subject so its record can be read.
- ST-121 part 2: `kg-node` full-text entries share the id space of the v1 `knowledge` entries until ST-123 removes v1 (no collision expected: different id formats).
- ST-122: the v2 actions are named `arbitre.kg.*` (CLI `arbitre kg ...`) so they live beside the v1 `arbitre.memory.*` until ST-123 removes v1; the registry stays `arbitre.memory.project.*`. Revocable: rename to `arbitre.memory.*` after ST-123 if preferred.
- ST-122: the `<repo>` part of `sym:` and `file:` ids is the registry's repository entry, a local directory path; ids then differ between devices, which breaks sync of code anchors (v1 had the same). Options: a stable repository name in the registry, or the remote URL.
- ST-122: Questions from merges are raised when questions are listed, shown or answered (no merge hook in the CLI yet); `violations()` scans the graph, fine at that call rate.
- ST-122: the v1 `reads_all` flag (orchestrator / "my agent" reads every scope) is not carried to v2 reach: an agent reads its bound project and environment only, an unbound agent nothing. Decide whether "my agent" keeps a read-all principal.
- ST-122: `concept_name_active` scans the nodes (`ponytail:`); an index by `(scope, name)` when Concepts number in the thousands.
- ST-122: new refusal ids `kg_link_invalid` (malformed or unknown relation) and `kg_page_invalid` (bad search page).
- ST-123: `setup::KINDS` (convention, trap, finding, structure) is the setup page's payload and was left as is; the v2 classes are decision, finding, hypothesis, convention, question, concept (no `trap`, no `structure`). Decide the mapping when the setup page is redone (chantier 6).
- ST-123: stores that already exist keep inert v1 data: entries of `knowledge` / `item` records in the `index_knowledge_v1` table (not reachable from a kg scope) and the whole `index_facet_v1` table. No migration; a new `index_knowledge_v*` name would rebuild the text table if wanted.

## Pilot decisions on the end list (2026-12-11)
- Anchor ids: a stable repository **name** in the registry (default: the folder name, stored once; unique within the project); `sym:<name>:..`, `file:<name>:..`. Resolving a name to a local path stays the registry path for now.
- "My agent" (the v1 `reads_all` sessions) reads every scope of every environment and writes nothing.
- `supersedes` during a merged violation: fix (the "before" set covers the re-keyed chain).
- Freshness on an older version: fix (index rows carry their triple's record id; freshness reads every `concerns` row under the head).
- Names stay `arbitre.kg.*`. `setup::KINDS` deferred to chantier 6. A node search on Concept names later, when agents need it.
- Inert v1 index data: bump the text table to `index_knowledge_v2` (rebuilt from `kg-node` only) and drop `index_facet_v*` on open.
