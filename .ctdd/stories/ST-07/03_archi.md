# Architectural framing: ST-07, The assistant acts through MCP

Sources: `02_specs.md`, `01_story.md`, `.ctdd/cadre/03_archi.md` (incl. "Extension du 2026-12-05", A-7), spikes S5 and S7, code at `0bc8d33`. Descriptive: the plan decides the how.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/core` (`catalog`, `error`, `module`, `value`) | descriptors, `input_json_schema`, `conforms`, `decode`/`encode`, `document`, `check_pilot`, `Context.caller` | consumed as is; `input_json_schema` already says "handed to MCP as is, ST-07" | none (frozen) |
| `crates/cli/src/main.rs` | pre-scan, catalogue, `execute` (pilot check, store, signals, dispatch, `settle`), `finish` | the dispatch core must be callable by two surfaces | **extract** `dispatch` (author, caller, input `Value`) from `execute`; CLI behaviour unchanged |
| `crates/cli/src/mcp/` (**new**) | the MCP surface | tool derivation, argument decoding, call, server | create |
| `crates/cli/src/modules.rs`, `wiring/arbitre.rs` | build registry, foundation dispatcher | consumed | none |
| `crates/cli/tests/support/surfaces/` | `Surface` registry | `mcp.rs` + one line in `all()` | extend (the documented point of extension) |
| `Cargo.toml` (root), `docs/decisions/ST-01-dependencies.md`, `crates/cli/Cargo.toml` | dependency declarations | `rmcp`, `tokio` | **foundation amendment** |
| `CONTRIBUTING.md`, README | docs | `arbitre mcp`, tool names, identity, glossary rows | extend |
| `scripts/lib/graph.py` | crate edge table | no new crate: no change | none |

```
crates/cli/src/mcp/mod.rs      entry `run(store_flag) -> exit code`; runtime + stdio serve
crates/cli/src/mcp/tools.rs    pure: tool name rule, catalogue -> tool list, name -> action
crates/cli/src/mcp/call.rs     arguments -> Value (defaults, conforms) -> dispatch -> result document
crates/cli/src/mcp/server.rs   hand-written JSON-RPC 2.0 loop on serde_json (initialize, notifications/initialized, tools/list, tools/call, ping)
crates/cli/tests/mcp.rs        acceptance through the spawned binary, hand-written stdio client
crates/cli/tests/support/surfaces/mcp.rs   Surface impl for check 7
```

## Existing patterns to respect

| Pattern | Where | Notes |
|---|---|---|
| Interfaces only wire; logic in one place | AGENTS.md; `main.rs::execute` | MCP and CLI share one dispatch; no action logic in `mcp/` |
| Catalogue-derived surfaces | `cli::command` filters `!pilot_only` | MCP applies the same filter from the same `Catalog` |
| Per-request state read | `locate` + `foundation::enabled` | MCP rebuilds `modules::catalog(.., enabled)` per request |
| `settle` and `finish`/`document` | `main.rs` | result documents are built once; MCP wraps `encode(document(..))` |
| Reserved words | `RESERVED_WORDS` (`mcp`), `pre_scan.first_word` | `first_word == "mcp"` before `cli::command` |
| Surface registry for conformance | `tests/support/surfaces/mod.rs`, CONTRIBUTING "Adding a surface" | `actions()` reads what the user sees (`tools/list`) |
| Single-poll store futures | `store::block_on` | no await point inside a call: calls are serial |
| `ponytail:` comment for a shortcut with a ceiling | AGENTS.md | no outputSchema, no list-changed notification |

## Interfaces

New (internal to `arbitre`, not frozen contract):

```
mcp::tools::tool_name(action_name) -> String           // '.' -> '_'
mcp::tools::action_of(catalog_all, tool_name) -> Option<&ActionDescriptor>   // inverse via the full build catalogue
mcp::tools::listed(catalog) -> Vec<&ActionDescriptor>  // !pilot_only
mcp::call::arguments(action, JsonObject?) -> Result<Value, ActionError>      // usage errors, defaults for bool/list
main::dispatch(action, input: Value, author, caller: Option<String>, modules, store) -> Outcome   // extracted, shared
main::execute (CLI) = check_pilot(CliUser) + open store + signals + dispatch(.. CliUser ..)
mcp::call::call(name, args, ctx) -> Result<CallOutcome, ProtocolError>
```

Existing, extended: `Surface` implementation `Mcp` (test support), registered in `all()`.

Protocol mapping (server.rs): `initialize` -> name `arbitre`, version, `tools` capability (listChanged false); `tools/list` -> `listed` of the current catalogue, each `Tool::new(name, summary, input_json_schema as JsonObject)` with `readOnlyHint = !mutating`; `tools/call` -> document as `structuredContent` + text, `isError = !ok`; unknown tool -> `ErrorData::invalid_params`.

The JSON bridge: `Value` <-> `serde_json` through `encode`/`decode` (strings), so no hand-written converter; floats and null are rejected by `decode` (`invalid_value`). `serde_json` moves from dev- to normal dependency of `arbitre` (already in the workspace table; ST-35 does the same, rebase-only collision).

## DDD classification

| Component | Zone | Rigour |
|---|---|---|
| `mcp/tools.rs`, `mcp/call.rs` (name rule, derivation, argument checking, result mapping) | Supporting | Std (threshold 70 %; mutation suspended this sprint, catch-up later) |
| `mcp/server.rs`, `mcp/mod.rs` (SDK glue, runtime) | Generic (transport) | Gen (not mutated) |
| `main.rs` extraction | existing zone, unchanged | no lowering of the zone (judge) |
| `tests/support/surfaces/mcp.rs` | test support | n/a |

## Dependencies

### Internal
| Dependency | Type | Coupling |
|---|---|---|
| `arbitre-core` catalogue, `check_pilot`, `conforms`, `decode`, `document` | sync | consumed through the frozen contract |
| `modules`, `store`, `signals` (not used), `foundation::{execute, enabled}` | sync | via the extracted `dispatch` |

### External (amended 2026-12-05, Q-ST07-2 b: no `rmcp`, no `tokio`; only `serde_json` moves to a normal dependency; the rows below are superseded)
| Dependency | Version / features | Risk |
|---|---|---|
| `rmcp` | `=3.8.0`, `default-features = false`, `server`, `transport-io`, `local` | major-version churn about every two quarters (exact pin, small surface: `get_info`, `list_tools`, `call_tool`); pulls `chrono`, `schemars`, `futures`, ~53 crates (S5) |
| `tokio` | 1.54.1, `rt`, `macros`, `io-std` (current-thread + `LocalSet`) | none new; already named in the dependency table |

CI check to run at the skeleton: `30-st01-graph.sh`. `tokio` is forbidden only in the browser list (`arbitre-core`, `arbitre-plan`); `chrono` only with feature `clock` in that list. Neither is in the `arbitre` binary's scope, so both pass; to confirm on the first `cargo tree`.

## Constraints and limits

- **Frozen contract**: no change to `ActionDescriptor`, `Context`, `Surface`; `Surface` gets one implementation. `mcp` is already reserved; no new error id (the ids are the CLI's).
- **`Send`**: the store is not `Send`; `rmcp` feature `local` removes the bound and excludes the HTTP server transport (accepted: stdio only).
- **Concurrency (superseded by Q-ST07-2 b: one synchronous loop, in-order by construction)**: requests are spawned as local tasks by `rmcp`; an action never awaits, so one task runs to completion before the next starts. The one await point of a request is reading it. Do not add an `.await` inside `call` (comment in place).
- **Per-request store**: opened per call like one CLI command (busy-database handling is the store's); a long-lived handle would hold the file across calls and would not see the CLI's writes ordering the same way.
- **Panics**: `catch_unwind` around each call; a panic must not unwind into the SDK task.
- **stdout**: protocol frames only; nothing in the crate prints on stdout during `mcp` (the CLI `finish` is not used).
- **Collisions**: `crates/cli/Cargo.toml` (one line each: rmcp, tokio, serde_json move), `main.rs` (extraction), `tests/support/surfaces/mod.rs` (one line); lane F alone writes `tests/support/`; `Cargo.lock` taken from `main` on conflict.
- **Not done here**: per-session `--mcp-config` writing (ST-38a), session verification, outputSchema.

## Anti-patterns detected

| Anti-pattern | Where | Impact | Recommendation |
|---|---|---|---|
| `execute` mixes CLI-only steps (pilot check, signals) with dispatch | `main.rs` | MCP would copy it | extract `dispatch`, keep the CLI steps in `execute` (blocking only for DRY) |
| `Located`/`locate` are CLI-shaped | `main.rs` | MCP needs the same store location and enabled read per request | reuse `locate` and `store::open`; no new helper |
| `ponytail:` MCP serves one client over one process | n/a | none | by design |
