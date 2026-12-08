# ST-86 PR 4: architecture (short)

Zones in `zones.toml` (raised, never lowered). No new crate, no new dependency (SVG by hand). `crates/plan` and `crates/core` untouched; additions add-only (specs, contract section).

| File | Role | Change |
|---|---|---|
| `crates/agents/src/forecast.rs` | pure: `spans` (start and finish day), `place` (topological order over priority order), `find_cycle`, `critical_chain` | extend, Std |
| `crates/cli/src/wiring/agents_epic.rs` | `after` per story, `epic_after` per epic: parse, store, decode, `deps_cycle` and `deps_unknown` at `open`, list rows | extend, Std |
| `crates/cli/src/wiring/arbitre_forecast.rs` (+ tests) | reads `after`, orders each pool with `place`, fills `start`, `critical`, `after[]`, done rows, epic and milestone fields | extend, Std |
| `crates/web/ui/src/palette.ts` | hues x steps x themes, `hueOf`, `contrast` helper | new, Gen |
| `crates/web/ui/src/theme.ts` | `currentTheme`, subscription fired by `setPref` | extend, Gen |
| `timeline.ts`, `screens/Timeline.tsx`, `screens/CalendarSync.tsx` | `KIND` takes a `hue`; drawn from the palette | extend, Gen |
| `crates/web/ui/src/gantt.ts` | pure: rows, bands, columns, bars, diamonds, table rows, labels | new, Gen |
| `screens/Gantt.tsx`, `screens/Progress.tsx` | the SVG, legend, table; "Gantt" tab, project selector | new / extend, Gen |
| `left.ts` | `toForecast` reads the new fields | extend, Gen |
| `docs/glossary.md`, `docs/contract/ST-86.md` | contract text | extend |

## Decisions
1. **The schedule stays in one place**: the pure core orders and places, the wiring only gathers (CADRAGE: the cli joins, `agents` never sees plan or projects). `agents.epic.open` validates cycles against stored epics through the epic store it already owns.
2. **One graph**: epic-level `after` is expanded to story edges at read, so `place`, `critical_chain` and the cycle check know only stories.
3. **One colour source**: `palette.ts`. Gantt and calendar import it; `hueOf(key, overrides)` is the only place a colour setting plugs in.
4. **Layout is pure** (`gantt.ts`): days to columns, rows, bands; the component only draws. Tests assert columns and labels, not markup.
5. **Not done (YAGNI)**: zoom, drag, editing, slack hours, cross-pool dependencies, a charting library.

## Flow
`open` (validate `after`, cycle) -> stored -> `arbitre.roadmap.forecast`: epics + `after` -> story edges -> per pool `place` then `spans` -> milestone last story -> `critical_chain` -> rows -> UI `gantt.ts` (scope: project or global) -> `Gantt.tsx` + table.
