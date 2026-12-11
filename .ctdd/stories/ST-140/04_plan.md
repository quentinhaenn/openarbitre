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

## Amendment 2026-12-11 (devil's advocate against main 863d6b47; pilot decisions of the epic file)

Supersedes the T-1 table, T-2 and AC-1/AC-3 above. `Pilot` over HTTP rests on the presence window secret, never on `Sec-Fetch-Site` (any local process can send it).

Table (after `Host` and the `Origin` rule of `handle` passed):
- valid `X-Arbitre-Presence` (`Presence::secret_ok`): `Pilot`, reads and writes (author `ui`).
- no secret, page evidence (POST: exactly one own `Origin` and `Sec-Fetch-Site: same-origin`; GET/HEAD: `Sec-Fetch-Site: same-origin`): `LocalCli` (author `cli`).
- otherwise: `UntrustedClient`; a write is refused `principal_forbidden`, a read works.
- `POST /api/pilot/<a>` (gate): always `Pilot`; it already needs the window and the secret.
- The serve process's `ARBITRE_SESSION` never reaches an HTTP principal: `CallFn` carries a `Principal` and `call::call_as` builds the Dispatcher from it (author `principal.author()`), without `caller()`.

Design:
- `expose::principal_of_request(method, origins, fetch_sites, port, presence_ok) -> Principal`, pure.
- `routes::CallFn = fn(&ActionDescriptor, Value, Principal, &Modules, &SqliteStore) -> Outcome`; `api` passes `principal_of_request(.., ctx.presence.secret_ok(&req.presence))`; `mod.rs` wires `call::call_as`; gate and terminal_route pass `Principal::Pilot` (skeleton already done).
- `presence.rs:307` is a `LocalChange` author, not a call: unchanged. `calendarsync` keeps its `UiUser` rule (Pilot = UiUser).
- `ponytail:` in `principal_of_request`: every header is free for a local process; the secret is readable by the same user; Touch ID is the only real boundary for pilot actions.

Red tests (skeleton: `principal_of_request` is `todo!`, `api` passes `Pilot`):
- `expose.rs`: `the_window_secret_makes_a_pilot_whatever_the_headers`, `page_evidence_without_the_secret_is_local_cli`, `no_page_evidence_and_no_secret_is_untrusted`.
- `routes.rs`: `a_page_call_without_the_window_secret_is_local_cli` (replaces `calls_carry_the_interface_user_for_a_read_and_a_write`).
- `tests_go.rs`: `a_page_call_with_the_window_secret_is_pilot` (green on the skeleton, pins Pilot), `a_page_call_without_the_secret_is_local_cli`, `a_wrong_secret_with_forged_page_headers_is_not_pilot`, `a_script_without_page_evidence_is_untrusted`, `the_pilot_route_and_its_reads_run_as_pilot_without_the_page_reading_rule` (green, pin), `a_script_write_is_refused_and_changes_nothing` (real `call_as`: `principal_forbidden`, then `keys` still `[]`, script read works), `a_page_write_without_the_secret_is_stored_by_the_command_line_author` (author `CliUser` in the log).
- Not tested: `ARBITRE_SESSION` independence (`set_var` races other tests); pinned by the `CallFn` type. No source-text assertion (old AC-3 dropped).

Contested tests rewritten in the red commit: `routes.rs` spy and the old author test; `tests_go.rs` spy and two `Author::UiUser` assertions (now `Principal::Pilot`); `gate/st118_tests.rs`, `gate/st149_tests.rs`, `tests_terminal.rs` (type only); `crates/cli/tests/serve.rs::a_write_by_post_has_the_effect_and_a_read_sees_it` (`UiUser` becomes `CliUser`: the test page sends no secret).
Wrong case to try: `principal_of_request` returns `Pilot` when the method is POST, or treats `same-origin` as enough for `Pilot`.
