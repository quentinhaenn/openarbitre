# ST-96 architecture

All logic in `arbitre-agents::setup` (pure): `KINDS`, `kind_list`, `allow_rules`, prompt text. The wiring only passes `allow_rules()` into the settings JSON. The `mcp__arbitre__` prefix is built in `setup.rs`; `arbitre-agents` cannot depend on the cli, so `allow_rules` replicates `tool_name` (`replace('.', "_")`), and a cli test asserts each rule equals `format!("mcp__arbitre__{}", mcp::tools::tool_name(a))` for every action of `ALLOWED` (checked against the real function, no drift).

Why a settings allow list and not `--permission-mode`: the mode is shared by every role; the list is exact and per session. The server-side gate (`setup_forbidden`) stays the real confinement; the list only removes prompts for calls the gate would accept anyway.

Open question: does Claude Code `--bg` honour `permissions.allow` of a `--settings` file with `--setting-sources project`? Measured in T-3 (live test, by hand).
