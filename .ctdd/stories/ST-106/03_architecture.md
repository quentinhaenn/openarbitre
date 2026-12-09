# ST-106: architecture

## What moves where
| From | To |
|---|---|
| `Context.caller: Option<String>` (`core/src/module.rs:60-68`) | `Context.principal: Principal`; `Principal` defined in `core/src/principal.rs` (new, `no_std`, 30 lines) |
| `cli/src/call.rs::caller()` (the one `ARBITRE_SESSION` reader, plus `mcp/call.rs:134`) | `Principal::from_env` in `cli/src/principal.rs`; the core type never reads the environment |
| `check_pilot` (`core/src/module.rs:196`) | stays in core, taking `&Principal` |
| default filling of `mcp/call.rs:~45-60` and the `conforms` calls of `main.rs`, `mcp/call.rs`, `serve/routes.rs:303`, `serve/gate.rs:348` | `cli/src/dispatch.rs` (new): `Dispatcher::call`; core keeps the pure part, `catalog::fill_defaults(&ActionDescriptor, Value) -> Result<Value, FillError>` |
| `call.rs::call` and `settle` | `dispatch.rs` (steps 5 and 6); `call.rs` becomes the module lookup used by the Dispatcher |
| `arbitre_forecast.rs:206`, `arbitre_pilot.rs:306` (modules called by hand with `caller: None`) | `Dispatcher::call` with `Principal::Pilot` / `LocalCli` as each already acts |

## Shape
`Dispatcher` is a struct holding `&Modules`, `&SqliteStore`, the clock; one method. No trait: one implementation. Surfaces build a `Principal` and pass the raw input; each maps `DispatchError` to its wording (RG-106-2.3). Readers of the old `caller` ask the Principal: `plan` (4 sites), `memory::reach` (+ `fresh.rs` only for the identity type, not its rule: chantier 3), `agents` wiring (`agents.rs`, `agents_exec.rs`, `agents_chantier.rs`, `agents_end.rs`, `agents_limit.rs`).

## Migration of call sites
1. Add `Principal`, keep `caller` one commit (both fields), so the tree compiles while sites move.
2. Surfaces build the Principal; modules read it.
3. Remove `caller`, run the grep of AC-2.

`Context { .. }` literals in tests (about 40) change mechanically; that is the bulk of the diff and carries no logic.

## Risk
`LocalCli` equals pilot for `plan` and `memory` (RG-106-3), so no behaviour change lands in this story; the tightening (CLI without a session no longer unlimited in memory, `/api/` vs `/api/pilot/`) is chantiers 3 and 5, now one match arm each.
