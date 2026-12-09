# ST-107: architecture

| From | To |
|---|---|
| default filling of `mcp/call.rs:~45-60` | `core/src/catalog.rs::fill_defaults` (pure) |
| `conforms` calls in `cli/src/main.rs`, `mcp/call.rs`, `serve/routes.rs:303`, `serve/gate.rs:348` | `cli/src/dispatch.rs` (new): `Dispatcher::call` |
| `call.rs::call` and `settle` | steps 4 and 5 of `dispatch.rs`; `call.rs` keeps the module lookup |
| `arbitre_forecast.rs:206` `call(env, name, input)` and `arbitre_pilot.rs:306` (modules called by hand with `caller: None`) | `env.dispatcher().call(&env.principal, ..)`: the inner call inherits the outer principal |

`Dispatcher` is a struct holding `&Modules`, `&SqliteStore`, the clock; one method, no trait (one implementation). Surfaces build the `Principal` (ST-105) and pass the raw input. No new dependency.
