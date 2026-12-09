# ST-105: architecture

| From | To |
|---|---|
| `Context.caller: Option<String>` (`core/src/module.rs:67`) | `Context.principal: Principal`; type in `core/src/principal.rs` (new, `no_std`, about 30 lines), exported from `core/src/lib.rs` |
| `check_pilot(action, Author)` (`module.rs:196`) | `check_pilot(action, &Principal)` (also refuses `UntrustedClient` any `mutating` action); callers: `cli/src/main.rs`, `cli/src/mcp/call.rs` (`run`), `serve` |
| `cli/src/call.rs::caller()` (env reader) | stays the one env reader; `principal_of` sits next to it; `Env` (`cli/src/modules/foundation`) swaps its test-only `caller` for a non-gated `principal` |
| `crate::call::caller()` in `arbitre_memory.rs:342,365,549` and `mcp/call.rs:134` | `env.principal.session()`; `setup_gate` takes `&Principal` |

One commit for the `Context` field swap (about 60 sites, tests included): no two-field intermediate step. `memory/src/reach.rs` is unchanged (it takes `Option<&Scope>`, derived from a proven session). No new dependency.
