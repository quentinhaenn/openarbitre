# Code Review — ST-81 Agent settings (light cycle)

## Verdict: APPROVED

## Summary

UI-only change; no Rust touched. The page sends the shapes the server parses, the role list matches the roles the server launches, and the effort set matches. Checks run: `npm ci --ignore-scripts`, `npm test` 190/190, `npm run build`, `git status --short crates/web/dist` empty.

## Server contract checked

| Point | Server (read) | UI | Status |
|-------|---------------|----|--------|
| `agents.role.set` input | `role_set` reads `role`, `model`, `effort` as text; `validate_role`, `validate_model`; effort validated only when non-empty (`agents_role.rs`) | `declareInput` = `{role, model, effort}`; `''` effort accepted | OK |
| Model values | any `[A-Za-z0-9._:-]{1,64}` | `haiku`, `sonnet`, `opus`; a stored model outside the list is kept as an extra option | OK |
| Effort values | `EFFORTS` = low, medium, high, xhigh, max (`role.rs:8`) | same five, `''` = tool default | OK |
| `agents.settings.session-limit` | requires `n_sessions` int 1..100; other fields optional | `{n_sessions: n}`, Save off outside 1..100 and for non-integers | OK |
| `agents.role.list` | `{roles: [{role, model, effort, set_at}]}` | `rolesOf` reads `role`, `model`, `effort`; failed read gives no rows | OK |
| Role list | `builtin_full` (`chantier.rs`): planner, story-writer, specificateur, architecte, devil-advocate, skeleton, codeur, reviewer; plus `orchestrator` (`orchestrator.rs`) | `ROLES`: the same nine, extra stored roles appended | OK |

## Acceptance criteria

AC-1 to AC-4: covered (rows and order, selects prefilled, Save off on `tool default` and without `agents.role.set`, session field says the value cannot be read). Wrong case was tried by the author (`canDeclare` forced true, test failed).

## Findings

### [MINEUR] R-1: ROLES is a hard-coded copy
- `crates/web/ui/src/agentSettings.ts:5`. The server has no action listing the roles it launches (`validate_role` accepts any word), so the list cannot be read. It matches today (checked above); a new built-in role would still show up as soon as it has a declaration (appended). Follow-up if it drifts: an action exposing the built-in roles.

### [MINEUR] R-2: the order of AC-1 is not asserted
- `agentSettings.test.ts` checks the count (9) and the appended role, not the order of the nine. Suggestion: `assert.deepEqual(rows.map((r) => r.role), [...ROLES])` in the first test. Not blocking: order is display only.

## Ponytail review

Lean already. Ship. (`Number1` reused, no new helper, no dependency, greyed entry removed.) net: -0 lines possible.

## Fixes after review

None: no BLOQUANT or MAJEUR finding.
