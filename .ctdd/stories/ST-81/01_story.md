# ST-81: Agent settings (model and thinking per role, parallel sessions)

Light cycle (`docs/decisions/light-cycle.md`): size S, UI only (`crates/web/ui`, dist). No Rust change, no frozen-contract change: the server already has everything (traced below).

## Need

Settings > Agents was greyed (`agentSettings`). The pilot must choose the model and the thinking level of each role, and the number of parallel sessions, from the page.

## Trace (nothing to add server-side)

- Model and effort per role: `agents.role.set` (pilot only, Touch ID) stores `model` and `effort` per role; `agents.role.list` reads them. `launch` reads the declaration of the role at each launch (`agents_session.rs`, `role::declaration`, `role::assigned`, `role::effort_of`); no declaration means the tool default. `launch_machine` goes through the same launch.
- Accepted values: model is any alias or name matching `[A-Za-z0-9._:-]{1,64}` (`validate_model`); the page offers `haiku`, `sonnet`, `opus`. Effort is `low`, `medium`, `high`, `xhigh`, `max` (`validate_effort`, `claude --effort`), or empty.
- Parallel sessions: `agents.settings.session-limit` (pilot only) sets `n_sessions` (1 to 100, per chantier), read at each launch.
- The launcher and role files (Full zone) are untouched.

## Acceptance criteria

- AC-1 Settings > Agents is real (no longer in `GREYED`): one row per role, in this order: `orchestrator`, `story-writer`, `planner`, `specificateur`, `architecte`, `devil-advocate`, `skeleton`, `codeur`, `reviewer`; a role the server holds and that is not listed comes after them.
- AC-2 A row has a model select (`tool default`, `haiku`, `sonnet`, `opus`) and a thinking select (`tool default`, `low`, `medium`, `high`, `xhigh`, `max`), prefilled from `agents.role.list`; a role with no declaration shows `tool default` twice.
- AC-3 Save sends `agents.role.set {role, model, effort}` through the Touch ID path (`setting`); it is off while the model is `tool default` (a declaration needs a model) and while the server lacks `agents.role.set`. A failed read of the roles shows no rows.
- AC-4 "Sessions at the same time": a number from 1 to 100, Save sends `agents.settings.session-limit {n_sessions}`. The current value cannot be read (no get action): the field says so.

## Tasks

- T-1 `agentSettings.ts` (roles, models, efforts, `rolesOf`, `canDeclare`, `declareInput`) and its test.
- T-2 `screens/Settings.tsx` Agents section; drop `agentSettings` from `greyed.ts`; rebuild dist.

## Left out

- Clearing a declaration: no action to delete one.
- Reading the current session cap: no get action (a read action is a follow-up).
- `a_session_secs` and `default_sandbox` of the same action: not asked.
