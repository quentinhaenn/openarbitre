# ST-42b: a bound session acts on its own project's notes only (security fix)

Follow-up of ST-42 (shared memory), asked by Quentin on 2026-12-07. Light cycle (`docs/decisions/light-cycle.md`) with a security fix's care: the files touched are in zone Full (not listed in any `zones.toml`), so mutation catch-up is owed (suspended in sprint v4.1).

## Threat

- Asset: the memory of a project, which another project's session must neither read nor change.
- Actor: a session launched by the tool, bound to project A (ST-38a proof, ST-42 RG-ST42-4.1).
- Hole: `read`, `search`, `assert` go through `project_of`, which refuses another project (`memory_scope_forbidden`). `withdraw`, `restore` and `withdraw-edge` go through `trace_action` and `ops::withdraw` / `ops::withdraw_edge`, which find a record by id only. Knowing an id of project B, the session withdraws, restores or retires it.
- Out of scope: unbound callers (pilot, plain CLI) keep acting on any project (D-3 of ST-42, unchanged).

## Need

`trace_action` is the one place the three actions go through. For a bound session it checks that the record belongs to the session's project, with the same mechanism as the reads (`project_of`), before any write.

## Acceptance criteria

- AC-1 A bound session withdrawing a note of another project is refused `memory_not_found` and the note is unchanged.
- AC-2 Same for `restore` (a withdrawn note stays withdrawn).
- AC-3 Same for `withdraw-edge` (the edge stays active); the edge's project is the project of the note it leaves.
- AC-4 In its own project, a bound session still withdraws, restores and retires an edge.
- AC-5 An unbound caller is not checked (existing `memory.rs` tests unchanged).
- AC-6 A refusal says the record is not in this project, as `read` does; it does not tell whether the id exists elsewhere.

## Tasks

- T-1 `ops::in_scope` (crates/memory): knowledge or edge in a scope, withdrawn included.
- T-2 `trace_action` calls it for a bound session, after `project_of`.
- T-3 Tests in `crates/cli/tests/memory_launch.rs`: one refusal per action plus the same-project case; wrong case tried for each.
- T-4 Phase 8 review (`07_review.md`), CI green, PR.
