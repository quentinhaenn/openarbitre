# ST-140: plan

One PR, zone Full (authorization, surfaces). Tests first (`tests-first-coder.md`): the owner writes skeleton and red tests in their own commit; one fresh coder makes them green; the owner checks `git diff --name-only <start>..HEAD`. Devil's advocate on this plan: pending. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-cli` and `arbitre-core`; `arbitre diff summarize` before the push. Hard dependency: chantiers 1 ST-105 and ST-107 on main; the owner adapts test names to their final ones.

## T-1 `principal_of_request` (pure)
Brief: rules AC-1. Files: `crates/cli/src/serve/expose.rs`. Reuse: `own_origin`, `host_ok`, `pilot_origin_ok`. Pure, no I/O.
RED TESTS (`expose.rs` tests, port 8406):
- `get_same_origin_is_pilot`: `("GET", origins [], fetch_sites ["same-origin"])` gives `Principal::Pilot`.
- `get_without_fetch_site_is_untrusted`: `("GET", [], [])` gives `UntrustedClient`; `("GET", [], ["none"])` gives `UntrustedClient`.
- `post_own_origin_same_origin_is_local_cli`: `("POST", ["http://localhost:8406"], ["same-origin"])` gives `LocalCli`; same with `http://127.0.0.1:8406`.
- `post_own_origin_without_fetch_site_is_untrusted`: `("POST", ["http://localhost:8406"], [])` gives `UntrustedClient`.
- `post_foreign_origin_is_untrusted`: `("POST", ["https://evil.test"], ["same-origin"])` gives `UntrustedClient`; two own origins `["http://localhost:8406","http://localhost:8406"]` give `UntrustedClient`.

## T-2 `/api/` through the Dispatcher
Brief: AC-1, AC-2, AC-3. Files: `crates/cli/src/serve/routes.rs` (`CallFn`, `api`, the spy in its tests), `crates/cli/src/serve/mod.rs` (`call::call` becomes the Dispatcher entry of ST-107). Reuse: `Dispatcher` from ST-107.
RED TESTS (`routes.rs` tests with the recording spy, as `calls_carry_the_interface_user_for_a_read_and_a_write` today, rewritten by the owner):
- `page_read_is_pilot_and_page_write_is_local_cli`: `GET /api/arbitre.test.read` with `Sec-Fetch-Site: same-origin` records `Pilot`; `POST /api/arbitre.test.write` with own origin and `same-origin` records `LocalCli`.
- `script_write_is_refused_and_changes_nothing` (real dispatcher on a temp store, `test-actions`): `POST /api/arbitre.test.write` body `{"key":"k"}`, own `Origin`, no `Sec-Fetch-Site`: reply document id `principal_forbidden`, store bytes equal before and after.
- `script_read_works`: `GET /api/arbitre.test.read` with no `Sec-Fetch-Site` returns status 200 and `{"keys":[]}`.
- `pilot_only_on_api_is_still_presence_required`: `POST /api/<a pilot_only action>` with page evidence gives id `presence_required`, rule `3.5` (existing test, unchanged).

## T-3 gate and presence calls as `Pilot`
Brief: AC-3. Files: `crates/cli/src/serve/gate.rs` (`:55,257,331,375`), `terminal_route.rs:47`, `presence.rs:307`. The gate has passed when these run; reuse the existing `Run`.
RED TESTS (`tests_go.rs`, spy `CallFn`): `go_calls_the_action_as_pilot` (the recorded principal of a `agents.gesture.done` through `/api/pilot/` is `Pilot`); `show_read_by_the_gate_is_pilot` (the `agents.gesture.show` read inside `go` records `Pilot`). Existing `tests_go.rs` cases pass unchanged but for the type.
Wrong case to try: make `principal_of_request` return `Pilot` for a POST; `post_own_origin_without_fetch_site_is_untrusted` and `script_write_is_refused_and_changes_nothing` fail.

## Close
`07_review.md`, `docs/contract/ST-140.md`, `state.json`, project card; PR body lists the checks and question 7.
