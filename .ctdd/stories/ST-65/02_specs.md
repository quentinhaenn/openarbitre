# Functional specifications: ST-65, Turn modules on from the interface

## Traceability
US-1 -> RG-ST65-1.x; US-2 -> RG-ST65-2.x.

## Glossary
| Term | Meaning |
|---|---|
| module switch | the pilot-only action `arbitre.module.switch` |
| module off | a toggleable module of the build that is not in the enabled set of this device (`enabled_from`) |

## SPEC-US-1: The action
- **RG-ST65-1.1** New foundation action `arbitre.module.switch`, `pilot_only` (hence `mutating`, RG-STA1-9.1). Input `{module: enum of toggleable ids, enabled: boolean}`. Output as `arbitre.module.enable` (`module`, `enabled`, `changed`, `problems`). Listed only when the build has toggleable modules, like enable and disable.
- **RG-ST65-1.2** It runs the existing `switch(input, on, env)`: idempotent, revalidates on a real turn-on, writes this device's state record only when it changes. No second code path.
- **RG-ST65-1.3** An author other than `UiUser`: refusal `pilot_only` (`check_pilot`, unchanged). No new error id.
- **RG-ST65-1.4** `arbitre.module.enable|disable` stay as they are (not `pilot_only`; CLI and MCP). Conformance check 7 (`GUI \ pilot_only ⊆ CLI ⊆ MCP`) holds: `switch` is GUI-only, like `arbitre.settings.set`.
- **RG-ST65-1.5** Through the gate it follows `gate::go` unchanged: window, input conformance, no `id` (no fingerprint), `Author::UiUser`. `gate.rs` does not change.
- **RG-ST65-1.6** Unknown module id: `input_invalid` (the enum), as today.

## SPEC-US-2: Interface rules
- **RG-ST65-2.1** `arbitre.module.list` is read when Settings › Modules opens and after every switch; the store re-reads the catalogue after a switch so every screen follows without reload.
- **RG-ST65-2.2** `availability` gains a reason: for a missing action, "module off" iff the action's module (first segment of its name) is in the build per `module.list` and not enabled; else "missing" (not built). Pure function, unit-tested.
- **RG-ST65-2.3** The "module off" text: "This needs the <Module> module, which is off." plus a **Turn on** link to Settings › Modules focused on that module. The link never flips by itself.
- **RG-ST65-2.4** Settings › Modules row: name, description (static map by id, fallback "No description"), switch (`role="switch"`, `aria-checked`, labelled), "On"/"Off", the problems after a turn-on, "Data is kept" after a turn-off. The switch is disabled while pending, or when the catalogue lacks `arbitre.module.switch` (old server: said in words).
- **RG-ST65-2.5** Presence closed: same path as the other Settings pilot actions; the row shows the server's refusal text.

## Matrix of cases
| # | Case | Expect |
|---|---|---|
| 1 | UiUser switches `agents` on | `changed: true`, listed enabled |
| 2 | same again | `changed: false`, no write |
| 3 | author `User` (CLI) or a session | refusal `pilot_only`, state unchanged |
| 4 | unknown module | `input_invalid` |
| 5 | off then on | records of the namespace untouched |
| 6 | `POST /api/pilot/arbitre.module.switch`, window closed | `presence_required` |
| 7 | same route with `arbitre.module.enable` | `not_pilot_action` |
| 8 | availability: module off, in build | "module off" with module id |
| 9 | availability: action missing, module on | "missing" |
| 10 | availability: catalogue `null` | unknown, no link |

## Frozen contract
Adds a foundation action (add-only). No type, record layout or error id changes. Recorded as a line in the CONTRIBUTING frozen section.

## Invariants candidates
- **@Invariant** `switch` with an author other than `UiUser` never changes the state record.
- **@Invariant** after `switch(m, v)` by `UiUser`, `enabled(m) == v`.
- **@Property** any sequence of switches by `UiUser` ends in the same enabled set as the same sequence through `enable` and `disable`.

## Conflicts and ambiguities
A-1 (Touch ID window to turn on), A-2 (default-on), A-3 (no frame), A-4 (turning off), A-5 (new action vs relaxing `enable`): `arbitrations.md`.
