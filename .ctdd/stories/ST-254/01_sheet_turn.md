# ST-254: Heavy commands take turns, nothing is left running, the idle server is quiet

## Intention

Heavy commands take turns, nothing is left running, and the idle server is quiet. Another item (st-2532) changes the router, delegation.rs and the hand-over messages at the same time: stay out of those. Read crates/agents/src/lease.rs and docs/decisions/ST-37-executor.md first.

Round 2, the pilot amend note: a deadlock guard for cargo inside cargo, the shim calls the absolute path of the running anvil, the pilot-only action that writes turn_lanes is named, and the quiet tick must not hide outside facts.

## Rules

**RG-254-1** — Heavy commands take turns. A `cargo` run by a session goes through a turn: the session PATH starts with a folder Anvil writes (`<data>/turn/`), holding one `cargo` shim (a shell script) that calls the absolute path of the running anvil — `std::env::current_exe` at the moment Anvil writes the shim, never a PATH lookup — as `anvil turn cargo ...`. That hidden command takes one of N machine-wide advisory locks (N is the pilot setting `turn_lanes` of the `agents/settings/pilot` record, default 1; lock files `<data>/turn/locks/<n>.lock`, taken with the `try_lock` pattern of `lease.rs`), waits while they are all taken and says so on standard error, then replaces itself with the real cargo found further in PATH (exec, the lock file descriptor staying open in it, so the kernel gives the turn back whenever the command ends, killed or not). Exit code, output and arguments are those of cargo. Deadlock guard: the holder sets a marker in the environment of the execed cargo and a nested cargo under the marker takes no turn (tests run cargo inside cargo); with N=1 a nested cargo still proceeds — tested.

**RG-254-2** — Fast commands do not take a turn. `cargo fmt`, `cargo metadata`, `cargo --version`, `cargo tree` (the fast list of `crates/agents/src/turn.rs`) exec the real cargo directly, no lock taken.

**RG-254-3** — The checks Anvil runs itself at a hand-over (the sealed tests of `run_sealed` in `agents_chantier.rs`) take the same turn: they go through `anvil turn cargo test ...`. `CARGO_BUILD_JOBS` is set for the session from the processor count divided by N (at least 1) unless already set in the environment.

**RG-254-4** — Nothing is left running. When a session has ended and its lease is free, a process still alive that (a) belongs to its recorded process group and (b) whose command line or working folder is inside its copy is an orphan: it is stopped (SIGTERM, then SIGKILL after the grace delay `STOP_GRACE_SECS` of `lease.rs`) and reported in the reconciliation output.

**RG-254-5** — A process that meets only one of the two conditions of RG-254-4 is reported and never signalled; a process whose pgid matches no session record is never touched.

**RG-254-6** — The idle server is quiet, store openings. In a reconciliation, `deliver_questions` reopens the store and checks its integrity once per pull request (`all_reviews`, `review_of`, `review_port::with`, `open_existing`). Open it once per run: one open store is shared by the whole run.

**RG-254-7** — The idle server is quiet, idle ticks, and no outside fact is hidden. When nothing changed in the store, no session is running and no outside fact is present, a tick does no work beyond noticing it: no store opening beyond the facts gather, no tool read, no forge read. An outside fact still makes the tick work, at today rhythm, exactly as today: an open pull request, a pending push, an owed or held launch, a late alert, a timer still armed — one test per fact. The quiet case is tested by counting the openings of the store, not the time.

## Constraints

- Pure rules in crates/agents, reads and writes in the wiring; no new dependency, no new loop, no daemon.
- No change to the protections of the machine, to priorities of other programs or to processes Anvil did not start.
- Stay out of `crates/agents/src/router.rs`, `crates/agents/src/delegation.rs` and the hand-over messages (`crates/agents/src/machine.rs`); ST-2532 changes them.
- New settings are pilot only: `turn_lanes` is written only by the pilot-only action `agents.settings.turn-lanes` (new, on the pattern of `agents.settings.exec-limit`) and listed in `crates/cli/tests/pilot_only/ST-254.txt`.
- English only, no screen change.
- The skeleton writes the red tests of every rule, wiring included, with throwaway processes and folders only.

## What can be undone

- The shim folder `<data>/turn/` and the PATH prefix: fully reversible; stop writing them and sessions revert to the ambient PATH.
- The marker variable: reversible; unset it and every cargo takes a turn again.
- The orphan sweep: reversible; remove the reconcile action. Processes already signalled are NOT reversible — a wrongly classified orphan is killed; the two-condition rule (RG-254-4) and the report-only rule (RG-254-5) exist to make this safe, and the sweep only touches processes whose pgid matches a recorded session group.
- The store-once change and the quiet tick (RG-254-6, RG-254-7): reversible; `StoreReviews::at` per call restored.
- The pilot setting `turn_lanes` and the action `agents.settings.turn-lanes`: reversible; an absent setting reads as default 1.

## Tasks

**T-1** — Pure turn rules and the setting read.
- Rules: RG-254-1, RG-254-2, RG-254-3
- Files: crates/agents/src/turn.rs, crates/agents/src/settings.rs, crates/agents/src/lib.rs
- Reuse: crates/agents/src/lease.rs (take, the try_lock pattern), the RunLimits pattern of crates/agents/src/settings.rs
- Brief: turn.rs is a new file and holds the pure rules: the fast-command list (fmt, metadata, --version, tree), the lock file naming (<data>/turn/locks/<n>.lock for n in 0..N) and the first-free lowest-n choice, the waiting message on standard error, the marker rule (the holder sets the marker in the execed environment, a nested cargo under it takes no turn; name the marker so the ANVIL_* scrub of the lease.rs launch cannot remove it), and cargo_build_jobs(processors, n) = max(1, processors / n). settings.rs gains TurnSettings { turn_lanes } read from the turn_lanes field of the agents/settings/pilot record; absent or invalid reads as default 1.

**T-2** — The pilot-only action that writes turn_lanes.
- Rules: RG-254-1, the pilot-only constraint
- Files: crates/cli/src/wiring/agents_pilot.rs, crates/cli/tests/pilot_only/ST-254.txt
- Reuse: EXEC_LIMIT_SET (agents.settings.exec-limit) in agents_pilot.rs, crates/cli/tests/pilot_only/ST-253.txt
- Brief: a new pilot-only mutating action agents.settings.turn-lanes writes the turn_lanes field of the agents/settings/pilot record (an integer of at least 1, bounded like d_exec_secs); ST-254.txt is a new file and lists agents.settings.turn-lanes. This is the action named in the constraints.

**T-3** — The anvil turn hidden command and the cargo shim.
- Rules: RG-254-1, RG-254-2
- Files: crates/cli/src/main.rs, crates/cli/src/modules.rs, crates/cli/src/wiring/agents_turn.rs
- Reuse: crates/agents/src/lease.rs (take, the poll tick), crates/agents/src/turn.rs, the hidden-word pattern of exec_envelope_if_asked in modules.rs
- Brief: main.rs dispatches a turn first word like mcp and serve. agents_turn.rs is a new file and implements anvil turn cargo <args...>: honor the marker first (no turn, exec the real cargo); read N from the pilot settings; try each lock file in order with try_lock; all taken, write the waiting message on standard error and poll at the lease tick; one taken, find the real cargo by scanning the PATH entries after the shim folder, set the marker in the environment and exec it with the lock file descriptor held open (inherited across exec, so the kernel frees the lock on any exit, killed or not). Fast subcommands (the T-1 list) exec the real cargo directly. The shim is a small shell script, written by Anvil, that execs the absolute path of the running anvil with turn cargo and the arguments.

**T-4** — Session launch: shim folder, PATH prefix, CARGO_BUILD_JOBS.
- Rules: RG-254-1, RG-254-3
- Files: crates/agents/src/adapters/vibe.rs, crates/agents/src/launcher.rs, crates/cli/src/wiring/agents_session.rs
- Reuse: run_env and kept_env of crates/agents/src/adapters/vibe.rs, crates/agents/src/turn.rs
- Brief: the session launch writes <data>/turn/ once (0700) with the cargo shim (0700, the absolute anvil path embedded) and prepends the shim folder to the session PATH; CARGO_BUILD_JOBS is set from the processor count and N unless already present in the kept environment. The claude_code adapter, router.rs, delegation.rs and machine.rs are not touched (ST-2532 owns them).

**T-5** — The sealed tests take the same turn.
- Rules: RG-254-3
- Files: crates/cli/src/wiring/agents_chantier.rs
- Reuse: crates/cli/src/wiring/agents_turn.rs, std::env::current_exe
- Brief: run_sealed spawns anvil turn cargo test ... (the absolute current_exe path) instead of cargo test ... directly, so the sealed tests queue on the same machine-wide locks as session commands.

**T-6** — Pure orphan rules.
- Rules: RG-254-4, RG-254-5
- Files: crates/agents/src/orphan.rs, crates/agents/src/lib.rs
- Reuse: crates/agents/src/lease.rs (stop_group, probe, kill_args, STOP_GRACE_SECS)
- Brief: orphan.rs is a new file and holds the pure classification: given a live process (pgid, command line, cwd), the session record (recorded pgid, copy path, ended lifecycle) and a free lease, decide Orphan (both conditions met: stop and report), ReportOnly (exactly one: report, never signal) or NotMine (neither: ignore). Copy containment is a path prefix match on the canonicalized copy path.

**T-7** — Orphan sweep wiring.
- Rules: RG-254-4, RG-254-5
- Files: crates/cli/src/wiring/agents_reconcile.rs, crates/cli/src/wiring/agents_session.rs
- Reuse: crates/agents/src/orphan.rs, crates/agents/src/lease.rs (stop_group, probe, session_lease_path)
- Brief: in reconcile, for each session record that has ended with a free lease (lease::probe on its session lease path), list the processes of its recorded process group, classify each with orphan.rs, stop the Orphan ones with lease::stop_group and collect every classification into a new orphans field of the reconciliation output. A process whose pgid matches no session record is never touched.

**T-8** — Store opened once per run; the quiet tick and its outside facts.
- Rules: RG-254-6, RG-254-7
- Files: crates/cli/src/wiring/review_port.rs, crates/cli/src/wiring/agents_delivery.rs, crates/cli/src/wiring/agents_reconcile.rs, crates/cli/src/store.rs
- Reuse: open_existing of crates/cli/src/store.rs
- Brief: StoreReviews gains a constructor that opens the store once and holds it for one reconciliation run; deliver_questions, all_reviews, review_of and review_port::with use it instead of StoreReviews::at(path) per call, so the integrity check runs once per run, not once per pull request. In reconcile, the quiet early return fires only when the gathered facts show no change, no session is running and no outside fact is present; an open pull request, a pending push, an owed or held launch, a late alert or a timer still armed each keep the tick working at today rhythm. The tests count open_existing calls through a test seam (the quiet case and one per outside fact), not wall time.

**T-9** — The red tests of every rule (skeleton phase).
- Rules: RG-254-1 to RG-254-7, all
- Files: crates/agents/tests/turn.rs, crates/agents/tests/orphan.rs, crates/cli/src/wiring/agents_turn_tests.rs, .ctdd/stories/ST-2542/zones.toml
- Reuse: the test patterns of crates/agents/tests/lease.rs and crates/cli/src/wiring/agents_delivery_tests.rs
- Brief: zones.toml is committed with this sheet (commit 99fa6143) and classifies the files of T-1 to T-8. The three test files are new. The skeleton phase writes the red tests, wiring included, with throwaway processes and folders only: turn lock taken, waiting, exec-replace, with throwaway lock files and a throwaway cargo script; the nested-cargo marker test with N=1 (a cargo inside a held turn proceeds, no deadlock); orphan classification with throwaway processes (a sleep spawned and killed by the test); the store-opening count and one test per outside fact of RG-254-7 through the seam of T-8.

## Delivery

One delivery: all tasks land in one PR. The cycle is Full (it touches scripts/full-paths.toml files: launcher.rs, agents_session.rs, agents_chantier.rs, agents_pilot.rs).
