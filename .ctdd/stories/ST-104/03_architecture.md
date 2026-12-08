# ST-104: architecture

No new module, type or port. Two touch points + doc, all existing:
- `crates/agents/src/triage.rs` (Full): `ALLOWED` gains two names; `prompt()` gains the check-first rule.
- `crates/cli/src/mcp/call.rs` (Full): only the catalogue test, which lists four names; no gate change.
- `docs/contract/ST-104.md`: contract note.

Reads go through the module registry as for any caller. The triager still has no built-in tool (`TOOLS == ""`) and runs `dontAsk` with exact rules (ST-96 mechanism keyed on `allow_rules()`: no change). Modules depend on the foundation only. Zones: `triage.rs` and `call.rs` stay Full (not listed in `zones.toml`).
