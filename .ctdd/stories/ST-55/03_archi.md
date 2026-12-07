# Architecture: ST-55, Global memory

Sources: `02_specs.md` (this folder); code at `368db29`. No new crate, no new dependency, no store record or migration (the global scope is a synthetic scope; the gesture locator is stored as any other individual key).

## Decisions

- **Global = synthetic `Project`.** `ops` functions take `&Project` and use only `project.scope()`. `Project::global(env, repos)` (memory `record.rs`) builds `{ name: "global", environment: env, repos }`, `repos` = every declared repository of that environment. No `ops` signature changes, so assert, classify, search, read, reconcile, freshness and contradictions work on it untouched. Rejected: a `Scope` enum (touches every `ops` signature and every record decoder, for no behaviour).
- **The read rule is one pure function in memory.** `reach::allowed(bound: Option<&Scope>, requested: &Scope, access: Access) -> Result<(), Denied>` (`Access::{Read, Write}`; a bound caller reads its scope and `global` of its environment, writes its scope) (new `crates/memory/src/reach.rs`, Full zone, unit and property tested). The wiring layer calls it from `project_of`, the single choke point of every scope-taking action. Rejected: checks inside each action (five copies, one forgotten is a leak).
- **`project_of` (wiring, Std) resolves the name**: bound session → its project, or `global` on read when the environment is its own, else `memory_scope_forbidden`; `project_of` takes the access of the action; unbound → declared project or `Project::global(env, repos_of_env)` when the name is `global` (`environment` required).
- **Gesture locator** = third `Locator` variant, mirroring `Session`: `parse` (`gesture:` prefix), `text`, `kind() = "gesture"`. Every place that excludes `session:` keys from path handling (`ops.rs` search/freshness filter, today `starts_with("session:")`) gets the same exclusion through one helper `Locator::has_path(text)` (replaces the literal), so a third non-path kind cannot be forgotten.
- **Scope names**: `global:employer` / `global:personal` in the existing `project` input (a `:` cannot be in a project name), so no descriptor field is added. The vocabulary gains the class `gesture` (base vocabulary, 13 entries).
- **Search `concerns`**: the wiring maps `gesture:<id>` onto the existing `(repo="gesture", prefix=id)` filter; ids have no `/`, so prefix match is equality. No `ops` change, no enum.
- **Interface**: `api.ts`/`store.tsx` already call actions by name. The request panel (`screens/Panel.tsx`) gets a "What the project knows" block calling `arbitre.memory.search` with `concerns=gesture:<id>`, `project` = the request's project (ST-49 field) or `global` + environment; `GREYED.knowledge` stays as the fallback when the catalogue lacks `arbitre.memory.search`; `GREYED.overview` names ST-50 for the chat only. The panel follows `01c-decide.png` item 8 (two titles folded, "Show the summaries"). `Knowledge.tsx` offers `global` in the project choice.

## Files and zones

| File | Change | Zone |
|---|---|---|
| `crates/memory/src/reach.rs` (new), `lib.rs` | read rule | Full |
| `crates/memory/src/key.rs` | `Locator::Gesture`, `has_path` | Full |
| `crates/memory/src/record.rs` | `Project::global`, reserved name const | Full |
| `crates/memory/src/ops.rs` | refuse `global` in `set_project`; use `has_path`; `Concerns` filter | Full |
| `crates/cli/src/wiring/arbitre_memory.rs` | `project_of`, descriptors text (`environment` input, `gesture:`), search input | Std |
| `crates/cli/tests/*` | CLI end-to-end of the denied and nominal cases | Gen |
| `crates/web/ui/src/{greyed.ts,screens/Panel.tsx,screens/Knowledge.tsx}`, `dist/` | panel block, global choice | n/a |

Nothing in `crates/core`, `crates/agents`, `crates/sqlite`, `scripts/`. No frozen-contract change (`CONTRIBUTING.md`): `Scope`, record layouts and the catalogue shape are unchanged; `arbitre.memory.*` descriptors gain one optional input `environment` (additive).

## Shared with parallel work

ST-54 (friction inbox) also edits `greyed.ts`, `store.tsx`, `dist/`; this story touches only the `knowledge` and `overview` entries and `Panel.tsx`/`Knowledge.tsx`. No sqlite migration here.
