# ST-37: executor and lease

Status: accepted (Quentin's arbitrations Q1 to Q3, 2026-12-05). Cycle files: `.ctdd/stories/ST-37/`.

## What it does

`arbitre agents gesture run --gesture <id>` runs the command of a gesture the pilot authorized, once, as authorized, in the working copy, with no new go. It never runs anything else: the command is the stored text, tied to the authorized fingerprint (`exec::bound` checks the fingerprint names that command and directory).

## Decisions

1. **The lease is a lock on the output file** (`<data>/exec/<id>.log`, mode `0600`). The command inherits the descriptor as its standard output and error, so the lock lives as long as any process of the group has the file open and the kernel frees it with the last one. No PID file, no heartbeat, no guess about a dead process. The envelope itself holds nothing after the launch: the lease is the group's. Verified on macOS (probe test `r1_...` in `crates/agents/tests/lease.rs`).
2. **One short-lived envelope process per take** (`arbitre exec-envelope <id> --store <path>`), spawned detached by the `run` action. No daemon, no RPC: processes meet in the store and the lease file. The requester waits at most 10 s for its first line (`taken` or the refusal with its data, e.g. blockers), then answers `taking`. The hidden word is not `agents exec <id>` as the specs drafted: `agents exec recover` is a catalogue group, so the envelope takes a first word of its own, handled before parsing like `mcp` and `serve`.
3. **Typestate for the lifecycle in one process**: `Taken` (lease held) -> `Running` (launched) -> `Ended`. A command cannot start without the lease, a refusal drops the lease (RAII), an outcome comes from one `wait` only. Three plain structs, no generic marker.
4. **Write `executing`, then recheck** the go (taker rule) before launching: a revoke, send-back or redeposit between the check and the write is caught. Residual window: a revoke that read `executing` empty and writes after the recheck, ST-44's field-level last-writer-wins. `ponytail:` a store-level compare-and-set if it matters.
5. **A request that finds a lost run closes it and refuses** (`gesture_outcome_recovered`): it never launches in the same call. Recovery is also `agents exec recover` (try-lock, never waits) and the end of `interrupt`; the reading of ST-44 says "run agents exec recover" for a run whose process is gone (read-only).
5b. **No re-run on an unknown outcome (ST-72)**: after the taker rule, `take_checks` refuses `gesture_outcome_unknown` while a go is held and `last_outcome` is `unknown` with `at >=` the go's `at` (milliseconds; equal locks). `settle` still keeps the go after a non-critical unknown run; the refusal is the guard, in the one seam all callers (CLI, MCP, page route) pass through. Unlock: withdraw and grant again (a later `at`); `agents exec recover` only records unknown, so it never unlocks. Story: `.ctdd/stories/ST-72/`.
6. **After the command ends, the envelope takes the lease again** and keeps it until the outcome is written, so no other take starts in between. `ponytail:` a take landing in the microseconds between the last holder's exit and this re-take sees `executing` with a free lease and writes a `lost` outcome that the envelope then overwrites with the real one.
7. **Stop by group, only while the lease is held** (`SIGTERM`, 5 s, `SIGKILL`, via the `kill` binary, never a group id of 0 or 1): a free lease means the group is gone, so a recycled id is never signalled. `libc::killpg` would remove a spawn per stop; upgrade if the cost matters.
8. **Environment** (Q3 a): the requester's environment minus every `ARBITRE_*`, plus `GIT_TERMINAL_PROMPT=0`, `GH_PROMPT_DISABLED=1`, `TF_INPUT=0`; standard input is `/dev/null`.
9. **`D_exec`** (Q1 a): one setting, `agents/settings/pilot.d_exec_secs`, default 1800 s; an unreadable or zero value gives the default. Nothing writes it yet (ST-36's settings action), tests write the record.
10. **Output file** (Q2 a): kept with the work item, removed by ST-39's cleanup; appended across runs with a header line per run; `ponytail:` no rotation.
11. **Settling** (RG-ST37-3.2): success closes the item and consumes the go; failure or unknown on a critical target consumes the go and leaves the item playable; on a non-critical target keeps the go. An unreadable `critical_targets` counts as critical. A group stopped by us is `unknown` whatever the shell's exit status.
12. **Alerts** are signals deposited by the envelope after the outcome (a module cannot write signals). A run closed as lost by `recover` or by a take writes no signal: the reading shows the outcome. `taken_at` (never cleared) answers ST-34's "done outside the executor" test.
13. **Interrupt** is `pilot_only`: the action records `interrupt`, signals the group from the recorded `pgid`, waits up to 6 s for the envelope, and closes the run itself if the envelope is dead. It never goes through `serve`.

## Ceilings

- A command that daemonizes and redirects its own output away can outlive the lease (case 17). A cgroup or `launchd` job per run would catch it; not built.
- Identity is declared (session, chantier, `--as-pilot` on the hidden process): it stops an accidental cross-chantier run, not an adversary. A declared chantier names one work item: two projects that hold the name need `--project`, and a gesture tied to a work item (its proven depositor's, else its copy's) answers that key only (`docs/contract/ST-37.md`). What authorizes a run is the go on the fingerprint and a copy that still conforms.
- An untracked or ignored file edited after the go does not stop the run (accepted).
- The store path of the envelope is read from the arguments of the requesting process (`--store`, `ARBITRE_STORE`, default); a surface that opens another store than its own arguments name would put the files elsewhere.
- `pending_source_read`: ST-34 has no writer yet. The executor reads the field after the outcome; the value `closed` closes the item, any other value only clears it. A contract test pins this when ST-34 writes it.
- The first line of the envelope is read in a thread; a requester in a long-lived process (MCP) keeps one thread per run until the envelope exits.
