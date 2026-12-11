# ST-144: plan

One PR, zone Std (the terminal is not authorization; the route's presence check is untouched). Tests first; owner writes skeleton and red tests; one fresh coder; owner checks `git diff --name-only <start>..HEAD`. No devil's advocate (not Full). Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-cli`; `arbitre diff summarize`. Tests use real pseudo-terminals, as `terminal_tests.rs` does today.

## T-1 `Condvar` and `out(from, wait)` (AC-1)
Brief: files `serve/terminal.rs` (`Term`, `pump`, `Term::out`). `pump` notifies after a push and at the end. Pure wait in `Term`, no I/O on the request thread beyond the wait.
RED TESTS (`terminal_tests.rs`):
- `out_wait_returns_when_output_arrives`: shell `sh -c 'sleep 0.3; printf hi'`; `out(0, 3000)` returns data `hi` after at least 250 ms and at most 1500 ms.
- `out_wait_expires_empty_when_silent`: shell `sh -c 'sleep 5'`; `out(0, 300)` returns empty data, `ended` none, after 250 to 800 ms.
- `out_wait_zero_returns_at_once`: same shell, `out(0, 0)` in under 100 ms.
- `out_wait_returns_at_the_end`: shell `sh -c 'exit 0'`; `out(0, 3000)` returns `ended == Some("exited")` within 1500 ms.

## T-2 route and pool (AC-2)
Brief: files `serve/terminal_route.rs` (`wait` input, 0 to 25000, else `input_invalid`), `serve/mod.rs` (`Handled::Wait`, a pool of `MAX` threads over a channel, reply sent from the pool), `serve/routes.rs`. Reuse: the `Park` shape in `serve_one`.
RED TESTS (`tests_terminal.rs`): `a_wait_does_not_hold_a_worker` (5 simultaneous `out` waits on 5 terminals, a `GET /api/actions` answers in under 500 ms); `seventh_wait_answers_empty_at_once`; `wait_over_25000_is_input_invalid` (id `input_invalid`, status 400); `wait_needs_the_presence_secret` (no secret: the existing refusal rule `5.5`).

## T-3 whole writes (AC-3)
Brief: `Term::input` loops `write` and, on `WouldBlock`, `poll(POLLOUT)` for up to 2 s total.
RED TESTS: `one_hundred_thousand_bytes_arrive_whole`: shell `sh -c 'stty raw -echo; head -c 100000 | wc -c'`; `input` of 100000 bytes of `a`; reading `out` to the end contains `100000`. `input_to_a_stalled_shell_fails_after_two_seconds`: shell `sh -c 'stty raw -echo; sleep 30'` (never reads), `input` of 1 MiB returns `Err` of kind `TimedOut` in 1.8 to 3 s.

## T-4 reaping (AC-4)
Brief: `Drop for Term` signals SIGKILL to the group and waits; the spawn-failure branch (`:184`) waits; the grace branch (`:307-314`) hands the child to a detached thread that kills and waits. Reuse `signal`, `gone`.
RED TESTS: `a_closed_terminal_leaves_no_zombie` (open `sh`, `close`, poll `out` until `ended`, drop the registry: `waitpid(pid, WNOHANG)` returns -1 with `ECHILD`); `a_shell_that_ignores_hangup_is_reaped` (`sh -c 'trap "" HUP; sleep 30'`, close: after 10 s `waitpid` returns -1 `ECHILD`; the `ended` word is `closed`); `dropping_a_live_terminal_kills_and_reaps_it`.
Wrong case to try: remove the wait in `Drop`; `dropping_a_live_terminal_kills_and_reaps_it` fails.

## Close
`07_review.md` (reviewer and ponytail-review), `docs/decisions/ST-51-terminals.md` addendum (`wait`), `state.json`, project card; PR body lists the UI follow-up for chantier 6.

## Amendment 2026-12-11 (devil's advocate on main 863d6b47)
- T-1/T-2 replaced (no new pool, YAGNI): `Term::park(from, wait: Duration, respond: Box<dyn FnOnce(Out) + Send>)` answers at once when output since `from` exists, the shell ended or `wait` is zero; else keeps ONE waiter per terminal (a newer park answers the older one empty). The supervisor answers it after a push, at the end, or at its deadline (its poll timeout shrinks to the deadline). The route returns `Handled::Wait { id, from, wait }` for `out` with `wait` 1..=25000 ms (0 or absent: replies as today; else `input_invalid`); `serve_one` parks the reply closure on the terminal, like `Handled::Park` on `changes`, and the reply is built by the route's existing `out` code (forget at the end included). At most `MAX` parked replies, no worker held.
- T-3 unchanged; tests wait for a `ready` marker printed after `stty raw` (F-4).
- T-4: no `Drop` (the supervisor holds the `Arc` until the end; a `Drop` would signal a reused group). Every end path waits for the child: EOF "exited" path (F-3, untested before), grace overrun (SIGKILL, then a detached thread waits), spawn-thread failure (kill then wait; not injectable in a test, stated in the PR).
- Red tests: `terminal_tests.rs` (`a_parked_read_*`, `a_second_park_answers_the_first_empty`, `one_hundred_thousand_bytes_arrive_whole`, `input_to_a_stalled_shell_fails_after_two_seconds`, `a_shell_that_exits_on_its_own_is_reaped`, `a_closed_shell_is_reaped`, `a_shell_that_ignores_hangup_is_killed_and_reaped`), `tests_terminal.rs` (`an_out_with_a_wait_is_parked`, `a_wait_out_of_bounds_is_input_invalid`, `a_wait_needs_the_window_secret`, `a_wait_on_an_unknown_terminal_is_refused_at_once`).
