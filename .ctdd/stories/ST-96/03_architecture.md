# ST-96 architecture

All logic in `arbitre-agents::setup` (pure): `KINDS`, `kind_list`, `allow_rules`, prompt text. The wiring only passes `allow_rules()` into the settings JSON. The `mcp__arbitre__` prefix is built in `setup.rs`; `arbitre-agents` cannot depend on the cli, so `allow_rules` replicates `tool_name` (`replace('.', "_")`), and a cli test asserts each rule equals `format!("mcp__{server}__{}", mcp::tools::tool_name(a))` for every action of `ALLOWED`, with `server` the `mcpServers` key of the written `mcp.json` (no drift).

Why a settings allow list plus `dontAsk`: the allow list removes the prompt for the 6 tools; `dontAsk` (setup only, `spec.tools.is_some()` in `launch_args`) refuses anything else at once instead of asking a question no UI can answer. The server-side gate (`setup_forbidden`) stays the real confinement.

`--restricted` ignores the user, project and local settings files (managed settings and `--settings` still apply), so a scanned repo's `.claude` cannot add rules.

Measured in T-0 (claude 2.1.339, `--bg`, `--settings` with `permissions.allow`, `dontAsk`): the allowed MCP tool ran with no prompt; a non-allowed one was refused at once.
