# ST-96 specs

- RG-96-1 (allow list): `setup::allow_rules() -> Vec<String>` = `mcp__arbitre__<a with '.'→'_'>` for each `a` in `ALLOWED`, in that order. 6 entries, exact, no wildcard. The MCP name comes from the one function the server uses for tool names (`crates/cli/src/mcp/tools.rs::tool_name`), the server key `arbitre` from `write_files`' `mcpServers`.
- RG-96-2 (settings): `write_files` takes `allow: &[String]`; empty adds no key, non-empty adds `"permissions": {"allow": [...]}`. `session_launch` paths pass `&[]`; a record of role `setup` passes `allow_rules()`; the role is checked at the single `write_files` call site, from the record. A confined session (`spec.tools.is_some()`) also gets `--permission-mode dontAsk` in `launch_args`, others keep `default`.
- RG-96-3 (no widening): the settings of a non-setup session are equal to the current ones (`env`, `statusLine`, optional `sandbox`); the existing test row 18 stays unchanged.
- RG-96-4 (one source for kinds): `setup::KINDS: [(&str, &str); 4]` = `(kind, class)`: `convention/convention`, `trap/trap`, `finding/finding`, `structure/file/component`. `knowledge_of` looks the kind up in it; `kind_unknown` otherwise (unchanged). The prompt gets `kind_list()` = `convention, trap, finding, structure` from it.
- RG-96-5 (prompt): it says: each knowledge item has `kind` one of the list (any other is dropped), `text`, `files`; it names only actions of `ALLOWED`; it says the project and repository are given, so no project listing. Every token matching `(arbitre|agents)\.[a-z.]+` in the prompt is in `ALLOWED`.
- RG-96-6 (gate untouched): `check_allowed`, `ALLOWED` and the `mcp/call.rs` gate are not modified.

Tests that can fail (wrong cases to try in the PR): dropping `Glob` from the rules; adding the rule to every session; a kind in the prompt missing from `KINDS`; renaming an action in the prompt to `arbitre.memory.project.list`.
