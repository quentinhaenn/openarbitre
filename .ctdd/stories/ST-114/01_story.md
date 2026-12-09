# ST-114: the code.* actions

Full cycle (new public actions, crosses codegraph and cli), epic E2-A, size M. Specs in `02_specs.md`. Depends on ST-112, ST-113 (not ST-111). `05_devil.md`.

## Need

Audit 2.2.2: no tool exposes the graph to agent sessions or the pilot. One module `code` registers `code.map`, `code.slice`, `code.impact`, `code.symbol`.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| no `code.*` tool exists | confirmed | `crates/cli/src/modules.rs:57` lists modules, none `code`; no `"code.` action id anywhere under `crates/` |
| names `outline/callers/callees` (2.2.2) vs `map/slice/impact/symbol` (Design B) | by design | Design B and Chantier 2 supersede: four primitives; callers/callees are fields of `slice` |
| `launcher.rs` pre-injection | deferred | `crates/agents/src/launcher.rs` is a Full path (`scripts/full-paths.toml`), owned by chantier 4 |
| actions allowed to agent sessions | deferred | allow-lists live in `crates/agents` (chantier 4); here the actions exist and are readable by the pilot |

## Acceptance criteria
AC-1 to AC-3 as in `02_specs.md`: four descriptors, schemas, refusal ids; AC-4: `arbitre code symbol reconcile` works from the CLI with no extra code (generic action dispatch); AC-5: a second call on an unchanged repo reports `parsed: 0` in a `stats` key (cache hit visible).

## Tasks
T-1 module and schemas; T-2 map, symbol; T-3 slice, impact.
