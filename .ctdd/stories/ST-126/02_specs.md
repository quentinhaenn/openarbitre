# ST-126: specs (crosses memory, cli, codegraph consumer)

- RG-126-1 Pure `graph_read::neighbours(edges, start, allowed_scopes, hops, cap) -> Vec<Neighbour>` in `arbitre-memory`; no I/O.
- RG-126-2 Pure `context::select(notes, edges, query, max) -> Vec<Pick>` ranking `symbol < file < neighbour < inherited`.
- RG-126-3 The action reads locators only as text keys: `symbol:<repo>:<id>` and `<repo>:<path>`; it never calls codegraph. `code.slice` (chantier 2) and the prompt pack (chantier 4) call `arbitre.memory.context_for` through the Dispatcher with the symbols they computed.
- INV-126-1 No result ever names a note of another project or another environment.
- INV-126-2 Output size is bounded: 50 neighbours, 50 context notes.
