# ST-148: architecture

| From | To |
|---|---|
| `sources/src/forge.rs` `Gh` implements `Forge` with `read` on `Auth::Ambient` (`:159`) | adds `AccountForge`; `Gh::read` is removed from production use (kept for the `gh` argument tests) |
| `cli/src/wiring/sources.rs:121` one `Gh` for all | `run` takes a lookup `environment -> Option<impl Forge>`; objects grouped before `select` |
| `cli/src/wiring/prs.rs:225-253` `login_of`, `token` | a small shared helper `account_token(view, env)` exposed `pub(super)`, used by `prs` and `sources` |
| `cli/src/serve/routes.rs:36,51` `Ctx.forge: Box<dyn Forge>` | `Ctx.forge_for` |
| `cli/src/serve/gate.rs:142-156` `fresh(ctx, g, seen)` | takes the gesture's environment from the card (`Gesture.environment`, read from `agents.gesture.show`'s `project`, resolved to an environment through `owner`) |

Crates: sources, cli. `arbitre-sources` keeps no knowledge of environments: the lookup is a closure.
