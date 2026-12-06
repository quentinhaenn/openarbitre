# Arbitrations: ST-46

Defaults hold (recommendations) until Quentin answers; each is reversible.

## A-1 Where the sources live: `crates/web/ui/`
- Options: (a) `crates/web/ui/`, dist stays `crates/web/dist`; (b) sources at `crates/web/` root after the Leptos removal.
- **Recommendation and default: (a).** Leptos and React coexist for two PRs without collisions; no move at the end.

## A-2 Reproducible build across machines (DA F-1)
- Options: (a) strict check in CI, fix on the first diff; (b) CI builds and commits; (c) no check, review by eye.
- **Recommendation and default: (a).** The `ci-change` PR carries it; if the Linux build differs from the Mac one, the PR says so and we pick (b).

## A-3 Greyed parts with no story in the sheet
- "Remind me", slipped from yesterday, capacity and push overflow, outcome unknown and "check live state", "why it asks", notifications, instructions and skills, agent model settings, steps by kind of code have no story in the v4.2 table. They are shown greyed with "no story yet".
- **Recommendation**: add stories for "defer", "slipped and capacity" and "why on the deposit" when the screens are used; the others can wait. Default: greyed as is.

## A-4 Request grouping by project
- No project field exists on a request (ST-49). Needs you lists all requests, says so on screen, and the sidebar lists the declared projects (real, `memory.project.list`) with a greyed project home. Default: as is.

## A-5 Outcome after a go
- `agents.gesture.show` carries `state` (authorized, executing, done) but not the executor result; "failed" and "outcome unknown" (02b) cannot be shown from it. Greyed, no story yet. Default: as is.

## Quentin's answers (2026-12-06)

- **A-2**: keep the strict "committed build = sources" check; fall back to building and committing from CI only if the Linux run actually fails.
- **A-3**: yes, three small stories for the greyed parts without one (defer / Remind me; slipped from yesterday and capacity; a "why" field on the deposit), added to the plan.
- **A-5**: the executor outcome (failed, unknown) in `agents.gesture.show` gets its own small story, added to the plan.
- **"Declare a project" form in Knowledge**: kept until ST-49.
