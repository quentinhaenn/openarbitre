# ST-104: architecture

No new module, type or port. Three touch points, all existing:
- `crates/agents/src/triage.rs` (Full): `ALLOWED` gains two names; `prompt()` gains the check-first rule; a pure `check_repo(session_repo, requested)` helper for D-3.
- `crates/cli/src/mcp/call.rs` (Full): the gate calls `check_repo` for `agents.progress.list` when the proven role is the triager; the catalogue test lists four names. The session's repository comes from the session record the gate already reads for the role.
- `docs/contract/ST-104.md`: contract note.

Reads go through the module registry as for any caller. The triager still has no built-in tool (`TOOLS == ""`) and runs `dontAsk` with exact rules (ST-96 mechanism keyed on `allow_rules()`: no change). Modules depend on the foundation only. Zones: `triage.rs` and `call.rs` stay Full (not listed in `zones.toml`).
