# Phase 8 review: ST-37b, cross-story follow-up

Range reviewed: working tree against `main`. Skills `reviewer` and `ponytail:ponytail-review` were invoked; both returned only their instructions (no verdict), so I applied them myself to the diff and say so here.

## Verdict: APPROVED

## Specs and plan

| Item | Status | Where |
|---|---|---|
| T-1 recover at serve start | covered | `serve/refresh.rs` `recover`; test `serve_start_closes_a_run_a_restart_cut` |
| T-2 `d_exec_secs` writer + settings field | covered | `agents_pilot.rs` `exec_limit_set`; `browser.rs` `settings_view`; unit test and `pilot.rs` names list |
| T-3 `pending_source_read` contract | covered | `closed` side: existing `a_source_read_kept_during_the_run...`; other values: new test |
| RG-ST37-4.2 (was partial) | still a simulated writer: ST-34 has no writer for the field | recorded in `pr_body.md` |

## Findings

- R-1 (MINEUR, accepted): `recover` repeats the open / enabled / catalog preamble of `wake` (8 lines, two copies). Rule of three not reached; left.
- R-2 (MINEUR, accepted): the schema bound (1 to 86400) is not exercised by a test; the action is pilot-only, so the CLI cannot reach it, and the PWA route runs `conforms` (ST-36, tested there).
- R-3 (MINEUR, accepted): `crates/web/dist` is not rebuilt in this PR (build artefact, `trunk build` at install).

## Ponytail review

- A separate action instead of an optional second field on `agents.settings.set`: forced, the catalog refuses an optional list (`input: optional boolean or list`). One action, one file, no new type.
- No new thread: `recover` runs first in the existing `refresh` thread.
- `D_EXEC_MAX_SECS` is the only new constant; used by the schema.
- net: -0 lines worth cutting.

## Wrong cases tried (each went red, then restored)

- `recover` call commented out: `serve_start_closes_a_run_a_restart_cut` timed out.
- `g.pending == "closed"` inverted to `!=`: `any_pending_source_read_other_than_closed...` failed.
- `exec_limit_set` writing field `d_exec` instead of `d_exec_secs`: `exec_limit_is_stored_where_the_executor_reads_it` failed.

Mutation testing suspended (sprint v4.1).
