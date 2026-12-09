# ST-107: plan

One PR, zone Full (surfaces, authorization). Tests first (`tests-first-coder.md`): the owner writes skeleton and red tests in their own commit; the coder makes them green without touching a test; the owner checks `git diff --name-only <start>..HEAD`. Devil's advocate applied: `05_devil.md`. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-core`, `arbitre-cli`, `arbitre-plan`, `arbitre-memory`; once `cargo test -q --workspace --all-features`; `arbitre diff summarize`. No `npm test`: nothing under `crates/web/ui` changes.
Size: heavy for one coder run. If it runs long, split in two runs of the same PR: run A = T-1 and T-2, run B = T-3 (the owner checks the diff between runs).

## T-1 `fill_defaults` (RG-107-1)
Files: `core/src/catalog.rs`. Reuse: the filling loop of `mcp/call.rs`.
RED TESTS `core/tests/catalog.rs`: `fill_defaults_list` (CASE-107-1: `{}` gives `{"states":[]}`, given list unchanged), `fill_defaults_boolean` (CASE-107-2), `fill_defaults_leaves_required_string_missing` (CASE-107-3, `conforms` then fails `missing`), `fill_defaults_keeps_unknown_key` (CASE-107-4, `conforms` refuses it), `fill_defaults_non_object_is_error`. Green: move the loop, pure.

## T-2 `Dispatcher` (RG-107-2)
Files: `cli/src/dispatch.rs` (new), `cli/src/call.rs`. Reuse: `settle`, `conforms`, `check_pilot`.
RED TESTS `cli/tests/dispatch.rs` on a real store: `same_raw_input_same_output_all_principals_paths` (CASE-107-5: five chosen actions, `Pilot` path vs `Agent` path where allowed, equal `Output`), `output_mismatch_is_typed` (CASE-107-6), `pilot_only_refused_before_write` (CASE-107-7: `LocalCli` and `Agent{Some("s1")}`, store bytes unchanged), `usage_from_action_is_internal_error` (CASE-107-8), `untrusted_client_write_refused_no_store_change` (every `mutating` action: `principal_forbidden`, bytes unchanged), and the inter-module trio in `cli/tests/dispatch.rs`: `inner_call_inherits_agent_principal` (CASE-107-9), `inner_call_input_checked` (CASE-107-10), `inner_call_untrusted_write_refused` (CASE-107-11). Green: assemble the five steps.

## T-3 surfaces on the Dispatcher (AC-2..4)
Files: `cli/src/main.rs`, `cli/src/mcp/call.rs`, `cli/src/serve/routes.rs`, `cli/src/serve/gate.rs`, `cli/src/wiring/arbitre_forecast.rs`, `cli/src/wiring/arbitre_pilot.rs`, `cli/src/status_line.rs`, `cli/src/modules/foundation` (`Env::dispatcher`), `cli/src/call.rs`.
RED TESTS: `cli/tests/serve.rs::http_fills_omitted_list` (HTTP `arbitre.memory.search` without `states` succeeds; the same input on MCP gives equal data); the existing `cli/tests/conformance.rs`, `mcp.rs`, `codes.rs` stay as the regression net and `codes.rs` must not change. Green: replace the three paths, `status_line.rs:44`, and the inter-module hand calls (`arbitre_forecast::call`, `arbitre_pilot` execute) with `env.dispatcher()`; error mapping per surface keeps today's ids. Grep at the end: no `conforms(` or `.execute(` outside `dispatch.rs` and the module lookup.

## Close
`07_review.md`, `docs/contract/ST-107.md` (`fill_defaults`, HTTP defaults), `state.json`, project card.
