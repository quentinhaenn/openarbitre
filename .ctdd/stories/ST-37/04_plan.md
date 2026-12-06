# Implementation plan: ST-37, Executor and lease (v2)

v2 folds DA iteration 1 (`05_da_review.md`, `history/04_plan_v1.md`): F-1 (a recovering request refuses, never launches), F-2 (write `executing`, then recheck), F-3 (recovery triggers: take, action, end of interrupt, live reading; requirement on ST-36/ST-38a), F-4 (`ARBITRE_*` stripped, Q-ST37-3), F-5 to F-9. Specs v2 amended accordingly.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST37-*, INV-ST37-*, PROP-ST37-*, D-1 to D-5), `03_archi.md` (decisions 1 to 6, typestate); frame `.ctdd/cadre/04_plan.md` v4.1 § ST-37 (M, arbitrage forte, 346 min), collisions table.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it. A catch-up session runs `cargo mutants --copy-vcs=true --jobs 1` on `crates/agents/src/{exec,lease}.rs` (Full). Tests assert exact values and boundaries to make that cheap; every test is tried against one broken variant and the PR says so.
- Sum of the tasks: 390 min against 346 in the frame: +44 for the real-process test harness and the recovery action, which the frame sum did not list. Human-scale estimates; agent time is lower (arbitration, not typing, is the bottleneck).

## Technical context
- **Codebase**: `arbitre-agents` (ST-33, ST-44), `wiring/agents*.rs`, `Git` adapter, test harness `crates/cli/tests/support/`.
- **Stack**: Rust 2024, std only (`File::try_lock`, `CommandExt::process_group`), `proptest` (shared dev-dependency), real `sh` and `git` in tests; **no new dependency, no new crate, no CI graph row**.
- **Patterns**: pure rules + thin wiring; child wiring file by `#[path]`; one atomic `apply_items`; field text canonical JSON; error ids add-only.
- **How pilot-only is tested**: `interrupt` is refused by the CLI; its success path runs **in-process** with a `UiUser` context on a real store (the pattern of ST-44 `agents_pilot.rs`); CLI-level tests assert absence from help and the `pilot_only` refusal. `run`, `recover` and the envelope are real-binary acceptance tests.

## Pre-plan analysis

### Over-engineering detected
- A heartbeat or PID file beside the lease: rejected, the lock on the output file is the lease (archi 9).
- A cgroup or `launchd` job per run to catch daemonizing commands: the specs name this ceiling; not built (`ponytail:` in `lease.rs`, upgrade path in the PR body).
- A generic `Lease<State>` typestate with markers: not built; three plain structs (archi).
- A scope table for `D_exec`: one setting (Q-ST37-1).

### Under-engineering detected
- `executing` has two writers over time (envelope, recovery), never at once: the lease is held while the envelope writes, and recovery runs only on a free lease and rewrites under the same lease take (RG-ST37-1.1 step 2). Recovery by the `recover` action takes the lease too (try, never wait), so it cannot race a live take.
- ST-44's guards test `executing` only; a crash between lease and `executing` write leaves a held-then-freed lease with no field: harmless (nothing to recover, take possible).
- Source reads during a run have no writer until ST-34: T-6 is the last task and may be deferred.

### Risks identified
| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | `flock` shared through inheritance does not behave as the archi assumes on macOS (e.g. `sh -c` closes or dups descriptors) | Low | Whole design | **First step of T-2 is a 30-line probe test** with real `sh`: lock, kill the parent, check the child holds it; red here = stop and report |
| R-2 | Flaky timing tests (sleep, `D_exec`) | Medium | Red CI | `D_exec` of 1 to 2 s in tests; wait with a bounded poll for state, never a fixed sleep; each real-process test has a hard timeout |
| R-3 | ST-44 PR 1 and PR 3 not merged when ST-37 starts coding | Medium | Blocks T-1 | phase 6 starts after they merge (frame edge ST-44 -> ST-37); rebase otherwise |
| R-4 | ST-34 contract for `pending_source_read` unknown | High | T-6 | T-6 implements against a field contract in the specs, with a simulated writer; real writer pinned by a contract test when ST-34 lands |
| R-5 | Orphan `sh` processes left by failing tests on the Mac | Medium | Disk, CPU noise | tests kill their groups in `Drop`; a leak check at the end of the suite lists leftover `sleep` markers |
| R-6 | `kill` binary missing or different on a minimal CI image | Low | Stop fails | probe in T-2; fallback `libc::killpg` is a recorded amendment, not done silently |
| R-7 | Wiring file size | Low | Review | `agents_exec.rs` is a child file |
| R-8 | Nobody calls recovery at `serve` start before ST-38a/ST-36 | High | A lost run stays "running" and freezes ST-44's guards until a take, `recover` or `interrupt` | the reading says what to run; requirement written into the ST-36 and ST-38a stories (the report lists it as a coupling) |

## PRs (merge commits only, in order)

- **PR 1, pure rules (T-1, ~90 min)**: no visible behaviour. Opens after ST-44 PR 1.
- **PR 2, lease and run (T-2 to T-5, ~240 min)**: the executor end to end; opens after ST-44 PR 3. If review size is too large, split after T-3 (T-2, T-3 / T-4, T-5).
- **PR 3, source read and docs (T-6, T-7, ~60 min)**: after ST-34's contract, else T-7 alone goes out and T-6 follows.

## Tasks

### T-1 : Exec rules, pure (PR 1)
- **Zone**: Core (Full). **Refs**: RG-ST37-1.1 (order), 1.2, 3.2, 3.3 (decision), 3.4, 4.3, 2.2 (decision); INV-ST37-1, 3, 5; PROP-ST37-5 (pure part), PROP-ST37-3 (decision).
- **Dependencies**: ST-44 PR 1.
- **Description**: `crates/agents/src/exec.rs` (v2: step 2 returns the refusal `gesture_outcome_recovered`; step 7 is write-then-recheck as a pure `recheck(facts)`; the stop-by-us rule for exit status): `Facts` for a take (extension, item, playable, blockers, copy state as value, settings, caller, now); `take_checks(...) -> Result<(), Refusal>` in the order of RG-ST37-1.1 steps 3 to 6; `allowed(caller, g)`; `Settlement` and `settle(result, critical)`; `Recovery` decision from `(Probe, Extension)`; `copy_in_use`; codecs for `interrupt`, `executing{pgid}`, extension of `last_outcome` (`cause`, `code`) on top of ST-44's `Outcome` (added keys only); exit status mapping; error ids in `refusal.rs`; `d_exec` reader from settings text (default 1800).
- **Deliverable**: `exec.rs`, `refusal.rs` ids, tests `crates/agents/tests/exec.rs` (literal vectors for the whole settle table, each refusal of the take order in order, proptests: settle total, order stable, `allowed` symmetric under control characters).
- **Completion**: INV-ST37-1, 3, 5 and PROP-ST37-5 pure part green; no I/O in the file; wrong case tried on `settle` (swap critical branch) and on the order of steps 4 and 5.
- **Effort**: L (90 min).

### T-2 : Lease typestate and process group (PR 2)
- **Zone**: Core (Full). **Refs**: RG-ST37-2.1, 3.1, 3.5, 1.3; INV-ST37-2, 6; PROP-ST37-1, 2, 7.
- **Dependencies**: T-1.
- **Description**: `crates/agents/src/lease.rs`: `Lease::take`, `Taken::launch`, `Running::wait`, `Finished`; `probe(path) -> Probe{Held, Free}`; `stop_group(pgid)` (TERM, grace 5 s, KILL) via the `kill` binary, only while the lease is held; log file creation `0600`, id charset check. **Step 0: the R-1 probe test**.
- **Deliverable**: `lease.rs`; `crates/agents/tests/lease.rs` with real `sh`: command output lands in the file; N=8 parallel `take` gives one; kill of the parent process keeps the lease held while a grandchild lives; lease free after the last holder exits; timeout stops the group (including a grandchild `sleep`); `SIGTERM`-ignoring command is killed; a free lease never signals; mode `0600`.
- **Completion**: PROP-ST37-1, 2, 7 and INV-ST37-2, 6 green on the Mac and on Linux CI.
- **Effort**: L (70 min).

### T-3 : Run action and envelope (PR 2)
- **Zone**: Supporting (Std) around Core pure calls. **Refs**: RG-ST37-1.1, 1.2, 1.3, 3.1 to 3.3, 4.1; INV-ST37-2, 4; PROP-ST37-4, 5.
- **Dependencies**: T-1, T-2, ST-44 PR 3.
- **Description**: `wiring/agents_exec.rs`: action `agents.gesture.run` (detached envelope, reads its first line), envelope body (steps of the archi flow, one apply for the outcome), hidden `agents exec <g>` line in `main.rs`, descriptors and `#[path]` line in `agents.rs`; settle writes through ST-44's stale writer and field writers; calls `conform` after the run.
- **Deliverable**: `agents_exec.rs`, `crates/cli/tests/agents_exec.rs` (real binary, real git repo, real `sh`): success, failure non-critical and critical, timeout critical and non-critical, commit during the run, two simultaneous requests, stale head, dirty tracked file, deleted copy, blocker reopened, other chantier, not authorized, git failing, unauthorized fingerprint, guards while running (withdraw, done, redeposit refused), outcome read through `agents reply`, first conformance run before anything else.
- **Completion**: matrix rows 1 to 12 (including 4, 10, 11, 11b, 11c), 18 to 26 green; PROP-ST37-8 and 9 green (the interleaving through a test-only hook between steps 6 and 7, `cfg(any(test, feature = "sim"))`); the run action refuses unknown or malformed gestures before spawning; first-line wait bounded at 10 s (test with a stalled envelope stub); the command's environment holds no `ARBITRE_*` (a command printing `env`); conformance passes with the new actions; no process left after the suite.
- **Effort**: L (90 min).

### T-4 : Recovery (PR 2)
- **Zone**: Core decision, Supporting wiring. **Refs**: RG-ST37-2.2, 3.4; PROP-ST37-3.
- **Dependencies**: T-3.
- **Description**: `recover(g)` called at take step 2 (which then refuses), by action `agents.exec.recover` (all gestures with `executing`; try-lock, never wait), and by `interrupt` after the stop; one added row in ST-44's `reply.rs` reading table derives "outcome lost" live (read-only, `Probe` passed as a value; touches an ST-44 file, same lane, sequential).
- **Deliverable**: wiring + tests: envelope killed with the command alive (held, no outcome); command ended afterwards (recovery: `unknown/lost`); both gone; twice; recovery racing a live take.
- **Completion**: matrix rows 13 to 15 and 31 green; the reading of a lost run shows the recover instruction without writing.
- **Effort**: M (40 min).

### T-5 : Interrupt (PR 2)
- **Zone**: Core (security surface), Std wiring. **Refs**: RG-ST37-5.1; INV-ST37-7.
- **Dependencies**: T-3.
- **Description**: action `agents.gesture.interrupt` `pilot_only`; the envelope polls for `interrupt` and stops the group.
- **DA iteration 2 (F-10, F-11)**: `interrupt` waits for the lease release (grace plus 1 s) before calling `recover`; T-2 adds "probe of a missing file creates no file and reports Free".
- **Deliverable**: in-process test with `UiUser` context on a real store and a running real `sleep`; CLI test: absent from help, refused with `pilot_only`; row for `SIGTERM`-ignoring command; not running; starting (no `pgid`).
- **Completion**: matrix rows 27 to 30 green.
- **Effort**: M (40 min).

### T-6 : Source read applied after the outcome (PR 3)
- **Zone**: Supporting. **Refs**: RG-ST37-4.2; PROP-ST37-6.
- **Dependencies**: T-3, ST-34 contract.
- **Description**: after the outcome apply, read `pending_source_read`, call the reconcile function, clear the field, once.
- **Deliverable**: wiring + test with a simulated writer; contract test when ST-34 lands.
- **Completion**: PROP-ST37-6 green (applied once, none if absent).
- **Effort**: S (30 min).

### T-7 : Docs, state, PR bodies (PR 3)
- **Zone**: Supporting. **Deliverable**: `CONTRIBUTING.md` error ids and glossary rows (add-only), `docs/decisions/ST-37-executor.md` (the why: lease on the output file, typestate choice, ceilings including the daemonizing command of row 17 and the ST-44 field-level race, `kill` vs `libc`), `.ctdd/stories/ST-37/{state.json,pr_body.md}`, README line.
- **Completion**: ids listed match `refusal.rs`; decision file referenced by the code comments (one line each).
- **Effort**: S (30 min).

## Execution order

```
ST-44 PR1 -> T-1 (PR1)
ST-44 PR3 -> T-2 -> T-3 -> T-4 -> T-5 (PR2)
ST-34 contract -> T-6 -> T-7 (PR3)
```

## Invariants and properties mapped to tasks

| Id | Task | Verification |
|---|---|---|
| INV-ST37-1 (settle table) | T-1, T-3 | literal vectors + proptest; acceptance rows 18 to 22 |
| INV-ST37-2 (command bytes, cwd) | T-2, T-3 | command with unusual bytes run from a copy subdirectory |
| INV-ST37-3 (allowed) | T-1, T-3 | proptest + acceptance rows 1, 7 |
| INV-ST37-4 (guards while running) | T-3 | acceptance, in-process write of `executing` and a real run |
| INV-ST37-5 (copy in use) | T-1 | vectors |
| INV-ST37-6 (0600, charset) | T-2 | stat of the file; hostile id refused |
| INV-ST37-7 (interrupt pilot-only) | T-5 | conformance list and CLI refusal |
| PROP-ST37-1 (one take) | T-2, T-3 | N parallel real processes |
| PROP-ST37-2 (lease = group alive) | T-2 | `SIGKILL` of the envelope |
| PROP-ST37-3 (recovery) | T-1, T-4 | held, free, twice |
| PROP-ST37-4 (one outcome) | T-3 | exit, timeout, interrupt, lost |
| PROP-ST37-5 (take order, cleanup of refusals) | T-1, T-3 | refusal rows leave no lease, no `executing` |
| PROP-ST37-6 (source read) | T-6 | simulated writer |
| PROP-ST37-7 (stop only if held) | T-2 | free lease, no signal sent |

## Questions for Quentin

- **Q-ST37-1** `D_exec`: (a) one setting, default 30 min (recommended; a deploy or a build fits, a hung prompt is cut), (b) one per scope (draft 10, pre-production 30, merge 10, production 60 min), (c) no default, must be set first.
- **Q-ST37-3** Environment of the command: (a) the requesting process's environment minus `ARBITRE_*` (recommended for V1: `gh`, `kubectl` and cloud tools keep working; result may vary with the requester), (b) a fixed minimal environment (`HOME`, `PATH`, `USER`, `LANG`) plus what OpenArbitre is told to add (reproducible, may break tools that read tokens from variables), (c) the environment of `arbitre serve`.
- **Q-ST37-2** Output file: (a) kept with the work stream, removed by ST-39's cleanup (recommended), (b) removed at the next run of the same gesture, (c) kept forever.

## Arbitrations (Quentin, 2026-12-05)

- **Q1: (a)** one setting `D_exec`, default 30 min.
- **Q2: (a)** the output file is removed with the work item by the ST-39 cleanup.
- **Q3: (a)** the command runs in the requester's environment minus `ARBITRE_*`.
