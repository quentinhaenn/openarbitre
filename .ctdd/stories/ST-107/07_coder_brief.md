# ST-107: coder brief (self-contained)

Make the red tests of `06_red.md` green. Read only this file, the skeleton and the tests. Work in this worktree only; no push, no PR, no commit of a test change. Package names: `arbitre-core`, `arbitre-plan`, and `arbitre` (the CLI, `crates/cli`; NOT `arbitre-cli`).

## Split: two coder runs, same PR
- Run A = T-1 and T-2 and the `plan.capacity.show` declaration (small: core, `dispatch.rs`, `call.rs`, plan). The owner checks the diff, then
- Run B = T-3 (surfaces and the forecast on the Dispatcher). A fresh agent: it reads the Dispatcher from Run A.
Run each with its own list below; the owner records the start commit before each.

## Rule: never edit a test
No file under `crates/*/tests/`, no `*_tests.rs`, no `#[cfg(test)] mod tests` block (also the ones inside `mcp/call.rs`, `call.rs`, `serve/*`, `wiring/*`) changes. A test you think is wrong: STOP, do not touch it, report the test name and the reason. The owner fixes it in its own commit. A existing test that your change breaks is a signal to change your code, not the test.

## Tests to turn green
Run A:
- `core/tests/catalog.rs`: `fill_defaults_list`, `fill_defaults_boolean`, `fill_defaults_keeps_unknown_key`, `fill_defaults_non_object_is_error`.
- `cli/src/dispatch_tests.rs` (`cargo test -p arbitre --all-features --bin arbitre dispatch`): `same_raw_input_same_output_all_principals_paths`, `input_is_checked_after_filling`, `output_mismatch_is_typed`, `pilot_only_refused_before_write`, `usage_from_action_is_internal_error`, `untrusted_client_write_refused_no_store_change`, `inner_call_inherits_agent_principal`, `inner_call_input_checked`, `inner_call_untrusted_write_refused`, `forecast_capacity_call_passes_the_dispatcher`.
Run B:
- `cli/tests/serve.rs`: `http_fills_omitted_list`.
- Regression net, must stay green and unedited: `cli/tests/{conformance,mcp,codes,serve,pilot_only,output,usage}.rs`, the inline tests of `mcp/call.rs`, `call.rs`, `serve/*`, and the forecast unit tests (`wiring/arbitre_forecast_tests.rs`, which will now run through the Dispatcher).
- Pin (green before and after): `core/tests/catalog.rs::fill_defaults_leaves_required_string_missing`.

## State of the tree (skeleton commit)
- `arbitre_core::fill_defaults(&ActionDescriptor, Value) -> Result<Value, FillError>` returns `raw` unchanged (`core/src/catalog.rs`); `FillError(pub String)`.
- `cli/src/dispatch.rs`: `Dispatcher { modules, store, clock, author }` with `call(&self, &Principal, name, raw) -> Result<Value, DispatchError>` = `todo!()`; `DispatchError { Unknown(String), Pilot(ActionError), Fill(FillError), Input(String), Action(ActionError) }`; `DispatchError::into_action_error()` (inner-call mapping: `Unknown` usage `unknown_action`, `Fill` and `Input` usage `input_invalid`, `Pilot` and `Action` as is). `mod dispatch` carries `#[allow(dead_code)]`: remove it in Run B once every item is used.
- `Env::dispatcher()` in `cli/src/wiring/arbitre.rs` is done (also `#[allow(dead_code)]`, remove in Run B).
- Test-only action `arbitre.test.relay` (`wiring/arbitre_test.rs`) is done; do not change it.

## The change, per site
### Run A
1. `core/src/catalog.rs` `fill_defaults`: `raw` not an object gives `FillError("input must be an object")`. Else, for each property of `action.input` (an object schema) absent from the map: `Schema::Boolean` inserts `Value::Bool(false)`, `Schema::List(_)` inserts `Value::List(vec![])`; nothing else is added or removed (a required string stays missing, an undeclared key stays). The catalogue refuses optional booleans and lists, so no `required` test is needed. This is the loop of `cli/src/mcp/call.rs::arguments` (lines ~45-60), moved; leave `arguments` as it is until Run B.
2. `cli/src/call.rs`: split `call` in two. `pub(crate) fn execute(action, input, author, principal, modules, store, clock) -> Outcome` does today's body (foundation `Env`, or module `Context`, with the given `principal` instead of `principal_of(author, caller())`) AND `settle`. Keep `settle` and its inline test as they are. `call(action, input, author, modules, store)` stays with its signature (injected in `serve`, used by `refresh.rs`, `status_line.rs`): it builds a `Dispatcher { author, .. }` with `principal_of(author, caller())`, runs `dispatcher.call(&principal, &action.name, input)`, and maps the error with `into_action_error` (Run B refines the per-surface ids).
3. `cli/src/dispatch.rs` `Dispatcher::call`, five steps in this order:
   (1) find `name` in `modules::catalog(self.modules, |_| true)`, else `Unknown(name)`; `check_principal(action, principal)` gives `Pilot(e)`;
   (2) `fill_defaults` gives `Fill`;
   (3) `conforms(&action.input, &input)` gives `Input(message)`;
   (4) `call::execute(..)` with `principal.clone()`, `self.author`, `self.clock`;
   (5) the settled outcome: `Err(e)` becomes `Action(e)` (`settle` already makes `output_mismatch` and `internal_error`).
4. `plan/src/lib.rs`: `plan.capacity.show` declares its input as `vec![dayplan::environment_prop()]` (optional, enum `employer`/`personal`); make `environment_prop` in `plan/src/dayplan.rs` `pub(crate)`. Nothing else in plan.

### Run B
5. `cli/src/wiring/arbitre_forecast.rs::call` (line ~206): the body becomes `env.dispatcher().call(&env.principal, name, input).map_err(DispatchError::into_action_error)`; drop the hand-built `Context`, the `get`, the principal `match`. Unused imports go.
6. `cli/src/main.rs::execute` and `run`: the `check_principal` calls go (the Dispatcher does step 1 in `execute`'s `call::call`). EXCEPT the pre-parse refusal at `run` (`pilot_called`, before clap parsing: a pilot-only action is refused before the store is opened, `tests/pilot_only.rs`): keep that one, it is the CLI's early exit, and say so in a one-line comment.
7. `cli/src/mcp/call.rs`: `arguments` keeps its signature and every id (`unknown_option`, `missing_option`, `invalid_value`; inline tests pin it) but calls `arbitre_core::fill_defaults` instead of its own loop. `run`: drop `check_principal` (Dispatcher) and keep `setup_gate`; the call goes through `call::call` (already the Dispatcher after Run A).
8. `cli/src/serve/routes.rs` (~line 303): before the existing `conforms`, `fill_defaults` the input (a `FillError` is the same 400 `input_invalid`). This is the HTTP fix of `http_fills_omitted_list`. The existing `conforms` there and in `serve/gate.rs:348` may stay where an injected `call` double (inline tests) needs the 400 before the call; every one that stays gets a one-line comment naming the reason.
9. `cli/src/status_line.rs:44`, `serve/refresh.rs`: no change if they go through `call::call`; check they still do.
10. `cli/src/wiring/arbitre.rs` and `main.rs`: remove the two `#[allow(dead_code)]`; no unused item left.
11. Ids on every surface stay as today (`codes.rs` untouched and green). Per-surface mapping of `DispatchError`: CLI and HTTP: `Pilot`/`Action` as is, `Input` and `Fill` usage `input_invalid`; MCP: `Input` usage `invalid_value`. Do it in `call.rs` or at the site, whichever needs the fewest lines.
12. End: `rg 'conforms\(|\.execute\(' crates/cli/src` lists only `dispatch.rs`, the module lookup in `call.rs`, `mcp/call.rs::arguments`, the `routes.rs`/`gate.rs` ones with a comment, and test code. Put the output in the report.

## Files allowed
Run A: `core/src/catalog.rs`, `cli/src/dispatch.rs`, `cli/src/call.rs`, `plan/src/lib.rs`, `plan/src/dayplan.rs`.
Run B: `cli/src/main.rs`, `cli/src/mcp/call.rs`, `cli/src/serve/routes.rs`, `cli/src/serve/gate.rs`, `cli/src/status_line.rs`, `cli/src/call.rs`, `cli/src/dispatch.rs`, `cli/src/wiring/arbitre.rs`, `cli/src/wiring/arbitre_forecast.rs`.
Nothing else. If a green needs another file, stop and report.

## Checks (touched crates only; the main session runs the whole workspace)
- `cargo fmt --check`
- `cargo clippy -p arbitre-core -p arbitre-plan -p arbitre --all-targets --all-features -- -D warnings`
- `cargo test -q -p arbitre-core --all-features`, then `-p arbitre-plan`, then `-p arbitre` with `--no-fail-fast` (long, run it once), each `--all-features`. Not `--workspace`.
- `git diff --name-only <start>..HEAD` must list no test file (`tests/`, `*_tests.rs`); the owner checks it too. Put the output in your report.
- One wrong case tried per run: invert a step (e.g. run `fill_defaults` after `conforms`, or skip `check_principal` for `UntrustedClient`), watch a test fail, say which.
- Comments: one line saying what, no history (`AGENTS.md`).
