# ST-107: one Dispatcher for every surface (chantier 1, story 3 of 4)

Epic: `.ctdd/cadre/refonte-ch1-epics.md`. Needs ST-105 merged (`Principal`). Rust only: nothing under `crates/web/ui`.

## Need (pilot, audit 2026-12-09 chapter 1, "Unified Dispatcher": confirmed)
The call path exists three times: CLI `cli/src/main.rs:117-135`, MCP `cli/src/mcp/call.rs:63,113-121`, HTTP `cli/src/serve/routes.rs:303-307`, plus `arbitre_forecast.rs:206` and `arbitre_pilot.rs:306` calling modules by hand. Only MCP and CLI fill omitted lists and booleans (`mcp/call.rs:~45-60`); HTTP does not, so the same raw input gives different results by surface.

## Acceptance criteria
- AC-1 One `Dispatcher::call(principal, action, raw_input)` does, in this order: pilot-only check, `fill_defaults`, `conforms` of the input, execution, `conforms` of the output (`call.rs::settle`; `Usage` from an action becomes `internal_error`).
- AC-2 CLI, MCP, HTTP and the inter-module calls (`arbitre_forecast.rs:206`, `arbitre_pilot.rs:306`, any other action calling a module's action) call it; none of them calls `conforms` or `module.execute` itself.
- AC-2b An inter-module call goes through the whole pipeline (pilot check, `fill_defaults`, `conforms` in and out) with the principal of the outer call, not a fixed one; a test proves it.
- AC-3 The same raw input gives the same `Output` on CLI, MCP and HTTP.
- AC-4 Each surface keeps its own error wording (`codes.rs` unchanged): CLI and MCP `missing_option`/`unknown_option`/`invalid_value`, HTTP `input_invalid`; the Dispatcher returns a typed failure.
- AC-5 `fill_defaults` is pure and lives in core.

## Consequence to know
HTTP now fills omitted lists and booleans like CLI and MCP, since all share one path. That is the unification, not the audit 5.6 input fixes, which are deferred (see the epic).

## Contract change (thawed until v2)
`catalog::fill_defaults(&ActionDescriptor, Value) -> Result<Value, FillError>` added to core. HTTP requests that omitted a required list or boolean now succeed. No stored format changes.

## Tasks
T-1 `fill_defaults`, T-2 `Dispatcher`, T-3 surfaces on it. See `04_plan.md`.

## Out of scope
Deferred by the pilot: audit 5.6 input fixes (`plan.capacity.show`, `memory.search` states, `memory.answer`) to chantier 5; the UI-input guard to chantier 6. Also: HTTP route split, Touch ID, `gate.rs`, `setup_gate`/`triage_gate` inside the Dispatcher (chantiers 4 and 5).
