# Skeleton: ST-38a

(The `skeleton` step was applied by hand; types and signatures were written before the logic, compiled, then filled test-first.)

## Public surface
- `arbitre_agents::session`: `State`, `Report`, `state_of`, `state_now`, `map_observation`, `Alert`, `alert_transition`, `check_start`, `check_cap`, `identify`, `watched_rules`, `valid_name`, `copy_path`, `branch_name`, `plan_poll` (+ `Tracked`, `Update`, `Refused`, `Identity`, `Watched`).
- `arbitre_agents::launcher`: `Launcher`, `Capability`, `LaunchSpec`, `LaunchError`, `ReadError`, `Observation`, `SimLauncher`, `Mode`.
- `arbitre_agents::adapters::claude_code`: `ClaudeCode`, `launch_args`, `parse_agents`, `parse_backgrounded`, `launch_failure`, `tool_name`.
- `arbitre_agents::settings::SessionSettings`.
- `arbitre_sources::git::Git`: `worktree_add`, `worktree_remove`, `worktree_list` (were stubs).
- Actions: `agents.session.launch|list|stop|refresh`, `agents.settings.session-limit` (`pilot_only`).

## Deviations from the plan's skeleton
- `Observation` carries raw words (`status`, `state`, `waiting_for`), mapped by `map_observation`; no `model`.
- `Capability` has two extra members (`FreshReport`, `ModelEffective`) so that every watched rule comes from a missing capability (INV-ST38a-3).
