# Implementation plan: ST-38a, Sessions (v2)

(The `planner` skill returned instructions only; applied by hand.) v2 folds DA iteration 1 (`05_da_review.md`, `history/04_plan_v1.md`): F-1 (two variables, token never stored), F-2 (lock file for the cap), F-3 (stop specified, RG-ST38a-1.6), F-4 (session files outside the copy), F-5 (`base`), F-6 to F-8. Specs v2 amended accordingly. Sum of tasks 375 min against 346 in the frame (+29: lock, stop, `base`).

## Traceability
- Inputs: `01_story.md`, `02_specs.md`, `03_archi.md`, `s7_replay.md`; frame `.ctdd/cadre/04_plan.md` v4.1 § ST-38a (M, arbitration high, 346 min), collisions table (`serve/` and `arbitre-sources` pass to lane A).
- Mutation testing is **suspended this sprint** (`AGENTS.md`); tests assert exact values and boundaries; each is tried once against a broken variant and the PR says so.
- No code before Quentin's arbitration (`arbitrations.md`); defaults in the specs hold until then.

## Technical context
Rust 2024, std only, `proptest` (shared dev-dependency), real `git` in tests, `SimLauncher` + `Clock` for the state rules, recorded fixtures for the adapter. No new crate or dependency.

## Pre-plan analysis
- **Over-engineering avoided:** no hooks (`PermissionRequest`, `Notification`) for the permission wait: `agents --json` already shows it in under 10 s (S7); no heartbeat or daemon; no `resume`/`send_reply` in the port yet; no screen.
- **Under-engineering risk:** treating a failed read as "vanished" (specs 2.3); counting live sessions outside the insert transaction (2.1.1).
- **Risks:**

| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | `agents --json` shape changes | Medium | state lies | fixtures, unknown + watched on any unmapped value |
| R-2 | `claude` refuses `--bg` in the copy (trust) | Medium | no launch | `Untrusted` error with the instruction; A1/S7 arbitration |
| R-3 | Live contract run needs Quentin's login and accord | High | adapter unproven | `#[ignore]` test + A6 |
| R-4 | `N_sessions` race between processes | Medium | cap exceeded | count and insert in one `apply_items` (T-4) |
| R-5 | Setting sources choice changes how often sessions block | Medium | UX | A2 decides; contract run measures |

## Tasks

### T-1 : Pure session rules
- **Zone:** Core / Full. **Refs:** RG-ST38a-1.2, 1.3, 1.4, 2.1, 2.2, 3.1; INV-ST38a-1..5.
- **Deps:** none.
- **Deliverable:** `crates/agents/src/session.rs`: `State`, `Report`, `state_of`, `map_observation`, `check_start`, `identify`, `alert_transition`, `watched_rules`, name validation, copy and branch naming.
- **Done when:** unit and `proptest` tests with literal values: age = `A_session` fresh, +1 s unknown; no report unknown; every state follows every state; one alert per entry; unknown vocabulary gives unknown + watched; capability tables. **Size** M.

### T-2 : `Launcher` port and `SimLauncher`
- **Zone:** Core (types) Full, sim Std. **Refs:** RG-ST38a-1.1, 2.2, 2.3, 2.5, 3.1; PROP-ST38a-1, 3, 4.
- **Deps:** T-1.
- **Deliverable:** `crates/agents/src/launcher.rs`: trait, `LaunchSpec`, `Observation`, errors, `SimLauncher` (accept, refuse, untrusted, hang, vanish, scripted state changes over the `Clock`).
- **Done when:** sim tests cover each scripted behaviour; PROP-ST38a-1 (permission wait ≤ 60 s) written against the sim and the pure rules. **Size** M.

### T-3 : Real `Repo::worktree_add/remove/list` in `Git`
- **Zone:** Supporting / Std. **Refs:** RG-ST38a-1.1(4), 1.2.
- **Deps:** none (parallel with T-1/T-2).
- **Deliverable:** `crates/sources/src/git.rs`: `git worktree add -b <branch> <path> <base>`; `remove` without `--force` (a copy with changes is refused, never destroyed: ST-39 RG-28.3); `list --porcelain`, sorted. Removes `NOT_IMPLEMENTED`. `base` passed by the caller (default: repo head, read with the existing `head`).
- **Done when:** tests in a real temporary repo: add creates path and branch at `base`; second add on the same path fails without side effect; remove refuses a modified copy and removes a clean one; list sorted; path with spaces; detached head as `base`. **Size** M.

### T-4 : Start, list, stop actions and the settings
- **Zone:** Supporting / Std. **Refs:** RG-ST38a-1.1, 1.3, 1.5, 2.4; PROP-ST38a-2, 3.
- **Deps:** T-1, T-2, T-3.
- **Deliverable:** `wiring/agents_session.rs` (`agents.session.launch`, `.list`, `.stop` per RG-ST38a-1.6), descriptors and `#[path]` line in `agents.rs`; the lock file `<data>/sessions.lock` held from count to insert; settings fields and pilot-only `agents.settings.session-limit`; error ids and their lines in `CONTRIBUTING.md`; session files under `<data>/sessions/<id>/` (0600, outside the copy).
- **Done when:** acceptance tests with the real binary and the sim: concurrent starts at `N-1` (two processes) give one success; every refusal step leaves no record, no copy (PROP-ST38a-3); the `LaunchSpec` received by the sim carries identity, own tool server only, mode `default`, sandbox as asked, copy as directory (F-7); `sandbox_downgrade`, `sandbox_unsupported`, `copy_in_use`, `session_not_live` refused; conformance with minimal input refuses before any process; settings action refused by the CLI and absent from help; no stored field holds the token (INV-ST38a-6). **Size** L.

### T-5 : Verified deposit
- **Zone:** Supporting / Std. **Refs:** RG-ST38a-1.4, RG-21.10; PROP-ST38a-5.
- **Deps:** T-4.
- **Deliverable:** edit of the deposit path in `agents.rs`: read `ARBITRE_SESSION_TOKEN` (wiring only; `Context` untouched), `identify` against `ARBITRE_SESSION`, set `verified`; `identity_mismatch`; CLI and MCP surfaces; the token is never echoed in rows or errors.
- **Done when:** matrix rows 8 to 10 through the real binary: verified with identity, refused for another session's id, unverified without; previous deposits unchanged. **Size** M.

### T-6 : Poll loop and alerts
- **Zone:** Supporting / Std; loop line Gen. **Refs:** RG-ST38a-2.1 to 2.5; PROP-ST38a-1, 4.
- **Deps:** T-2, T-4.
- **Deliverable:** `agents.session.refresh` (read under `T_read`, pure rules, one apply of the changes), loop thread at `P_session`, one registration line in `serve/refresh.rs`.
- **Done when:** with the sim: wait alerted once ≤ 60 s; failed read leaves sessions unchanged and ages them; vanished session gets the alert and keeps its gestures; hung read killed at `T_read`; no write when nothing changed; no poll for a while ages states to unknown and changes nothing else (F-8). **Size** M.

### T-7 : Claude Code adapter on fixtures
- **Zone:** Generic / Gen. **Refs:** RG-ST38a-2.1 mapping, 1.1(6), 1.5; R-1, R-2.
- **Deps:** T-2.
- **Deliverable:** `adapters/claude_code.rs`; fixtures from S7 (background, interactive, waiting, blocked, stopped, failed, unknown value, garbage); argument vector builder with `--` before the prompt; trust-refusal and copy-note parsers.
- **Done when:** fixture tests for each shape; the argument vector asserted literally (`--bg`, `--name oa-<session>`, `--strict-mcp-config`, `--mcp-config`, `--settings`, `--permission-mode default`, `--` before the prompt, never the token on the command line); trust refusal gives `Untrusted`. **Size** M.

### T-8 : Local contract test and docs
- **Zone:** Gen. **Refs:** R-3; plan "Accord d'exécution".
- **Deps:** T-7, A6 answered.
- **Deliverable:** `#[ignore = "ST-38a: local, needs Claude Code login"]` test: start in a scratch trusted repo with the cheapest model and low effort, see state, stop, remove; `docs/decisions/ST-38a-launcher.md` (S7 deltas, watched rules, setting sources, why own loop); doc line in `CONTRIBUTING.md` for the ignored test.
- **Done when:** the test passes once on the Mac with Quentin's accord; cost and `agents --json` call time recorded in the decision record. **Size** S.

## Order
```
T-3 ─────────────┐
T-1 → T-2 ─┬─ T-4 → T-5
           ├─ T-6 (after T-4)
           └─ T-7 → T-8
```
Sum: T-1 40 + T-2 40 + T-3 50 + T-4 95 + T-5 35 + T-6 45 + T-7 45 + T-8 25 = 375 min (frame 346); human-scale, agent time lower. PRs: (1) T-1, T-2, T-3; (2) T-4, T-5; (3) T-6, T-7, T-8.

## Invariants mapping
| Item | Tasks | Check |
|---|---|---|
| INV-ST38a-1, 3, 4, 5 | T-1, T-6 | proptest on pure rules |
| INV-ST38a-2 | T-1, T-3, T-4 | two real worktrees, distinct paths and branches |
| PROP-ST38a-1 | T-2, T-6 | sim + clock |
| PROP-ST38a-2 | T-4 | two processes, real store |
| PROP-ST38a-3 | T-2, T-4 | refusal at each step |
| PROP-ST38a-4 | T-6 | sim vanish and stop |
| PROP-ST38a-5 | T-5 | real binary |
| INV-124, 125, 133, 161, PROP-35, 36 (frame) | as above | |

## Zones (`zones.toml`)
Full by omission: `crates/agents/src/{session,launcher}.rs`. Std: `wiring/agents_session.rs`, `crates/sources/src/git.rs`. Gen: `adapters/claude_code.rs`, `serve/refresh.rs`.
