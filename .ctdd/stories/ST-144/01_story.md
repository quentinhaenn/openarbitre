# ST-144: terminals, long-poll, whole writes, no zombie

Chantier 5, epic E5-A. No dependency; ST-141 waits for it (same file, `terminal.rs`). Server only; `TerminalDock.tsx` is chantier 6.

## Need
The pilot's shell is read by polling every 80 ms, a paste can lose bytes, and a shell that resists the hang-up is never reaped.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| zombie | confirmed, two paths | supervisor thread fails to start: `kill` and drop, no wait (`terminal.rs:184`); the grace of 6 s expires with the child alive: `ended` is set and the loop ends (`:307-314`); `Term` has no `Drop` |
| `WouldBlock` truncation | confirmed | master `O_NONBLOCK` (`:216`); `input` is `write_all` (`:97-98`), which returns `WouldBlock` after consuming part of the data |
| polling at 80 ms | confirmed | `TerminalDock.tsx:14`; the server answers at once (`terminal_route.rs:150`) |
| `/api/changes` saturates 4 workers | false | `Handled::Park` hands the request to a closure (`serve/mod.rs:284-289`); a parked request holds no worker |
| long-poll would saturate them | true for a blocking wait: 6 terminals can hold 6 waits against 4 workers | `WORKERS = 4` (`mod.rs:39`) |

## Acceptance criteria
- AC-1 `terminal/<id>/out` takes an optional `wait` (ms, 0 to 25000, default 0) and answers as soon as output or the end arrives, else empty at the deadline. `wait` 0 behaves as today.
- AC-2 Long waits run on a dedicated pool of 6 threads (`MAX`); the 4 workers stay free. A seventh simultaneous wait is answered at once, empty.
- AC-3 `input` writes the whole buffer or fails with a clear error after 2 s; no partial loss on `WouldBlock`.
- AC-4 Every child is waited: on supervisor-start failure, on grace overrun (SIGKILL again, then wait on a detached reaper), and at `Drop`.

## Contract change (thawed until v2)
`out` gains the optional `wait`; no field removed.

## Tasks
T-1 `Condvar` and `out(wait)`, T-2 route and pool, T-3 write loop, T-4 reaping. See `04_plan.md`.

## Out of scope
`TerminalDock.tsx`; processes that `setsid` out of the group (`ponytail:` at `terminal.rs:296`).
