# ST-126: reading the graph: neighbours, inheritance and `context_for` (chantier 3, epic 3C)

Audit 2026-12-09 ch.3.1 point 3; Part III chantier 3 point 2 ("requête unifiée"). Needs ST-123 (symbol anchors) and ST-124 (cross edges); couples with `code.slice` (chantier 2) and the prompt pack (chantier 4).

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 3.1.3 `search` and `read` are flat | confirmed | `search_action` `arbitre_memory.rs:706-760` calls `ops::search_with(.., &project.scope(), ..)`: one scope; `read_with` `ops.rs:809-` returns `View { summary, scope, attestations, edges, trace }`: the note's own edges, no neighbour notes, no depth |
| "fermeture transitive d'impact via les dépendances du code" | by design elsewhere | code dependencies are `crates/codegraph`'s `code.impact` (chantier 2); memory only stores notes. `context_for` takes the symbols and files the caller got from codegraph, it does not compute the closure |

## Acceptance criteria
- AC-1 `arbitre.memory.read { id, hops? }`: `hops` 0 to 3, default 0 (output unchanged). With `hops >= 1` the view gains `neighbours: [{id, hops, via, direction, scope, statement}]`, breadth-first over active edges in both directions, at most 50, ordered by `(hops, id)`. Traversal stays inside `P` and `global:E`; from a global note it follows only edges whose other end is in `P` or `global:E` (never another project's note).
- AC-2 `arbitre.memory.search { inherit? }`: `inherit` default true for a project scope: results of `P` and `global:E`, each row carrying `scope`; no effect on a global scope. Paging stays stable over the merged list. A caller refused on `global:E` (ST-120 rules) gets `P` only, not an error.
- AC-3 `arbitre.memory.context_for { project, files?, symbols?, hops?, max_notes? }` returns `{notes: [{id, scope, kinds, statement, freshness, reason?, why}]}`: notes concerning an exact symbol, then a listed file or a file under a listed directory prefix, then their `hops` neighbours (default 1), then the global notes those notes link to by a cross edge. `why` is `symbol`, `file`, `neighbour` or `inherited`. Withdrawn notes excluded; `max_notes` default 20, hard cap 50; stable order `(why rank, id)`.
- AC-4 Same input twice gives the same output; no write.
