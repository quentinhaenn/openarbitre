# ST-86 PR 3: architecture (short)

Zones in `zones.toml` (raised, never lowered). No new crate, no new dependency: `jiff` is already in `crates/cli`; the pure core works on day indexes and minutes, so `crates/agents` gains none. `crates/plan` and `crates/core` are untouched; additions are add-only (specs, last section).

| File | Role | Change |
|---|---|---|
| `crates/agents/src/forecast.rs` (+ `pub mod` in `lib.rs`) | pure: plan minutes, estimate and median, remaining minutes, `finish_days`, working-day slack, verdict, short minutes, wording | new, Std |
| `crates/cli/src/wiring/arbitre_forecast.rs` (+ `#[path]` mod and dispatch in `arbitre.rs`) | gathers the module reads, projects, pools, today; shapes the answer | new, Std |
| `crates/cli/src/wiring/arbitre_forecast_tests.rs` | tests against the real `Agents` and `Plan` | new, Std |
| `crates/cli/src/wiring/agents_chantier.rs` | `decide` stores `size` when given | extend |
| `crates/cli/src/wiring/agents_epic.rs` | story rows gain `size` (read from the chantier record) | extend, Std |
| `crates/cli/src/wiring/agents_progress.rs` | tasks gain `started` | extend, Std |
| `AGENTS.md` | "Task status as you go" says `started` | extend |
| `crates/web/ui/src/left.ts`, `screens/Progress.tsx` (+ tests) | `FORECAST` read, `forecastLine`, rows | extend, Gen |
| `docs/glossary.md`, `docs/contract/ST-86.md` | contract text | extend |

## Decisions
1. **The join is a foundation read, not an agents action** (CADRAGE): the agents module never sees plan or projects. Same pattern as `arbitre.item.project` (ST-101). Module actions are called through `modules::get` after `enabled` is checked for `agents` and `plan`, with a `Context` built as `call.rs` does (and `with_declared`), so no store layout of `agents` or `plan` is duplicated.
2. **Fields read** (all through public actions): `agents.roadmap.left` `blocks[].milestones[]{milestone, target}`; `agents.epic.list` `epics[]{name, title, milestone, repo, end, stories[]{id, finished, size, progress{kind, steps[]{state}, tasks[]{status, at, started}}}}`; `plan.capacity.show` `{mon..sun}` per `environment`; `plan.block.list` `{days, minutes}`.
3. **The pure core takes day indexes and minutes**, not dates: weekday is `(weekday0 + d) mod 7`; the wiring converts with `jiff::civil::Date`. Verdicts, slack, alerts and wording are pure.
4. **Reuse, not rebuild**: `item_project::resolve` for repository to project to environment (a repository as the declared repository of a fact), `same_dir`, `arbitre_plan::today`, `block::{parse_days, taken, Recurring}`, the refusals of `agents.roadmap.left`, `DateInput` and `dayWords` in the UI.
5. **No stored forecast**: recomputed at each read (RG-86-8).
6. **Not done (YAGNI)**: dependencies (PR 4), critical chain (PR 4), slack hours, calendar meetings, a pool priority setting, a share of capacity.

## Flow
`arbitre.roadmap.forecast`: `agents.roadmap.left` (refusals, targets) -> `agents.epic.list` -> per repository its project and environment -> per environment `plan.capacity.show` and `plan.block.list` -> remaining minutes per story (size, steps, samples) -> one pool per environment, ordered (D-6) -> `finish_days` -> per milestone and epic: finish, verdict, alert, short hours -> digest.
