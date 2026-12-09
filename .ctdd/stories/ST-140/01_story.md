# ST-140: serve, the HTTP request becomes a typed principal

Chantier 5, epic E5-A. Epic: `.ctdd/cadre/refonte-5-epics.md` (verdicts, table of principals). Needs chantier 1 ST-105 (`Principal`) and ST-107 (`Dispatcher`).

## Need
Every `/api/` call runs as `Author::UiUser` (`serve/routes.rs:307`, and `gate.rs:55,257,331,375`, `terminal_route.rs:47`, `presence.rs:307`), the pilot's own identity, with no proof of who sent it. A script on the machine that sets an `Origin` header writes as the pilot. `UntrustedClient` (ST-105) exists and nothing builds it.

## Acceptance criteria
- AC-1 Each `/api/` request gets the principal of the table in the epic file: page read `Pilot`, page write `LocalCli`, anything else `UntrustedClient`; `/api/pilot/` after the gate `Pilot`.
- AC-2 An `UntrustedClient` write is refused `principal_forbidden` and the store is unchanged; its reads work.
- AC-3 `CallFn` carries a `Principal`, not an `Author`; no `Author::UiUser` literal is left in `crates/cli/src/serve`.
- AC-4 Pilot-only actions keep their route and their gate (`presence_required` on `/api/`).

## Contract change (thawed until v2)
`serve::routes::CallFn` takes `Principal`. Writes from the page are stored with author `cli` (`LocalCli.author()`), not `ui`: question 7 of the epic file. `docs/contract/ST-140.md` states it.

## Tasks
T-1 `principal_of_request`, T-2 `/api/` on the Dispatcher, T-3 gate and presence calls as `Pilot`. See `04_plan.md`.

## Out of scope
The UI sending `Sec-Fetch-Site` differently (browsers do it by themselves); moving UI writes that need the pilot's identity to `/api/pilot/` (chantier 6); the terminal proof (ST-141).
