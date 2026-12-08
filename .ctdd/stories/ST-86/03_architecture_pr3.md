# ST-86 PR 3: architecture (short)

Zones in `zones.toml` (raised, never lowered). No new crate, no new dependency: `jiff` is already in `crates/cli`; the pure core works on day indexes, so `crates/agents` gains none. `crates/plan` and `crates/core` are untouched; the frozen contract is untouched, additions are add-only (specs, last section).

| File | Role | Change |
|---|---|---|
| `crates/agents/src/forecast.rs` (+ `pub mod` in `lib.rs`) | pure `forecast`, critical chain, median, hours, short hours; plain numbers in and out | new, Std |
| `crates/cli/src/wiring/arbitre_forecast.rs` (+ `#[path]` mod and dispatch in `arbitre.rs`) | gathers `agents.epic.list`, `plan.capacity.show` per environment, projects, repository to environment, today; calls the pure core; shapes the answer, verdicts, alerts, digest | new, Std |
| `crates/cli/src/wiring/arbitre_forecast_tests.rs` | tests with fixtures | new, Std |
| `crates/cli/src/wiring/agents_epic.rs` | `size` and `after` inputs, validation, `deps_cycle`, record fields, list rows | extend (Std already) |
| `crates/web/ui/src/left.ts`, `screens/Progress.tsx` (+ tests) | `FORECAST` read, `forecastLine`, milestone and epic rows | extend, Gen |
| `docs/glossary.md`, `docs/contract/ST-86.md` | contract text | extend |

## Decisions
1. **The join is a foundation read, not an agents action** (CADRAGE): the agents module never sees plan or projects; the wiring passes numbers. Same pattern as `arbitre.item.project` (ST-101). Public module actions are called through the registry (`modules::get`), so no store layout of `agents` or `plan` is duplicated.
2. **The pure core takes day indexes**, not dates: weekday is `(weekday0 + d) % 7`; the wiring converts with `jiff`. Mutation-testable on literals, no dependency.
3. **Reuse, not rebuild**: `epic_list` rows (`progress.tasks[].at`, `kind`, `finished`, steps), `arbitre_plan::today`, `same_dir` and the ST-49 repository to project rule (as `item_project.rs`), the filters and refusal ids of `agents_roadmap.rs`, `DateInput` and `dayWords` in the UI.
4. **No stored forecast**: recomputed at each read (RG-86-8).
5. **Not done (YAGNI)**: cross-epic `after`, slack hours, per-day capacity, a pool priority setting, cut proposals.

## Flow
`arbitre.roadmap.forecast`: `agents.epic.list` (filtered by `milestone` and `repo`) -> per repository its project and environment -> per environment `plan.capacity.show` -> remaining hours per story (size, open steps) and medians over finished stories -> one pool per environment, ordered (D-6) -> `forecast` -> per milestone and epic: finish, verdict, alert, critical chain, short hours -> digest.
