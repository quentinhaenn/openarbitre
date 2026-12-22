# Decision: red tests first, then a fresh coder

- Date: 2026-12-08 · Decided by Quentin · Rules: `AGENTS.md`, "Light cycle for small stories" and "Agents and tokens". Amends `light-cycle.md`.

## Context

Since 2026-12-08 one agent carried a whole story (plan, tests, code) in one PR. Tests were written with the code, and "break the code once" proved after the fact that a test could fail, judged by the agent that wrote both. Two `input_invalid` refusals in the setup screen (#371, #373) got through that way: no test checked the UI's inputs against the real action schemas before the code was written. Seven recent stories had skipped or left the skeleton phase pending.

Read against "Unhobbling agent harnesses" (claude.dev, 2026-12-08): drop fixed process and mandatory delegation that duplicates work; keep required approvals and give agents objective completion criteria. Delegating mechanical work to a cheap model with a closed brief duplicates nothing.

## Decision

1. **Tests are the contract.** The session that owns the story's intent writes the skeleton (stubs with short docstrings) and the tests that define it, red, in their own commit. Full cycle: the `skeleton` phase. Light cycle: the `sheet` phase commits the tests.
2. **A fresh coder makes them green.** The `code` phase launches a fresh session of the `codeur` role (Sonnet; model policy in `AGENTS.md`) with one brief: make these tests green, without touching a test. A hand-run session dispatches a fresh coder subagent instead. It starts from the skeleton and the tests; the launch message names the sheet and the devil's advocate document. A fresh context keeps the author's assumptions out of the code. A second mechanical subagent may follow for fmt, clippy and cleanup.
3. **Contesting a test.** A coder that finds a test wrong stops and reports the test and the reason. The owning session fixes the test in its own commit, visible in the PR. In a machine cycle: `back-skeleton`; once `code` was handed over, the skeleton session also removes the implementation in its commit, because every sealed test must fail at the skeleton.
4. **The guard is local, not CI.** Full: the skeleton lock, checked at the `code` submit. Light and hand-run sessions, until S-A5 PR 2: the dispatching session records the start commit; on return it runs `git diff --name-only <start>..HEAD` and sends the work back, or opens the contest path, if a test file changed. No commit classification, no CI rule.
5. **Delegation is a choice, not a rule.** Judgment work (story, specs, plan, skeleton, tests, review) stays in one session per phase, launched by the machine, on the model the policy in `AGENTS.md` gives its role; mechanical work is delegated where a closed brief exists. This replaces "one fresh subagent per plan task".
6. **Unchanged:** devil's advocate on plans only, required pilot approvals, one PR per story, CI green before merge.

## Amendment 2026-12-09 (ST-117, `verify_task_bounds`)

`verify_task_bounds` (`crates/diff/src/bounds.rs`) is the exact form of decision 4 for **Rust** tests: every item of a locked test file, its helper modules and the fixtures under `tests/` are locked by hash, and the only change it accepts is a new `#[test]` fn (so a coder may add a test next to a locked one). It replaces the file-level `git diff --name-only` check for those files once the dispatcher calls it (wiring: chantier 4). The local `git diff` guard stays the guard for everything it does not cover: TypeScript tests (they cannot be locked), and any path outside the task's allowed files, as a backstop. Until the wiring lands, decision 4 applies as written.

## Consequences

- The cost of a story moves from re-reading code to writing good tests; the coder costs little.
- A wrong test costs one round trip to the owning session, by design.
- To do next: show agents the expected duration and budget (the forecast has them); remove booster wording from `AGENTS.md` and briefs, keeping real limits with their reason.

## Amendment 2026-12-22 (ST-197, S-A4)

The phases of the machine carry decisions 1, 2, 4 and 5; documents and tasks live in the store (`ST-197-work-state-in-store.md`). Hand-run stories keep the former text of those decisions until the MVP ends.
