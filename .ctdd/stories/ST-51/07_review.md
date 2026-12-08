# ST-51 phase 8: review (redo 2026-12-07, light cycle)

Review by an independent read-only subagent (reviewer role, Sonnet) on the uncommitted diff, with the ponytail lens (what to delete) and the security lens. Verdict: **approved with one ruling left to the pilot** (finding 1).

## Findings and what was done

| # | Severity | Finding | Outcome |
|---|---|---|---|
| 1 | blocking (design) | `Origin` and `Sec-Fetch-Site` are forgeable by a non-browser process: a local agent that can reach loopback could open a shell while the Touch ID window is open | **Open, pilot's call.** Same weakness as the existing `pilot/` route (`pilot_origin_ok`), which the story asked to reuse. Recorded in `docs/decisions/ST-51-terminals.md`; fix if wanted: a secret in an `HttpOnly`, `SameSite=Strict` cookie set when the window opens, required by the terminal routes |
| 2 | major | a `nohup`/`setsid` child outlives a shell that exited | Accepted, `ponytail:` comment (the kernel hangs the pty up when the server stops) |
| 3 | major | signal sent to a reaped pid | Fixed: nothing is signalled on `exited` |
| 4 | major | blocking write to the pty pins a worker | Fixed: master is `O_NONBLOCK`, a full pty is an error |
| 5 | major | every poll reopened the store | Fixed: only `open` builds the catalogue |
| 6 | minor | window-closed end shown as "open the window" | Fixed: `out` and `close` need no window; test added |
| 7 | minor | `open` dropped unread ended shells | Fixed: ended shells go only to make room |
| 8 | minor | thread spawn failure leaked a shell | Fixed: killed on that path |
| 9 | minor | window gate on `in`/`size` untested | Test added (`input_and_size_need_the_window_but_a_read_and_a_close_do_not`) |
| 10 | minor | weak assertion on the catalogue | Fixed: asserts a known action is listed |
| 11 | minor | refused key press silent | Fixed: the tab says why |
| 12 | minor | atomics instead of two mutexes | Not done (no gain worth a diff) |

## Wrong cases tried (each broken once, named test failed, restored)

- accept any directory (`allowed` bypass): `opening_needs_the_window_and_a_known_directory`
- drop the window gate on open: same test
- pass `ARBITRE_*` to the shell: `the_shell_has_no_arbitre_variable`
- ignore the closed window in the supervisor: `a_closed_window_ends_it`
- ring cut one byte too much: `the_ring_keeps_the_tail_and_says_when_a_reader_fell_behind`
- UI: drop the duplicate filter of `dirsOf`: `terminal.test.ts` fails

## Debts

- Browser part checked by build and unit tests only; no live Touch ID session was run by the agent.
- Mutation testing suspended (sprint v4.1): catch-up files `serve/terminal.rs`, `serve/terminal_route.rs`, `crates/web/ui/src/terminal.ts`.
- A flaky hang found and fixed during the work: a shell hung up while its output was no longer read never exited on macOS; the supervisor keeps reading while it kills (40 consecutive runs green).
