# ST-109: coder brief

Goal: make `06_red.md`'s red tests green; touch no test except the edits authorised below. Read only the files named here. Package `arbitre`; checks: `cargo fmt --check`, `cargo clippy -p arbitre --all-targets --all-features -- -D warnings`, `cargo test -q -p arbitre --all-features`.

## Changes

1. `crates/cli/src/dispatch.rs`
   - `refuse(action, principal)`: `check_principal` and nothing else (the only call site of it in the crate).
   - `prepare(modules, principal, name, input)`: find the action in `modules::catalog(modules, |_| true)` (`UnknownAction`), `refuse` (`Refused`), `fill_defaults` (`NotObject(msg)`), `conforms`. Map the `conforms` message to `Input { kind, field, message }`: `undeclared key "x"` -> `UnknownKey`, `missing key "x"` -> `MissingKey`, `<name>: ...` -> `InvalidValue` with field = `<name>`; any other message -> `InvalidValue`, empty field. Keep `message` identical to today's `conforms` / `FillError` text.
   - `impl From<PrepareError> for DispatchError`: `UnknownAction` -> `Unknown`, `Refused` -> `Pilot`, `NotObject` -> `Fill`, `Input` -> `Input(message)`. `Dispatcher::call` becomes `prepare`-then-`execute` (it already holds the catalogue: share the code, do not run the steps twice). `DispatchError` itself does not change.
2. `crates/cli/src/serve/routes.rs`: delete `fill_defaults` + `conforms` before `call` (and their imports); `call::call` validates. Leave the `pilot_only` -> `presence_required` check (row 7, ST-140).
3. `crates/cli/src/serve/gate.rs`: replace `conforms` by `dispatch::prepare(run.modules, &Principal::Pilot, &action.name, input)`, mapped by `DispatchError::from(..).into_action_error()`; it runs first, before `read_card`, `grant`, `minutes_ok`. Use the filled value it returns as `input`.
4. `crates/cli/src/mcp/call.rs`: `arguments` keeps only JSON decoding and the object check; it validates nothing. Call `prepare` (the agent principal) and map `UnknownKey` -> `unknown_option`, `MissingKey` -> `missing_option`, `InvalidValue` / `NotObject` -> `invalid_value`, `Refused` -> its error. Messages as today. The early principal check in `run` becomes `dispatch::refuse(action, &principal)`, same position (before store open and `setup_gate`). No `check_principal` import left.
5. `crates/cli/src/main.rs`: `execute`: delete the `check_principal` line. `run`'s early exit calls `dispatch::refuse` instead of `check_principal`; keep `pilot_called`.
6. Nothing else: no change in `core`, no new dependency.

## Test edits authorised (the only ones)

- `crates/cli/src/mcp/call.rs` unit tests `invalid_arguments_have_exact_ids`, `absent_arguments_are_an_empty_object`, `absent_bool_and_list_take_the_bare_command_defaults`, `full_input_passes_unchanged`: rewrite onto the new MCP entry (JSON -> `prepare` -> MCP ids), same expected ids and values.
- `crates/cli/src/main.rs`: delete `the_dispatcher_refuses_a_pilot_only_action_before_running_it` (covered by `tests/pilot_only.rs`).

Allowed files: the five above, plus `dispatch.rs`'s `From` impl. Any other failing test, or any need to change one: STOP and report the test and the reason (decision 3 of `tests-first-coder.md`). `tests/mcp.rs`, `tests/pilot_only.rs`, `tests/agents_triage.rs`, `tests/one_dispatcher.rs`, `dispatch_tests.rs`, `tests_go.rs` stay untouched.
