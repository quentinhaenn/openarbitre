# ST-215 design: bounded `run` without drain threads

## Problem
`run` (`crates/agents/src/adapters/claude_code.rs`) pipes the child's stdout/stderr and joins two reader threads after the child exits. `claude --bg` leaves a daemon holding the write ends; `read_to_end` never sees EOF, the join never returns.

## Options
| Option | Verdict |
|---|---|
| Pipes + threads, join with a deadline | Rejected: a blocked `read` cannot be cancelled, the thread leaks per call; std has no non-blocking pipe read. |
| `libc` `poll` on the pipes | Rejected: new dependency edge in `anvil-agents` (foundation amendment). |
| `std::io::pipe` + wake byte | Possible, but closing the read end makes the daemon's next write fail with SIGPIPE/EPIPE: it can die. Rejected. |
| Kill the process group after exit | Rejected: kills the daemon. |
| **Temp files for stdout/stderr (chosen)** | No thread, no wait, no new dependency, the daemon is untouched. |

## SIGPIPE
With files there is no read end to close: a daemon that keeps writing writes to a regular file (deleted or not), never gets EPIPE/SIGPIPE.

## Design
- `run` creates `std::env::temp_dir()/anvil-claude-run-<pid>-<n>` (`create_dir` with mode 0700, `n` an `AtomicU64`; `create_dir` fails on an existing name, so no reuse), opens `out` and `err` inside (`create_new`, 0600), passes them as `Stdio::from(file)`.
- A guard struct removes the directory in `Drop`: covers Done, TimedOut, SpawnFailed, early return and panic (unwinding). A SIGKILL of Anvil itself leaves the directory; accepted (see risks).
- After `try_wait` reports exit (or the existing deadline kills the group, unchanged), read the files, then the guard deletes them. Everything the child wrote before exiting is in the files by construction.
- `Ran::Done` therefore needs no `incomplete` flag: an incomplete output cannot occur. What a still-running daemon writes after the exit is not part of the call's answer, by definition.
- The 1 s extra-wait bound discussed earlier becomes moot: there is no drain wait at all. The only bound is the existing deadline, which on TIMEOUT still kills the whole process group exactly as today (`a_timeout_kills_the_grandchild_too`, unchanged).

## Disk growth and cap
A daemon holding the deleted file keeps its inode and can keep growing it until it exits: unbounded disk use is possible. Mitigation: none on the writer (we must not kill it; a `RLIMIT_FSIZE` would need `libc`/`pre_exec` unsafe and would also hit the daemon with SIGXFSZ). Accepted, with this ceiling: the space is the daemon's own log volume and is freed when it exits. What we do bound is what we read: at most `CAP = 1 MiB` per stream (`take(CAP + 1)`). Beyond the cap the call is an error (`Ran::Done` is not returned; a new `Ran::TooLarge` mapped by callers to the existing failure variant: `ReadError::Failed`, `LaunchError::Other`, `stop` `Err`), never a silent truncation, because callers parse JSON (`parse_agents`, `parse_backgrounded`, `parse_resumed`) and a cut document would be misread as a valid or empty answer. Documented here and in the `run` doc comment (one line). The cap value is open (P-1).

## Caller impact
None expected beyond one new match arm per caller for the over-cap case (T-3); `Done` keeps its shape, outputs stay `String` via lossy UTF-8 as today.

## Test seam
None needed: tests locate the directory by its documented prefix `anvil-claude-run-<own pid>` under `temp_dir()` and by the child's own stdout path (`lsof` in the fake script). The prefix is part of the contract.

## Residual risks
- Anvil killed by SIGKILL mid-call leaves a 0700 directory in the temp dir (no startup sweep; add one if observed).
- Daemon disk growth as above, bounded only by the daemon's own life.
- A daemon that writes during the read can make a file grow while read; the cap bounds the read, not the file.
- `/tmp` full or not writable: `run` returns `SpawnFailed` with the error (to be checked at T-2).
- Tests use `lsof` and `ps -M` (macOS); the thread-count test needs a Linux variant (`ps -o nlwp`) if CI runs there.
- The stdout of a still-running daemon after `claude --bg` returns is not observable by Anvil anymore (it was not usable before either: the call hung).
