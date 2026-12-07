# Architecture: ST-65

## Decision: one new pilot-only action, no gate change
`enable` and `disable` cannot be made `pilot_only`: they would leave the CLI and MCP (`pilot_only` actions are GUI-only, conformance check 7). `gate::go` runs only `pilot_only` actions. So the switch is a **new** action `arbitre.module.switch` beside them, sharing `switch()`. Rejected: a second gate route (Full, frozen, presence); a key of `arbitre.settings.set` (it cannot revalidate nor write the module-state record, a frozen layout).

## Server
- `crates/cli/src/wiring/arbitre.rs`: one descriptor (pilot-only and mutating, as in `arbitre_pilot.rs`) and one arm `"arbitre.module.switch"` calling `switch(&input, <enabled field>, env)`. Built only when `toggleable` is non-empty.
- No change in `crates/core`, `gate.rs`, `presence.rs`.
- Docs: one line in the `CONTRIBUTING.md` frozen section (add-only).

## Interface (`crates/web/ui`, Gen)
- `greyed.ts`: `availability` returns the reason (`module-off` with the module id, or `missing`); the module of an action is its first name segment (RG-ST04-3.1), so no hand-kept table.
- `store.tsx`: holds the modules read from `arbitre.module.list` next to the catalogue; re-reads both after a switch.
- `screens/Settings.tsx`: section Modules, rows as RG-ST65-2.4, through the pilot call helper.
- `ui.tsx` `NotYet`: for a module-off need, the sentence and **Turn on** link instead of "Not implemented yet".
- `route.ts`: Settings accepts a section and module focus.
- `crates/web/dist` rebuilt and committed (CI check 63).

## Flow
Switch in the UI -> `POST /api/pilot/arbitre.module.switch {input:{module,enabled}}` -> `gate::go` (window, conformance) -> `run.call(..., Author::UiUser)` -> `switch` -> store write -> the UI re-reads `module.list` and the catalogue.

## Zones
Full: `wiring/arbitre.rs` (by omission). Gen: the UI files. No Std.
