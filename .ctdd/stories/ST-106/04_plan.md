# ST-106: plan

One PR (or two if T-3 and T-4 are too wide to review: T-1..T-3, then T-4..T-5), zone Full (authorization, surfaces). Tests first (`docs/decisions/tests-first-coder.md`): owner session writes the skeleton and the red tests in their own commit; a fresh coder makes them green without touching a test; the owner checks `git diff --name-only <start>..HEAD`. Devil's advocate (Opus, effort medium) on this plan before the red tests. Scoped checks before pushing: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q` for `arbitre-core`, `arbitre-cli`, `arbitre-plan`, `arbitre-memory`, `arbitre-agents`; `npm test` in `crates/web/ui` for T-5.

## T-1 Principal (RG-106-1)
Files: `core/src/principal.rs` (new), `core/src/lib.rs`, `core/src/module.rs`, `cli/src/principal.rs` (new). Reuse: `Author`, `check_pilot`.
- Red (owner): `core/tests/module.rs` (author mapping, `is_pilot`, `session`, CASE-106-1/2 through `from_env` with an injected env reader, INV-106-1). Skeleton: type and `todo!()` constructors.
- Green (Haiku): the enum, accessors, `from_env`.

## T-2 Dispatcher and defaults (RG-106-2)
Files: `core/src/catalog.rs` (`fill_defaults`), `cli/src/dispatch.rs` (new). Reuse: the filling loop of `mcp/call.rs`, `call.rs::settle`, `conforms`.
- Red (owner): `core/tests/catalog.rs` (defaults: list, boolean, required string left missing, unknown key), `cli/tests/dispatch.rs` (CASE-106-3 to 7 on a real store: same raw input, same result for the three principals' paths; `UntrustedClient` write refused and store bytes unchanged).
- Green (Sonnet): `Dispatcher::call` assembling the six steps.

## T-3 Surfaces on the Dispatcher (RG-106-2.2, 2.3)
Files: `cli/src/main.rs`, `cli/src/mcp/call.rs`, `cli/src/serve/routes.rs`, `cli/src/serve/gate.rs`, `cli/src/wiring/arbitre_forecast.rs`, `cli/src/wiring/arbitre_pilot.rs`, `cli/src/call.rs`. Reuse: `Dispatcher`.
- Red (owner): existing surface tests stay as the regression net (`cli/tests/conformance.rs`, `mcp.rs`, `codes.rs`); add a source-level-free check by behaviour: HTTP, MCP and CLI return identical `Output` for 5 chosen actions (CASE-106-3/4/5 on HTTP in `serve` tests).
- Green (Sonnet): replace the three paths; error mapping per surface keeps today's ids (`codes.rs` must not change).

## T-4 Readers of `caller` (RG-106-3)
Files: `plan/src/{calendarsync,actions,lib}.rs`, `memory/src/reach.rs` and its callers in `cli/src/wiring/arbitre_memory*.rs`, `cli/src/wiring/agents*.rs`. Reuse: `Principal` accessors.
- Red (owner): one test per site naming `Pilot`, `LocalCli`, `AgentSession`, `UntrustedClient` (`plan/tests`, `memory` reach tests, `cli/tests/agents_session.rs`), expecting today's behaviour; the grep of AC-2 as a shell step in the PR body, not a test.
- Green (Haiku per file, batched): migrate readers, then delete `Context.caller`.

## T-5 Schemas 5.6 and the UI guard (RG-106-4)
Files: `plan/src/lib.rs` (`plan.capacity.show` input), `plan/src/dayplan.rs`, `crates/web/ui/src/**/*.test.ts` (new guard test), `cli/tests/ui_contract.rs` (new). Reuse: `useRead`/`st.run` call sites, `Catalog`, `conforms`.
- Red (owner): the UI-vs-catalogue test (CASE-106-8/9; if reading TS from Rust is too fragile, the UI test exports its call list as JSON and the Rust test checks it, decided at skeleton time); `plan` test for the new input (CASE-106-5).
- Green (Haiku): move `environment` to the input of `plan.capacity.show`.

## Close
Owner session: `07_review.md`, `docs/contract/ST-106.md` (Context field, capacity input, HTTP defaults), `state.json`, project card.
