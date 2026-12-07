# Arbitrations for Quentin: ST-76

Defaults below are taken and the work continues; a different answer is cheap to apply.

## Closed

- **A-1 (budgets, caps, `check_command`)**: closed 2026-12-07. Budget alert and `check_command` cut (YAGNI); caps 3 and 2 are constants; no settings field added.
- **A-2 (idempotence key)**: closed 2026-12-07 by the pilot (F-2). Key `(work item, phase, round, task)` stored as add-only session fields `phase`, `round`, `task`; a launch for an existing key is refused `launch_exists`, also after restart.
- **A-3 (usage source)**: closed, moot: the budget is cut.
- **A-4 (story size)**: closed 2026-12-07 by the pilot (F-1). Size and cycle are confirmed by the pilot when validating `sheet`, pilot route behind presence; until then Full; no agent can choose Light.
- **A-6 (failed precheck goes back one phase)**: closed, replaced: prechecks run at `submit` and refuse it (`precheck_failed`); no send-back, no machine-made transition.

## Kept

- **A-5 Existing work items and phase names.** ST-39 builtin names (`story, specs, plan, da, code, review`) become `sheet, da, skeleton, code, review`. Default: no migration, new work items only; a cycle set with `cycle-set` still wins.
- **A-7 Skeleton in the light cycle.** Default: none, as in `light-cycle.md`.
- **A-8 A task the pilot wants to skip.** Default: `agents.chantier.task-set <T> done` (`pilot_only`).

## New (defaults taken)

- **A-9 Retry after a crash bumps `round`.** `decide resume` is accepted on an `in_progress` phase whose sessions all ended without submit, and `task-set todo` does the same for a task, so the key changes and the launch is allowed. Default: yes, pilot only. Alternative: an explicit `relaunch` action.
- **A-10 What the freeze reads.** The plan is parsed from `01_story.md` at the head of the sheet's branch when the pilot validates; the answer lists the tasks and files frozen. Default: accept (the pilot reads the same text in the review pane). Alternative: bind the gesture to a digest of the sheet (`object_changed`, as ST-36).
- **A-11 Light against a Full proposal.** Default: refused (`light_not_allowed`), the confirmation does not waive `light-cycle.md`. Alternative: the pilot may override, with the reasons logged.
- **A-12 Next task launched without a fresh presence gesture.** The chain after a task `done` is bounded by the frozen plan and the caps. Default: accepted. Alternative: pilot validates each task (defeats the point of the machine).
- **A-13 State of tasks shown on the progress screen.** The screen keeps reading the copy's `state.json` (ST-52); the machine's statuses live in `agents/plan/<work item>`. Default: both exist, the stored one rules; showing the stored one on the screen is a follow-up.
