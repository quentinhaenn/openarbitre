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
With files there is no read end to close: a daemon that keeps writing writes to a regular file (unlinked or not), never gets EPIPE/SIGPIPE.

## Design (pilot spec, option 3)
- Per stream, `run` creates `temp_dir()/anvil-claude-run-<pid>-<n>-<out|err>` with `create_new` (O_EXCL) and mode 0600 (`n`: `AtomicU64`), then **unlinks it immediately** and keeps the `File`; the child gets a `try_clone` as `Stdio`. Nothing is ever left in the temp root after the few microseconds between create and unlink, on any exit path (Done, TimedOut, SpawnFailed, early return, panic). Only a SIGKILL of Anvil in that window could leave a 0600 file; accepted. The 0600 file in the shared temp root replaces the 0700 directory of the first draft: one syscall less, no guard struct.
- After `try_wait` reports exit (or the existing deadline kills the group, unchanged: `Ran::TimedOut`, files not read), `fstat` each file once: `len`. Read `0..len` only (`FileExt::read_exact_at`, or seek + `take(len)`), so a descendant that keeps appending never makes the read unbounded or racy: the answer is exactly what existed when the main process had exited.
- `Ran::Done` therefore needs no `incomplete` flag: everything the main process wrote is in the file by construction, and what a descendant writes later is not part of the call's answer. The statement "an incomplete answer cannot occur" is recorded here.
- The 1 s extra-wait bound discussed earlier is moot: there is no drain wait at all. The only bound is the existing deadline, which on TIMEOUT still kills the whole process group as today (`a_timeout_kills_the_grandchild_too`, unchanged). Timeout and overrun rules stay as they are.

## Reads: cap, errors, truncation
- `CAP = 1 MiB` per stream (proposed; open for the pilot). If the observed `len` exceeds it, no bytes are returned: new `Ran::Unreadable(String)` ("stdout is N bytes, over the 1048576 cap"). Never a silent truncation, because callers parse JSON and a cut document is misread.
- Any `fstat`/read error (including a short read) is also `Ran::Unreadable(msg)`; invalid UTF-8 stays lossy as today.
- Callers map `Unreadable(msg)` to their existing failure variant: `ReadError::Failed(msg)`, `LaunchError::Other(msg)`, `stop` `Err(msg)`.

## Consumers of `run` (all in `claude_code.rs`; no other crate calls it)
| Caller | Uses | Finding |
|---|---|---|
| `list` (`claude agents --json --all`) | stdout JSON via `parse_agents`; stderr on failure | Needs the over-cap error: a cut JSON array must not parse as a shorter list. New arm only. |
| `launch` (`claude --bg ...`) | stdout via `parse_backgrounded`; fallback `list`; on failure stderr+stdout into `launch_failure` | This is the call that hangs today (the daemon holds the pipes). After the fix it returns the main process's own output, which is all `parse_backgrounded` ever needed. New arm only. |
| `resume` | `parse_resumed(stdout + stderr)` | Same as launch; both streams are complete by construction. New arm only. |
| `stop` | exit status; stderr as the message | Only the status matters; new arm only. |
No caller reads output after the process exits expecting a descendant's text. `Ran::Done` keeps its shape.

## Disk use of a descendant (residual risk, documented)
A daemon holding the unlinked file keeps its inode and may keep growing it until it exits or the disk is full; nobody can see or delete it (the entry is gone). No mitigation on the writer: we must not kill it, and `RLIMIT_FSIZE` would need `pre_exec`/`libc` and would signal the daemon (SIGXFSZ). Ceiling: the daemon's own output volume, freed when it exits. Mitigations left to the pilot if observed: redirect to `/dev/null` for `stop`, whose output is unused (not proposed now).

## Test seam
`run(cmd, limit)` calls `run_in(root: &Path, cmd, limit)` with `std::env::temp_dir()`; `run_in` is the only place that creates the files. Tests pass a private per-test root to `run_in` (no `set_var`, no `unsafe`): the machine's temp root holds so many entries that listing it hangs (issue #535), and `TMPDIR` is a trap on macOS (per-user dir, not `/tmp`). During-run absence is checked by the fake script itself (glob of the root while the child runs); stdout kind by `[ -p /dev/fd/1 ]`. File-name prefix `anvil-claude-run-<pid>` is part of the contract.

## Cap
`const CAP: u64 = 1024 * 1024` (named, per stream; the pilot may change it).

## Residual risks
- Descendant disk growth (above).
- SIGKILL of Anvil between create and unlink leaves a 0600 file (microseconds window).
- `/tmp` full or unwritable: `run` returns `SpawnFailed(err)`; to be asserted at T-2.
- The thread-count test counts `ps -M` lines on macOS and uses `ps -o nlwp=` on Linux (cfg).
- The 1 MiB cap is a guess: a legitimate `claude agents --json` above it would now fail loudly instead of hanging.
- Over-cap red test only asserts "not `Done`"; it does not name the variant (does not exist yet).
