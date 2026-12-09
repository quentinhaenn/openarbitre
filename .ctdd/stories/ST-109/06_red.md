# ST-109: red tests (stage 2)

Pilot decisions applied (see `01_story.md`): one `prepare`, one `dispatch::refuse`, structured error, rows 1-6; row 7 deferred to ST-140 (chantier 5, the route's presence check stays).

Skeleton in `crates/cli/src/dispatch.rs`: `InputKind`, `PrepareError`, `refuse`, `prepare` (bodies `unimplemented!`). `DispatchError` is untouched: `call` keeps returning `Input(String)` / `Fill` / `Pilot`, so the ST-107 tests stay valid; `From<PrepareError> for DispatchError` is the coder's.

| Test | File | State |
|---|---|---|
| `conformance_and_principal_checks_live_in_dispatch_rs` (source scan: no production `conforms(` outside `dispatch.rs` but the output check in `call.rs`; no `check_principal` / `check_pilot` outside it) | `crates/cli/tests/one_dispatcher.rs` | red: fails listing routes.rs, gate.rs, mcp/call.rs, main.rs |
| `refuse_needs_no_store_and_names_the_refusal` | `crates/cli/src/dispatch_tests.rs` (`st109`) | red: `not implemented` |
| `prepare_names_the_kind_and_the_field` (unknown key / missing key / invalid value + field) | same | red |
| `prepare_refuses_first_and_fills_defaults` | same | red |
| `a_go_with_a_bad_input_grants_nothing` (400 `input_invalid`, no call recorded) | `crates/cli/src/serve/tests_go.rs` | GREEN today, by design: the gate's own `conforms` already refuses. It is a guard that must stay green once the gate calls `prepare`. The red part of row 2 is the source scan. |

Run: `cargo test -q -p arbitre --all-features --test one_dispatcher` and `--bin arbitre st109` / `a_go_with_a_bad_input`. Package name is `arbitre`.
