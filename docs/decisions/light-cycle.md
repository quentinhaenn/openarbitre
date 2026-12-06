# Decision: a light C-TDD cycle for small stories

- Date: 2026-12-07 · Decided by Quentin · Rule: `AGENTS.md`, "Light cycle for small stories".

## Context

The full cycle (story, specs, architecture, plan, devil's advocate, skeleton, implementation, review) ran on every story of sprint v4.1. On small stories it cost more than the code: ST-59 (slipped tasks and capacity) and ST-62 (memory index) spent most of their time in phases 1 to 5, and several devil's advocate passes were run by the same session that wrote the specs, so they were not an independent read anyway.

## Decision

A story runs the **light cycle** when all of these hold:

- size S or M;
- zone `Gen` or `Std` for every file it touches (`zones.toml`);
- it touches neither the frozen contract (`CONTRIBUTING.md`, "Frozen contract") nor authorization, the presence window or the executor.

Light cycle, in one session: `01_story.md` (need, acceptance criteria, task list) → implementation, with the `tasks` map in `state.json` → phase 8 review (`reviewer` and `ponytail-review`, `07_review.md`). Unchanged: tests that fail when the code is broken (wrong case tried), CI green, one PR per story unless too big to review.

Everything else keeps the full cycle. In doubt, full.

## Consequences

- Small stories ship in one pass; arbitration questions, if any, are asked in the PR body.
- A light story that turns out to touch a Full zone or the contract stops and switches to the full cycle.
