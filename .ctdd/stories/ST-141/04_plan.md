# ST-141: plan

One PR, zone Full (authorization, presence). Tests first; owner writes skeleton and red tests; one fresh coder; owner checks `git diff --name-only <start>..HEAD`. Devil's advocate on this plan: pending. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-cli`, `arbitre-memory`, `arbitre-core`; `arbitre diff summarize`. Starts only when chantiers 1, 3, 4 and ST-140, ST-144 are on main; the owner adapts names (`AgentSession`, `is_pilot`) first.

## T-1 terminal token (RG-141-1, INV-141-1)
Files: `serve/routes.rs` (`Ctx`), `serve/mod.rs`, `serve/terminal.rs` (`spawn` takes the token). Reuse: `getrandom::fill`, `token_digest` (`wiring/agents_session.rs`).
RED TESTS:
- `terminal_tests.rs::the_shell_gets_the_token_and_no_other_arbitre_variable`: a terminal running `env`, with `ARBITRE_SESSION=x` and `ARBITRE_FOO=1` set in the server, shows exactly one `ARBITRE_` line: `ARBITRE_PILOT_TERMINAL=` followed by 64 hex characters.
- `tests_terminal.rs::serve_writes_the_digest_file_and_removes_it`: start, the file `pilot-terminal` has 64 hex characters and mode `0o600`; after stop it is gone.
- `agents_launch_tests` (cli): `a_launched_session_environment_has_no_pilot_terminal_variable`: with the variable set in the parent, the launch environment lacks it.

## T-2 CLI builds `Pilot` (RG-141-2)
Files: `cli/src/call.rs` (`principal_of`). RED TESTS (`cli/tests/principal.rs`, literal pairs of CASE-141-1..4): `token_matching_the_file_is_pilot`, `wrong_token_is_local_cli`, `token_without_file_is_local_cli`, `session_wins_over_token`.

## T-3 CLI never admits `pilot_only` (RG-141-3)
Files: `main.rs:117,161`, `mcp/call.rs:117`. RED TESTS (`cli/tests/pilot_only.rs`): `terminal_pilot_cannot_run_pilot_only_from_cli` (token set, `agents.gesture.grant`: exit 1, id `pilot_only`, store bytes unchanged); `mcp_pilot_only_still_refused`.

## T-4 flip the memory pin (RG-141-4)
Files: `memory/src/reach.rs`, `cli/tests/memory.rs`. RED TESTS: `reach.rs`: `local_cli_and_untrusted_are_refused_every_scope` (5 scopes x 2 accesses, 10 refusals id `memory_scope_forbidden`), `pilot_reaches_every_scope`. `cli/tests/memory.rs`: `local_cli_is_refused_in_memory` replaces `local_cli_is_unbounded_in_memory`: same call, no session, write to `("other","env")`: `memory_scope_forbidden`, store unchanged; `terminal_pilot_writes_memory`: with the token the same write succeeds, author `user`.

## T-5 thread read (RG-141-5)
Files: `wiring/agents_orchestrator.rs`. RED TESTS (`agents_orchestrator_tests.rs`): `thread_read_by_pilot`, `thread_refused_to_local_cli_and_untrusted` (id `thread_forbidden`), `thread_read_by_its_orchestrator`, `thread_refused_to_another_session`. Plus HTTP: `GET /api/agents.orchestrator.thread?input={"project":"p"}` with `Sec-Fetch-Site: same-origin` returns data; without it, `thread_forbidden`.
Wrong case to try: `principal_of` returns `Pilot` for any no-session call; `wrong_token_is_local_cli` and `local_cli_is_refused_in_memory` fail.

## Close
`07_review.md`, `docs/contract/ST-141.md`, `state.json`, project card; PR body states questions 1, 2 and 6.
