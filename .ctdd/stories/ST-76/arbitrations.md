# Arbitrations for Quentin: ST-76

Defaults below are taken and the work continues; a different answer is cheap to apply.

## Closed

- **A-1 (budgets, caps, `check_command`)**: closed 2026-12-07. Budget alert and `check_command` cut (YAGNI); caps 3 and 2 are constants; no settings field added.
- **A-2 (idempotence key)**: closed 2026-12-07 by the pilot (F-2). Key `(work item, phase, round, task)` stored as add-only session fields `phase`, `round`, `task`; a launch for an existing key is refused `launch_exists`, also after restart.
- **A-3 (usage source)**: closed, moot: the budget is cut.
- **A-4 (story size)**: closed 2026-12-07 by the pilot (F-1). Size and cycle are confirmed by the pilot when validating `sheet`, pilot route behind presence; until then Full; no agent can choose Light.
- **A-6 (failed precheck goes back one phase)**: closed, replaced: prechecks run at `submit` and refuse it (`precheck_failed`); no send-back, no machine-made transition.

- **R-1 Refocus**: decided 2026-12-07 by the pilot. Per-task session orchestration is removed from ST-76 (no task chain, no `agents/plan` record, no `task`/`task-set`, no task in the key); per-task saving stays with `AGENTS.md` (one fresh subagent per plan task inside the code session's copy).
- **A-8, A-12, A-13**: closed, moot (no tasks, no chain).
- **A-10**: closed, answered: the pilot's validation of `sheet` is bound to a digest of the sheet it saw (`gesture_changed`); nothing is frozen.

## Kept

- **A-5 Existing work items and phase names.** ST-39 builtin names (`story, specs, plan, da, code, review`) become `sheet, da, skeleton, code, review`. Default: no migration, new work items only; a cycle set with `cycle-set` still wins.
- **A-7 Skeleton in the light cycle.** Default: none, as in `light-cycle.md`.

## New (defaults taken)

- **A-14 Branch of a launched phase (F-18).** Closed 2026-12-07 by the pilot: linear chain of per-phase branches (default). The pilot asked for the work item's own branch; a branch cannot be checked out in two copies and a launch never reuses a copy, so each phase's branch starts at the head of the previous phase's last submitting session's branch (a linear chain, one copy each). Alternative: one branch name per work item, previous copy removed first (risk: unpushed work).
- **A-15 Nine `zones.toml` corrected, not six (F-20).** Closed 2026-12-07 by the pilot: all nine (default). A search of every `zones.toml` found three more that lower a Full-paths path: ST-37 and ST-72 (`agents_exec.rs`), ST-36 (`presence.rs`, `lock.rs`). Default: correct all nine in T-1. Alternative: the six only (the rule judges changed files, so main stays green either way).

- **A-9 Retry after a crash bumps `round`.** `decide resume` is accepted on an `in_progress` phase whose sessions all ended without submit, so the key changes and the launch is allowed. Default: yes, pilot only. Alternative: an explicit `relaunch` action.
- **A-11 Light against a Full proposal.** Closed 2026-12-07 by the pilot: the pilot may lighten the cycle when he wants. Override allowed, pilot route behind presence only; the proposal's reasons are stored and the work item shows alert `cycle_lightened`. No agent can choose Light. Error id `light_not_allowed` dropped.

## Pass 3 folded in (2026-12-07, pilot decisions; no further devil's advocate pass)

- **F-24 Base commit.** Fixed: the phase `base` is a stored commit (sheet: the one matching the validated digest; later phases: the submitted head), the next copy starts there. `branch -d` only drops merged branches, so the commit stays reachable.
- **F-25 Light vs A-11.** Fixed: when the pilot lightened against Full files (`cycle_lightened`), the `code` precheck on Full files warns (submit result, progress screen) instead of refusing; otherwise unchanged.
- **F-26 `Repo` port.** Fixed: add-only `worktree_add_at` with a default body; in section 3, T-7 and T-8 files (`ports.rs`, `sim_ports.rs`, `git.rs`, zones `Std`).
- **F-27 Send-back note and `resume`.** Fixed: `back-<phase>` accepts a note, `resume` launches the phase with its note, and widens to an `in_progress` phase with all sessions ended (A-9); in section 3, T-6, T-8.
- **F-18, F-19, F-22, F-23 and minors.** Fixed in the sheet (base and message, send-back, PR 1 not "inert" and gets the skeleton review, reasons and precheck ids in section 3, `RG-<story>-m` prefix, `zone_of` in `mutation.py`, diff base of "changed files", `reopen` vs `resume`, copy-safety wording).
- **Kept, pilot decision**: R-1 refocus, A-11 lightening, A-14 linear chain of per-phase branches, A-15 nine files. Nothing re-argued.
