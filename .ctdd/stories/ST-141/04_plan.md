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

## Amendment 2026-12-11 (pilot decisions of the epic file)

Supersedes T-1 to T-5 and AC-1 to AC-5. `LocalCli` keeps the chantier 3 rule (it reads the whole environment): no terminal token, no change to memory or thread reach.

Scope: close the hidden `arbitre exec-envelope <gesture> --store <p> [--chantier c] [--as-pilot]` flag. Any local process could pass `--as-pilot` and bypass the session and chantier rule of `exec::allowed`.

Design (`crates/cli/src/wiring/agents_exec_ticket.rs`, skeleton with `todo!`):
- `run_action` calls `issue` before spawning: record `agents/exec_ticket/<32 hex id>` with `gesture`, `pilot` ("true"/"false"), `session`, `chantier`, `expires_at` = now + 30 s (`TTL_MS`).
- `spawn_envelope` pipes the id on the child's stdin (`<id>\n`), never argv or env; `--as-pilot` is no longer passed or read (ignored).
- The envelope reads stdin, `redeem`s: refuses missing, unknown, expired (`now >= expires_at`), spent or other-gesture tickets with `exec_ticket_invalid` (refusal, first line `refused\texec_ticket_invalid\t...`, exit 1), deletes the record (`Change::Delete`) and takes `pilot`, `session`, `chantier` from the ticket. A refused redeem keeps the ticket.
- `ponytail:` the same Unix user can still write the store directly; Touch ID is the only real boundary.
- `call.rs` `principal_of` carries a `ponytail:` stating the residual hole: an agent that unsets `ARBITRE_SESSION` is `LocalCli` and reads the environment.

Red tests:
- `agents_exec_ticket_tests.rs` (unit, `todo!` panics): `check_accepts_only_a_live_ticket_for_its_gesture`, `a_ticket_is_redeemed_once_with_its_fields`, `a_refused_redeem_keeps_the_ticket_and_unknown_ids_are_refused`, `two_tickets_get_different_ids`.
- `crates/cli/tests/agents_exec.rs` (real binary): `the_envelope_without_a_valid_ticket_refuses_and_takes_nothing` (no flag, `--as-pilot`, unknown id; marker file absent, no lease), `a_ticket_for_another_gesture_or_an_expired_one_is_refused`, `a_valid_ticket_runs_the_gesture_once` (first take green today, reuse red).
- Existing `run` tests in `agents_exec.rs` must stay green through the ticket path.

Contested tests: none rewritten; the old T-1 to T-5 tests are dropped (never written).
Wrong case to try: ignore the ticket and honour `--as-pilot`; the first binary test fails.
