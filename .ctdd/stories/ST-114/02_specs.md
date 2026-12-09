# ST-114: specs (crosses codegraph and cli)

Actions of module `code`, all read only (`mutating` false), run in the current working directory's repository (same rule as `diff.check`, `crates/cli/src/wiring/diff.rs` `current_dir`). Output keys:

- `code.map { path_prefix? }` -> `{ text, files, truncated }`.
- `code.symbol { query }` -> `{ matches: [{ id, kind, file, line }] }`.
- `code.slice { symbols? , files?, depth? (default 1, max 2), max_bytes? (default 20000) }` -> `{ bodies, skeletons, callers, tests, notes, rules, truncated }`; exactly one of `symbols`/`files`.
- `code.impact { changed_symbols }` -> `{ symbols, files, tests, unknown }`.

Refusals (ids): `code_path_invalid` (absolute, `..`, or outside the repo), `code_symbol_unknown`, `code_input_invalid` (both or neither of `symbols`/`files`), `code_repo_unreadable`. Index cache path: the data directory of the store (`arbitre_dirs`), file `code-index.sqlite`; a cache failure is never an error.
Out of scope: pre-injecting the slice in an agent's launch prompt (chantier 4, router) and memory notes in `notes` (chantier 3).
