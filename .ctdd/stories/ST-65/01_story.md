# Requirements: ST-65, Turn modules on from the interface

Sources: Quentin's first real use (2026-12-07): modules are off by default and cannot be turned on from the interface; someone had to run `arbitre module enable --module agents` for him. Code read at `bd33d16`: `crates/core/src/module.rs` (`enabled_from`, `DEFAULT_ON`, `check_pilot`), `crates/cli/src/wiring/arbitre.rs` (`arbitre.module.{list,enable,disable}`, `switch`), `crates/cli/src/serve/gate.rs` (`go`), `crates/web/ui/src/{greyed.ts,store.tsx,screens/Settings.tsx}`. Wireframe `.ctdd/stories/ST-45/wireframe/` read: **no frame shows Settings › Modules or a screen greyed because its module is off** (its settings frame is Safety; its greyed parts mean "not built yet"). This story therefore adds parts the frames do not draw; see A-3 in `arbitrations.md`.

## Context

A module is a toggleable part of the build (`agents`, `diff`, ...; `plan` is on by default). Its actions leave the catalogue while it is off, so a screen that needs them shows nothing useful, and `greyed.ts` says "not implemented yet", which is false: the code exists, the module is off. The only switch is the CLI (`arbitre.module.enable`), which is not `pilot_only` and is not reachable from the web gate (`not_pilot_action`).

## Target users

- **The pilot**: turns modules on and off, from the screen that needs one.
- **An agent session**: must not be able to turn a module on for itself or for others.

## User Stories

### US-1: One switch per module in Settings
**As** the pilot, **I want** Settings › Modules to list every module of this build with a switch, **so that** I turn one on without the command line.

- [ ] AC-1.1: Settings has a section **Modules**; it lists every toggleable module of the build (read from `arbitre.module.list`), each with its name, a one-line plain description, and a switch showing on or off.
- [ ] AC-1.2: Flipping a switch applies it on this device; the row shows the new state only after the server confirmed it (never optimistic).
- [ ] AC-1.3: Only the pilot can flip: the action is `pilot_only`, run through `POST /api/pilot/<action>` behind the presence window; an agent session, the CLI or MCP is refused (`pilot_only`).
- [ ] AC-1.4: Turning a module on revalidates its stored data first (already done by `switch`); problems found are shown on the row in plain words; the module is on anyway (existing behaviour).
- [ ] AC-1.5: Turning a module off keeps its data (existing behaviour) and the row says so.
- [ ] AC-1.6: Presence window closed: the switch says so, the way the other pilot actions of Settings do, never fails silently.
- [ ] AC-1.7: The CLI `arbitre module enable|disable` keeps working unchanged.

### US-2: A screen greyed because its module is off says so, with "Turn on"
**As** the pilot, **I want** a screen or part that needs an off module to say "This needs the Agents module, which is off" with a **Turn on** link, **so that** I am not told a built feature is "not implemented yet".

- [ ] AC-2.1: Every part that needs actions of a module (Sessions, the needs of agents, diff, `prs` once it exists) tells "module off" apart from "not built yet" (`greyed.ts`).
- [ ] AC-2.2: "Module off" is in plain words, names the module, and has a **Turn on** link that opens Settings › Modules on that module (it does not flip by itself).
- [ ] AC-2.3: When the module is on and the catalogue still lacks the action, the existing "not implemented yet" text stays.
- [ ] AC-2.4: An unread catalogue (`null`) greys everything with no "Turn on" (not known yet).

**Cases:** nominal (agents off, Sessions opened: sentence plus link); edge (module turned on in Settings, back on Sessions: the part is live without reload); edge (a module not in this build: "not implemented yet", no link).

## Out of scope

Enabling a module by default (`DEFAULT_ON`): A-2. Per-project modules. A drawn frame for the new parts: A-3.
