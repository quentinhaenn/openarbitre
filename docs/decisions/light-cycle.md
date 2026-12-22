# Decision: a light C-TDD cycle for small stories

- Date: 2026-12-07 · Decided by Quentin · Rule: `AGENTS.md`, "Light cycle for small stories".

## Context

The full cycle (story, specs, architecture, plan, devil's advocate, skeleton, implementation, review) ran on every story of sprint v4.1. On small stories it cost more than the code: ST-59 (slipped tasks and capacity) and ST-62 (memory index) spent most of their time in phases 1 to 5, and several devil's advocate passes were run by the same session that wrote the specs, so they were not an independent read anyway.

## Decision

A story runs the **light cycle** when all of these hold:

- size S or M;
- zone `Gen` or `Std` for every file it touches (`zones.toml`);
- it touches no file of `scripts/full-paths.toml` (checked by the machine), and neither the frozen contract (`CONTRIBUTING.md`, "Frozen contract"; the pilot's judgement) nor authorization, the presence window or the executor;
- the machine can tell: the sheet names files, and their zones are listed on the base (`no_file`, `zone_not_on_base` otherwise).

Light cycle, three phases of the machine, each validated by the pilot: `sheet` (a `sheet` document in the store: need, acceptance criteria, task list; the red tests are committed with it) → `code` (a fresh session, tasks moved with `agents.story.task.set`) → `review` (`reviewer` and `ponytail-review`, a `review` document). Unchanged: tests that fail when the code is broken (wrong case tried), CI green, one PR per story unless too big to review.

Everything else keeps the full cycle. In doubt, full.

## Consequences

- Small stories ship in one pass; arbitration questions, if any, are asked in the PR body.
- A light story that turns out to touch a Full zone or the contract stops and switches to the full cycle: the `code` precheck refuses a change to a `Full` file, and the `cycle_lightened` alert shows a cycle lightened against the proposal.

Amended 2026-12-22 (ST-197, S-A4): the machine's three phases, documents in the store. A hand-run story keeps its files and one session until the MVP ends.
