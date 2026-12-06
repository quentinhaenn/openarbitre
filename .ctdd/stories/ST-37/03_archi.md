# Architectural framing: ST-37, Executor and lease

Sources: `02_specs.md` (RG-ST37-*), `.ctdd/cadre/03_archi.md` "Exécuteur et bail", plan v4.1 § ST-37 and collisions table, code at `c33ec50`, ST-44 contract (`st-44/story`, not merged). Descriptive: the plan decides the how.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/core` | frozen contract (`Module`, `Context`, `ModuleStore`, `Repo`, `playable`, `ActionDescriptor.pilot_only`) | consumed as is | none |
| `crates/agents` | pure gesture rules (ST-33) + ST-44 `pilot.rs`, `reply.rs` | exec rules (pure) and the lease (process I/O, std only) | new `exec.rs` (pure), new `lease.rs` (I/O: flock, process group, stop) |
| `crates/cli/src/wiring/agents*.rs` | `Module` impl, child files by `#[path]` | actions `agents.gesture.run`, `agents.gesture.interrupt` (pilot_only), `agents.exec.recover`; envelope | new child `agents_exec.rs`; one `#[path]` line and three descriptors in `agents.rs` |
| `crates/cli/src/main.rs` | subcommands | hidden `agents exec <g>` | one line, appended last (collision row) |
| `crates/sources` | `Git` adapter (`head`, `tracked_clean`) | consumed as is | none |
| `crates/cli/src/serve/` | ST-35 server, empty refresh seam | none (the interrupt is a catalogue action; recovery hook is one line by ST-38a/ST-36) | none |
| `crates/cli/tests` | acceptance via the real binary | real `sh` processes | new `agents_exec.rs`, helper under `support/` |

```
crates/agents/src/exec.rs        take order (pure), settle table, outcome/field codecs added, copy_in_use
crates/agents/src/lease.rs       Lease typestate, flock, launch in a group, stop group, probe
crates/agents/tests/exec.rs, lease.rs
crates/cli/src/wiring/agents_exec.rs   run, interrupt, recover actions; envelope body
crates/cli/tests/agents_exec.rs
```
No new crate, no new dependency (decision 3), no CI graph row (`arbitre-agents` already allowed `arbitre-core` only; std only).

## Existing patterns to respect

| Pattern | Where | Notes |
|---|---|---|
| Pure rules in `arbitre-agents`, thin I/O sequencing in `wiring/` | ST-33, ST-44 | same split; `lease.rs` is the one I/O file in the crate: std process and file calls, no store access |
| Child wiring file through `#[path]` | `agents_pilot.rs`, `agents_reply.rs` | same |
| One atomic `apply_items` for item op + own fields | ST-33, ST-44 | outcome = one apply (RG-ST37-3.2) |
| Field text empty = absent, canonical JSON, add-only | extension record | `executing` gains `pgid`; new `interrupt`; `last_outcome` gains `cause`, `code` (ST-44 allows added keys) |
| `conform` and the stale writer are `pub` for ST-37 | `pilot.rs` (ST-44) | reuse, never copy |
| Error ids stable `snake_case`, add-only, in `CONTRIBUTING.md` | ST-33 | new: `gesture_running`, `gesture_not_yours`, `gesture_not_running`, `gesture_starting`, `gesture_copy_unreadable`, `gesture_exec_unavailable`; reused: `gesture_not_authorized`/`gesture_not_playable`/`gesture_revision_stale` (ST-44) |
| `Git` shells out with an argument vector, no shell | ST-33 | the command itself is the only `sh -c` in the code base: its text comes only from the authorized gesture |
| Conformance runs every non-pilot action with minimal input through the binary | ST-33 F-1 | `run` and `recover` must refuse deterministically on a minimal input (unknown gesture) before any process or git call |

## Processes and the lease

```
CLI / MCP: agents.gesture.run <g>
   -> spawn `arbitre agents exec <g> --store <path>` detached (own group, stdin null, stdout piped)
   <- one line: "taken" | "refused <error id>"          (the requester waits for this line only)

envelope (agents exec):
   open <data>/exec/<g>.log (append, 0600) ; Lease<Taken> = try_lock           -- refuse: running
   stale `executing`: recover it, then REFUSE this request (no relaunch in the same call)
   checks 3..6 of RG-ST37-1.1                                                  -- refuse: drop lease
   write executing{started}; RECHECK authorization (write-then-recheck)          -- refuse: clear, drop lease
   Lease<Running> = launch `sh -c <cmd>` (stdout/err = the locked file, new group)
   write executing{pgid}; print "taken"; close stdout pipe
   wait: child exit | D_exec | `interrupt` seen   (poll, short sleep)           -- no timer thread
   Lease<Finished> = stop group if needed; wait lease free (descendants)
   copy check ; settle ; one apply (outcome, executing cleared, authorization, status) ; apply pending source read
```
- **The lock is on the open file description.** The envelope's own descriptor and the command's inherited ones share it; the envelope keeps its copy until the child is reaped, so the lease never lapses between the lock and the launch. If the envelope dies, the command's copies keep it.
- **Free lease means group gone.** The group id is signalled only while the lease is held, so a recycled id is never hit.
- **Interrupt** (`agents.gesture.interrupt`, pilot_only): reads `executing.pgid`, writes `interrupt`, stops the group. Runs inside whichever process dispatches the catalogue action (`serve` for the interface, a test context in-process); `serve` has no executor code.
- **Environment**: the command gets the requester's environment minus `ARBITRE_*` (Q-ST37-3 pending).
- **Recovery** (v2): triggers are the take, `agents.exec.recover`, the end of `interrupt`, and a live read-only derivation in ST-44's reading; pure decision from `(probe, executing, last_outcome)`; the action and the take call the same function.
- **No daemon, no RPC**: processes meet only in the store and the lease file (archi decision 9).

## Typestate decision (asked for by the lane brief)

**Chosen: typestate for the in-process lifecycle, three plain structs moved by value, no generic parameter, no marker traits.**

```
Lease::take(path) -> Result<Taken, Busy | Unavailable>       // flock acquired
Taken::launch(cmd, cwd) -> Result<Running, LaunchError>      // consumes Taken; the only way to start
Running::wait(deadline, stop: &dyn Fn()->bool) -> Finished   // consumes Running; stops the group at the deadline or on request
Finished { result, cause, code }                              // the only input of `settle`
```
What the compiler really guarantees here: (1) a command can only be launched from a lease that was taken (no launch without the lock); (2) an outcome can only be built from a `Running` that was waited for, once (no double outcome, no outcome from a lease never run); (3) a `Taken` dropped on a refusal releases the lock (RAII), so the refusal paths of RG-ST37-1.1 cannot leave it held. What it does not give: the states are per process; recovery after a restart reads the disk (probe), so `held`/`free`/`lost` are runtime facts and stay a plain enum `Probe`. Cost: about 40 lines, no dependency. Recorded as choice; the DA may challenge it. Rejected: a generic `Lease<State>` with `PhantomData` (same guarantees, more syntax).

## Data layout

Extension `agents/gesture/<id>` (see specs): `executing`, `interrupt`, `last_outcome` written here; `authorized`, `stale` cleared through ST-44's writers; `pending_source_read` read and cleared (ST-34). Setting `agents/settings/pilot.d_exec_secs` (default 1800), read, never written here (the settings action is ST-36's). File `<data>/exec/<g>.log`, `<data>` = directory of the store file.

## Classification DDD

| Component | Zone | C-TDD rigor |
|---|---|---|
| `exec.rs` (take order, settle, recovery decision, copy_in_use) | Core (security of the run) | Full; properties |
| `lease.rs` (flock, launch, stop) | Core (security, exclusivity) | Full; real processes |
| `wiring/agents_exec.rs`, `main.rs` line | Supporting | Std; acceptance through the real binary |
| `crates/sources` | Generic | untouched |

## Dependencies

Internal: ST-44 `conform`, `Extension`, `Outcome`, stale writer, reading (PR 1 and PR 3 merged first); ST-33 `Settings`, `Repo`; foundation `playable`. External: `sh`, `git` (already used), `kill` (decision 3). Contact point with ST-34: field `pending_source_read` and a reconcile function; no contract exists yet, a contract test pins it when ST-34 lands.

## Constraints

- **Frozen contract**: no change to `ActionDescriptor`, `Context`, `ModuleStore`. `interrupt` uses the existing `pilot_only` flag.
- **Conformance**: `run` and `recover` are in the CLI/MCP catalogue; `interrupt` is not (accepted in `UiUser` context). `recover` writes only module fields, deterministic under `ARBITRE_TEST_NOW`.
- **Platform**: `flock` semantics and process groups are Unix (macOS, Linux CI). `File::try_lock` needs Rust 1.89, the workspace pins 1.99. No Windows build in V1.
- **Clock**: the machine's clock, from `Context.clock`; tests set `D_exec` to a few seconds.
- **Output file** is not size-bounded (`ponytail:` rotation when a real command fills the disk).
- **No network**, no new listening socket.
- **Collisions**: `wiring/agents.rs` (lane A only, sequential), `main.rs` (one line, appended), `CONTRIBUTING.md` (error ids, glossary rows: add-only). `serve/` untouched.

## Decisions taken (architect, minor, reversible)

1. **Pure decision, impure sequencing**: take order and settle take their facts as values; the wiring reads, calls, writes.
2. **Envelope keeps its descriptor until the child is reaped**, then waits for the lease to be free; there is no separate "heartbeat".
3. **Stop by the `kill` binary** (`kill -TERM -- -<pgid>`), not `libc::killpg`: no use of a dependency outside `serve`'s declared set, archi wording. Upgrade: `libc` if the spawn cost or its failure modes matter.
4. **Polling wait** (50 ms, `try_wait` and `try_lock`) in the envelope: it is short-lived and only one per run; `ponytail:` a `waitpid`-based wait is the upgrade if CPU use shows.
5. **One `Finished` to `settle` path** for exit, timeout, interrupt and lost, so PROP-ST37-4 (exactly one outcome) has one place to hold.
6. **Requester gets "taken" or the refusal from the envelope's first stdout line**, not from polling the store, so a refusal is deterministic.

## Anti-patterns detected

| Anti-pattern | Localisation | Impact | Recommendation |
|---|---|---|---|
| `agents.rs` already 839 lines (1100 after ST-44's child files) | `wiring/agents.rs` | descriptors for 3 more actions | child file; descriptors added in one block |
| `Git` stubs for ancestry/worktrees | `crates/sources` | none for ST-37 | none |
| Source reads during a run have no writer yet (`pending_source_read`) | ST-34 absent | RG-ST37-4.2 untestable without it | simulated field in tests; contract test at ST-34 |
| `executing` set by the envelope, read by ST-44 guards | two stories, one field | a crash between `executing` write and launch leaves it set | recovery treats a free lease with `executing` and no outcome as lost (covered by PROP-ST37-3) |
