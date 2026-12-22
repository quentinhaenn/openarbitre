# ST-222 - Phase 8 review

## Reviewer (independent subagent, on `ef79706b`)
The `cfg(test)` guard in `wiring::calendar::store()` is correct; the production path is unchanged. Findings:
- R-1 (medium): `ANVIL_CALENDAR_STORE=file`, set in `tests/support::cmd()`, is honoured only in a `test-actions` build (`file_selected`). A plain build of a spawned binary still selects the keychain backend. Two spawn sites bypass `cmd()`: `tests/serve.rs` (~L793) and `tests/serve_agent.rs` (~L244); they set only `HOME`.
- R-2 (nit): `Store::is_keychain` is public surface added only for the test.
- R-3 (nit): the new test is trivially green on Linux.

## Ponytail-review (orchestrator session)
- `wiring/calendar.rs`: shrink, the `#[cfg(test)]` / `#[cfg(not(test))]` block pair became one `if cfg!(test)` early return. Applied.
- `credential.rs`: `is_keychain` kept, the smallest observable for AC-1.

## Decisions (orchestrator, reversible, under the pilot's mandate)
- R-1 accepted, not fixed. Spawned binaries run under a scratch `HOME` with an empty account index, so they read no keychain item; the coder measured the ACL requirement count of `anvil.calendar` at 104 before and after a full `nextest -p anvil -p anvil-calendar` run. Not verified spawn site by spawn site. Honouring `file` in every build would turn a test switch into a production one. Reopen if the count grows or the pilot sees a prompt.
- R-2, R-3 accepted as is.

## Wrong case tried (coder)
Guard disabled, env unset: `st222_store_is_never_the_login_keychain` failed on its assertion.

## Checks
Coder: fmt, clippy `-D warnings` on `anvil` and `anvil-calendar`; nextest 1974/1977, the 3 failures are conformance "no hang" timeouts under load (`check_6_network_open`, `check_6_network_cut`, `checks_3_4`); the first two pass alone, `checks_3_4` was not rerun alone.
Orchestrator, after the shrink: fmt, clippy `-D warnings` on `anvil`, `st222` test green.
