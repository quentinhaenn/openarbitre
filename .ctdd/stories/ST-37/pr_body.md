# ST-37: executor and lease

`arbitre agents gesture run --gesture <id>` runs the command the pilot authorized, once, as authorized, in the working copy, bounded by `D_exec`; `interrupt` (pilot only) and `agents exec recover` complete it. Cycle: `.ctdd/stories/ST-37/`; why and ceilings: `docs/decisions/ST-37-executor.md`; review: `07_review.md`.

## Trade-offs and where

- **Lease = lock on the output file**, inherited by the command's group (`crates/agents/src/lease.rs`). No PID file or heartbeat. Ceiling: a command that daemonizes and redirects its output can outlive the lease.
- **Short-lived envelope process** (`arbitre exec-envelope`, hidden first word handled before parsing; `wiring/agents_exec.rs`, one line in `main.rs`). The specs' `agents exec <id>` collides with the `agents exec recover` group.
- **Write `executing`, then recheck the go** (`recheck_and_launch`); residual window is ST-44's field-level last-writer-wins.
- **A request that finds a lost run closes it and refuses**, never launches in the same call.
- **Stop by group only while the lease is held**, via the `kill` binary (no new dependency); group ids 0 and 1 are never signalled.
- **Settling** per `exec::settle` (pure, tested as a table); unreadable `critical_targets` counts as critical.
- ST-34 handoff: `taken_at` is written with `executing`; the "done outside the executor" alert stops firing for taken gestures. `pending_source_read` is read after the outcome (`closed` closes the item); ST-34 has no writer yet.
- Touches ST-44 code minimally: `Extension` gains `chantier`, `pgid`, `interrupt`; `agents_pilot.rs` helpers become `pub(super)`; `reply.rs` gains `mark_lost` and a new `next` for an authorized gesture.

## Open points

- `d_exec_secs` has no writer yet (ST-36's settings action); `serve` start and the go screen should call `agents.exec.recover` (ST-36, ST-38a).
- A run closed as lost by `recover` or a take leaves no signal.
- Mutation testing suspended (sprint v4.1); catch-up on `exec.rs`, `lease.rs`. Known equivalent survivor: file mode at creation.

## Wrong case tried (each broke a test)

settle consume branch; take order; exit mapping; recovery newer-outcome; recheck after `executing`; copy conformity; fingerprint-to-command binding; caller check; `ARBITRE_*` scrubbing; pending read closing; unreadable settings as critical; no group stop on interrupt; interrupt not recorded; stop while the lease is free; lock not taken; output not inherited.

### Boy-scout
- `serve/lock.rs` test (ST-36) asserted "not locked" against the real screen state: red whenever the Mac sleeps. The macOS branch now pins nothing.
