# Independent review: ST-254 at HEAD (mandate target/mandate.md), round 2

Read-only; no source file changed, no test run (cargo is denied by this session's approval callback — reported, not retried). Specification: `.ctdd/stories/ST-254/01_sheet_turn.md`, `02_da_turn.md` (amendments win), `docs/contract/ST-254.md`. Code read at HEAD on the named files; diff `08f03870..HEAD` on those files is ~2030 insertions (ST-254 plus interleaved ST-253 work in shared files). This supersedes round 1; its minors are carried below.

## 1. Processes

**Major — the sweep's re-verification re-reads neither the command line nor the pgid.** `agents_reconcile.rs:956-964`: `still` re-reads only the cwd (`process_cwd`); `command` is the one captured once at listing (`list_group_processes`, `:846`) and `Live.pgid` is the recorded group hardcoded, so classify's group condition is vacuous inside `still`. Scenario: an ended session's leftover process is listed as orphan; during the grace window (STOP_GRACE_SECS = 5 s) it execs a new program or moves its cwd out of the copy — or its pid is recycled by an unrelated process whose cwd is inside the copy — and `still` still answers Orphan (stale command, hardcoded pgid, fresh cwd), so SIGKILL goes to a process that no longer meets RG-254-4. The comments claim the opposite (`orphan.rs:140`, `agents_reconcile.rs:955`); da A1 made this re-verification the only protection (no lease guard). Fix: re-read command and pgid from `ps -p <pid> -o command=,pgid=` inside `still` and classify the fresh triple.

- Lane held forever: possible by design — `take_lowest` (`agents_turn.rs:177`) polls with no timeout (da-accepted ceiling, bounded in practice by the session's run limits and group stops). Also `clear_cloexec` (`:229`) lets the execed cargo's children inherit the lane descriptor, so a daemonizing grandchild holds the lane after cargo exits; the kernel returns the turn only when the last fd dies, not when "the command ends" as RG-254-1 states. Minor.
- Two heavy commands in one lane: no — `try_lock` on separately opened files conflicts even within one process; `take_lowest` takes the lowest free of N.
- Holder dies: the kernel releases the flock when the last descriptor closes. OK.
- Sweep signalling a process Anvil did not start: the major above; additionally no cross-check that a recorded pgid was not recycled as a live session's group (a live session whose copy sits inside the ended session's copy would meet both conditions). Low likelihood, irreversible impact.

## 2. Wiring — caller of each public function

Reached from production: `write_shim` ← `agents_session.rs:1807`, `agents_wake.rs:386`; `hold_lane` ← `agents_chantier.rs:3990, 4035`; `prepare` ← `run` (`:250`, dispatched by `modules.rs:80`); `real_cargo` ← `prepare`; `take_lowest` ← `prepare`, `hold_lane`; `read_turn_lanes` ← `run`; `shim_script` ← `write_shim`; `is_fast`, `lock_paths`, `holder_env`, `cargo_build_jobs`, `WAITING`, `MARKER` ← `agents_turn.rs`; `lend` ← `agents_delivery.rs:385`; `StoreReviews::at` ← `agents_wake.rs:1071`, `agents_reconcile.rs:265`; `sweep_orphans` ← reconcile `:353`; `classify`, `in_copy`, `stop_pid` ← `sweep_orphans`.

**Minor — two public rules have no production caller.** `turn.rs:38` `first_free` (only `tests/turn.rs:61-64`; `take_lowest` re-implements the choice inline) and `turn.rs:44` `marked` (only `tests/turn.rs:82-83`; `run()` inlines `var_os(MARKER).is_some()`, `agents_turn.rs:310`). Fix: delete both or wire them.

## 3. The shim

- Quoting: `sh_quote` (`agents_turn.rs:24`) handles spaces and embedded quotes. OK.
- Recursion: `real_cargo` (`:81`) skips PATH entries by string equality with a `shim_dir` that `run()` re-derives as `store.parent()/turn` (`:303`) from the `--store` embedded in the script, while the PATH prefix was written from the session data dir (`agents_session.rs:1829`). In the default deployment both derive from the same store string (`data_dir` = `store.parent()`, `agents_exec.rs:98`), so the skip holds; nothing guards a divergence. **Minor (latent)** — `with_data` (`agents.rs:204`, test-only today) plus a selected store whose parent differs makes `real_cargo` return the shim itself: infinite exec loop, the lane descriptor inherited across every exec (CLOEXEC cleared, `:229`) so the lane stays held forever and every other heavy command waits forever, each iteration re-opening the store (`read_turn_lanes`, `:316`). No test executes the shim→turn→real_cargo chain end to end. Fix: embed the shim folder in the script and compare canonicalized paths.
- Exit status and signals: exec replaces the process — cargo's exit code, stdio and signal disposition are the caller's own; exec failure prints and returns 1. OK.
- Missing store: `read_turn_lanes` (`:316`) returns None, `run()` falls back to 1 lane (`:300`); the turn still execs cargo. Acceptable. Note: every heavy command opens the store once to read `turn_lanes` — one integrity check per cargo invocation.

## 4. RG-254-6 and 7

- Stale read from the shared store: none found — `with`/`lend` hold no transaction across reads; each query is a fresh autocommit read on the cached connection. Round-1 minor stands: a missing store is re-opened on every read, not cached (`review_port.rs:97` comment inaccurate).
- A tick that skips owed work: none — `is_quiet` (`agents_reconcile.rs:214`) is conservative and `deliver_questions` is the only gated work; quiet implies nothing owed. The deviation runs the other way: **minor** — `is_quiet`'s first check (`:219`) is "no work-item row exists" and `facts.items` holds every row in scope (built unfiltered, `:405-460`), so any store holding one record — even a finished item — is never quiet: `deliver_questions` runs and opens the store once per tick, where RG-254-7 promises zero openings when nothing changed. The quiet tests (`agents_st254_tests.rs:120`) use item-less fixtures and cannot catch this. Fix: base quiet on changed or owed facts, not on the existence of item rows.

## 5. Tests that could not fail

None found among those read: `tests/turn.rs` asserts exact values and boundaries; `tests/orphan.rs` uses real throwaway processes with timing bounds; `agents_turn_tests.rs` asserts exact script output and the exact WAITING string. Gaps, not hollow tests: no test exercises the sweep's `still` closure against a changed or recycled process (`orphan.rs` injects `|| alive(pid)` / `|| false`), none runs the shim→turn chain end to end, and the quiet fixtures cannot see section 4's deviation.

## Carried from round 1 (still open, minor)

F1 `agents_chantier.rs:3961-3962` — lane facts read unconditionally before `check_submit`. F2 `review_port.rs:97` — stale comment. F3 `agents_delivery.rs:385` — open failure propagates from `candidates` where the base returned empty. F4 `agents_chantier.rs:3990` vs `:4035` — inconsistent `hold_lane` error shape.

## Not checked

No test, fmt, clippy or conformance run (cargo denied). I read the named files at HEAD rather than paging the full `08f03870` diff line by line; pre-ST-254 behavior of shared files was not re-reviewed except where ST-254 touches it. Runtime behavior under a real session not executed. The claude_code adapter (records no group, never swept) not read.

## After the review (delegated orchestrator)

- Major of section 1: confirmed by a red test (`the_sweep_reads_the_process_again_before_each_signal`), fixed in 55f3cfbd.
- Quiet tick of section 4: red test `an_ended_work_item_does_not_wake_the_tick`, fixed in 147e49ef. Comment F2: fixed in 55f3cfbd.
- Dead `first_free` and `marked`: deleted with their tests (147e49ef).
- Shim to turn to real cargo: run by hand with two concurrent builds (one after the other, exit statuses kept).
- Left as they are: F1, F3, F4, the latent recursion when a store and the session data folder differ (test-only seam), a daemon that keeps the lane's descriptor.
