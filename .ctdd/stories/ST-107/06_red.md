# ST-107: skeleton and red tests

Skeleton:
- `arbitre_core::fill_defaults(&ActionDescriptor, Value) -> Result<Value, FillError>` and `FillError(String)` in `core/src/catalog.rs`; the stub returns `raw` unchanged (wrong on purpose).
- `cli/src/dispatch.rs`: `Dispatcher { modules, store, clock, author }`, `Dispatcher::call(&self, &Principal, name, raw) -> Result<Value, DispatchError>` is `todo!()`; `DispatchError { Unknown, Pilot, Fill, Input, Action }` and `into_action_error()` (the inner-call mapping) are real. `mod dispatch` is `#[allow(dead_code)]` until T-3 wires it.
- `Env::dispatcher()` in `cli/src/wiring/arbitre.rs` (same store, clock, author; the caller passes `env.principal`).
- Test-only foundation action `arbitre.test.relay` (`name`, optional `key`, required boolean `bad`): calls `env.dispatcher().call(&env.principal, name, {key, bogus if bad})` and returns the callee's `caller` and `key`. It stands for the forecast's inner call.
Compiles: `cargo build -p arbitre --all-features --tests`, `cargo test -p arbitre-core --all-features --test catalog`.

## Red (15 tests; each seen failing on the skeleton, and passing against a throwaway reference implementation that was then reverted)
| Test | Where | Failure seen |
| --- | --- | --- |
| `fill_defaults_list` | `core/tests/catalog.rs` | `Ok({})` instead of `{"states": []}` |
| `fill_defaults_boolean` | same | `Ok({})` instead of `{"all": false}` |
| `fill_defaults_keeps_unknown_key` | same | `zzz` kept but `states` not filled |
| `fill_defaults_non_object_is_error` | same | `Ok` for `Int`, list and string |
| `same_raw_input_same_output_all_principals_paths` (CASE-107-5, five actions, four principals) | `cli/src/dispatch_tests.rs` | `todo!()` |
| `input_is_checked_after_filling` (missing key, undeclared key, non-object, unknown name) | same | `todo!()` |
| `output_mismatch_is_typed` (CASE-107-6) | same | `todo!()` |
| `pilot_only_refused_before_write` (CASE-107-7, `fake-a.approve`, log unchanged; the pilot's own call writes) | same | `todo!()` |
| `usage_from_action_is_internal_error` (CASE-107-8, through `test.relay`) | same | `todo!()` |
| `untrusted_client_write_refused_no_store_change` (every mutating action, `{}`: `pilot_only` if pilot-only else `principal_forbidden`) | same | `todo!()` |
| `inner_call_inherits_agent_principal` (CASE-107-9, `test.caller` sees `s1`; `LocalCli` sees nothing) | same | `todo!()` |
| `inner_call_input_checked` (CASE-107-10, `test.write` with a bogus key: not executed, log unchanged) | same | `todo!()` |
| `inner_call_untrusted_write_refused` (CASE-107-11, `principal_forbidden`, log unchanged) | same | `todo!()` |
| `forecast_capacity_call_passes_the_dispatcher` (scope note of `05_devil.md`: `plan.capacity.show` with `environment` personal is `Ok`, `mon` is 0; no environment stays `Ok`; `zzz` is `Input`) | same | `todo!()`; with the Dispatcher alone it is `Input(undeclared key "environment")` |
| `http_fills_omitted_list` (HTTP `arbitre.test.echo` `{"text":"a"}` gives 200 and the data of MCP) | `cli/tests/serve.rs` | status 400 `input_invalid` today |

## Pins (green before and after; they hold the coder back from over-filling)
- `core/tests/catalog.rs::fill_defaults_leaves_required_string_missing` (CASE-107-3: a required string stays missing, `conforms` says `missing key "question"`).
- Every existing test, in particular `cli/tests/conformance.rs`, `mcp.rs`, `codes.rs`, `serve.rs`, `pilot_only.rs`, and the forecast unit tests in `cli/src/wiring/arbitre_forecast_tests.rs`.
Wrong case to try for the pin: fill a required string with `""`.

## Deviations from `04_plan.md` and the pilot's note
- The Dispatcher tests are unit tests in `cli/src/dispatch_tests.rs` (`#[cfg(all(test, feature = "test-actions"))]`), not `cli/tests/dispatch.rs`: `arbitre` is a binary crate, an integration test cannot call `Dispatcher`. Precedent: `call_tests.rs`.
- `http_fills_omitted_list` uses `arbitre.test.echo` (required `flag` and `tag`), not `arbitre.memory.search`: the 5.6 input fixes stay in chantier 5.
- `fill_defaults` fills lists and booleans only. The catalogue refuses an optional boolean or list in an input (`catalog_invalid`), so "required" and "any" are the same set; no test on the optional case.
- The three inter-module tests go through `arbitre.test.relay`, not `arbitre.forecast`: the forecast's inner calls show no principal. The forecast stays covered by its own unit tests, which run on `execute` and will run through the Dispatcher after T-3, and by `forecast_capacity_call_passes_the_dispatcher`.
- The architecture's "`arbitre_pilot.rs:306` hand call" is a test fixture; the only hand call to move is `arbitre_forecast.rs::call`.
- An inner usage error of the callee becomes `internal_error` at the outer Dispatcher (step 5); an inner refusal (`principal_forbidden`) keeps its id.
