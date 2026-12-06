# ST-37b plan

Not named in `.ctdd/cadre/04_plan.md`; this id is new. One PR, one commit.

| Task | Where | Test (literal values) |
|---|---|---|
| T-1 recover at serve start | `crates/cli/src/serve/refresh.rs` `recover`, called first in the existing `refresh` thread (no new thread: the idle test lists them) | `agents_exec.rs` `serve_start_closes_a_run_a_restart_cut`: result `unknown`, cause `lost` |
| T-2 `d_exec_secs` writer | `agents_pilot.rs` `EXEC_LIMIT_SET`: its own action because the CLI schema forbids an optional list, so `agents.settings.set` cannot take a second, optional setting. Bound 1 to 86400 (`D_EXEC_MAX_SECS`). PWA: `browser.rs` `settings_view`, same `set` closure as the other fields | unit `exec_limit_is_stored_where_the_executor_reads_it` (`"900"`); `pilot.rs` names list |
| T-3 pending read contract | `agents_exec.rs` `any_pending_source_read_other_than_closed_is_cleared_and_closes_nothing` (`open`, `Closed`, `done`: cleared, status `active`); the `closed` side is the existing `a_source_read_kept_during_the_run_is_applied_once_after_it` | |

Zones: no new file; every touched file is already covered by an earlier story's `zones.toml` or keeps its zone.
