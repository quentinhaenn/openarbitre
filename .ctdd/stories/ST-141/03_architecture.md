# ST-141: architecture

| From | To |
|---|---|
| `terminal.rs:225-232` strips every `ARBITRE_*` | strips, then sets `ARBITRE_PILOT_TERMINAL` from `Ctx` |
| `serve::routes::Ctx` | gains `terminal_token: String`; `Ctx::new` draws it (`getrandom`, already a dependency); `serve/mod.rs` writes and removes the digest file |
| `cli/src/call.rs::principal_of` (chantiers 1 and 4) | adds the token branch; reads the digest file beside the store (`store::path`) |
| `memory/src/reach.rs::allowed` (chantier 3: `Principal`) | `LocalCli` arm refuses; `Pilot` arm allows |
| `wiring/agents_orchestrator.rs:343-352` `orchestrator_thread` | allows on `ctx.principal.is_pilot()` or the proven orchestrator, refuses the rest |
| `main.rs:117`, `mcp/call.rs:117` `check_pilot` | CLI entry passes a surface flag so `pilot_only` is refused for `Pilot` too |

Crates: cli, memory. The memory crate keeps no I/O; the file read stays in `cli`. `ponytail:` the token is per serve run and per device (not in the journal); a second serve on the same store overwrites the file.
