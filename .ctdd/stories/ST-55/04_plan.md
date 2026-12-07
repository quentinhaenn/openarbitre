# Plan: ST-55, Global memory

Sources: `02_specs.md`, `03_archi.md`. Tasks in order; each ends green (`scripts/ci.sh` at the end). Wrong case tried (break the code once, watch the test fail) noted per task for the PR body. Mutation suspended (sprint v4.1): files listed at the end for the catch-up.

| Task | Content | Files | Tests (literal values) |
|---|---|---|---|
| T-1 | Read rule | `memory/src/reach.rs`, `lib.rs` | bound `A`(employer): read/write `A` ok; read `B` denied; read `global/employer` ok; read `global/personal` denied; write `global/employer` denied; unbound all ok; proptest: bound write allowed for exactly one scope. Wrong case: allow write on global. |
| T-2 | Gesture locator | `memory/src/key.rs`, `ops.rs` (`has_path`) | parse `gesture:rq1` → text `gesture:rq1`, kind `gesture`; `gesture: ` refused; `has_path` false for `session:` and `gesture:`; freshness of a note about a gesture is `no_path`. Wrong case: `has_path` true for gesture → freshness `to_recheck`. |
| T-3 | Global scope | `memory/src/record.rs`, `ops.rs` | `set_project name=global` refused and nothing stored; `Project::global("employer", repos).scope()` partition differs from a project's; note in global/employer invisible to global/personal and to project P. Wrong case: share the partition between environments. |
| T-4 | Concerns filter | `ops.rs` | search `concerns=gesture:rq1` finds, `gesture:rq` does not, path filter unchanged (ST-41 tests untouched); done through the CLI (T-6). |
| T-5 | Wiring | `wiring/arbitre_memory.rs` (`project_of`, descriptors; not `trace_action`) | `project_of`: bound session reads global ok, writes global → `memory_scope_forbidden`; unbound `global` without environment → `memory_invalid`; no name lists projects and `global`; `A,B` → `memory_project_unknown`; locator parse for global: `session:` refused, repo of the environment accepted. Wrong case: skip the write check for global. Scope check on withdraw/restore/withdraw-edge: **moved to its own security-fix PR**, not touched here. |
| T-6 | CLI end to end | `crates/cli/tests/` (fake launched session through `write_exec`, existing ST-42 harness) | cases 1, 8, 8b, 9, 10, 12, 13, 16 of the matrix through the real binary. |
| T-7 | Interface | `ui/src/{greyed.ts,screens/Panel.tsx,screens/Knowledge.tsx}`, `dist/` | vitest: panel block real when the catalogue has `arbitre.memory.search`, greyed otherwise; query built with `gesture:<id>` and the request's project, or `global`; `GREYED` keys updated in `greyed.test.ts`. |
| T-8 | Close | `docs/decisions/ST-55-global-memory.md` (the why: synthetic scope, one choke point), `README` row if the decisions index lists them | `scripts/ci.sh` green. |

Order: T-1, T-2, T-3, T-4 (memory, parallel in time but one session), then T-5, T-6, T-7, T-8. Estimated ≈ 3 h with agents (plan v4.3).

## Mutation catch-up (to fill in the PR)

`crates/memory/src/reach.rs`, `key.rs`, `record.rs`, `ops.rs`; `crates/cli/src/wiring/arbitre_memory.rs`.
