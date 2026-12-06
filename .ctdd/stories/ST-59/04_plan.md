# Implementation plan: ST-59, Slipped from yesterday and capacity (v2)

v2 folds the devil's advocate review (`05_da_review.md`): F-1 (move by the neighbour's stack position), F-2 (exact ids), F-3 (u64 sums). Phase 4 applied by hand (`planner` returned instructions only).

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST59-1 to 6, cases 1 to 12), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.2 (S, medium, 1.5 h).
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; catch-up on `crates/plan/src/day.rs` and `crates/plan/src/item.rs` (Full). Each behaviour has one test tried against one broken variant; the PR body lists them.
- One PR, three commits: rules, actions, interface.

## Tasks

| Task | Content | Files | Min |
|---|---|---|---|
| T-1 | Pure rules `slipped`, `later`, `fits`, `tomorrow`, `decode_capacity`, with unit tests on the boundaries (RG-2, 4, 5; cases 3, 6, 7, 8, 12) | `plan/src/day.rs` | 20 |
| T-2 | `planned_day` codec, `to_value` flags and `planned`, `Pile` reads the day, `revalidate` (`bad_planned`, `bad_capacity`) (RG-1, 2; cases 1, 2, 4, 5) | `item.rs`, `lib.rs` | 15 |
| T-3 | `plan.edit --planned / --remove-planned` (RG-1; case 11, 10 half) | `item.rs`, `lib.rs` | 10 |
| T-4 | `plan.capacity.show/set`, `plan.day`, `plan.overflow` (RG-3, 4, 5) | `actions.rs`, `lib.rs` | 20 |
| T-5 | `plan.push` with `proposal_changed`, `nothing_to_push` (RG-6; cases 9, 10) | `actions.rs` | 10 |
| T-6 | CLI end-to-end through the binary (add, edit planned, day, overflow, push, bring back, `--json`, a time zone) | `cli/tests/plan.rs` | 15 |
| T-7 | Today screen: capacity card (minus, plus), banner, slipped badge and keep, line, proposal dialog, later list; `GREYED` drops `capacity` and `slipped`; node tests for the pure helpers; rebuild `crates/web/dist` | `ui/src/*`, `crates/web/dist` | 25 |
| T-8 | Full `scripts/ci.sh`, wrong cases tried, PR body, `07_review.md` | docs | 15 |

## Pre-plan analysis
- **Over-engineering ruled out**: no `Day` type, no calendar entry, no rollover job, no per-item time. `fits` is the only rule, used three times.
- **Reuse**: `rank_changes` pattern for writing next to a record with no extension; `weights` pattern for the setting; `overdue` pattern for flags; `jiff` already a dependency.
- **Risks**: conformance test replays every action on every surface (new descriptors must conform: reads write nothing but first sight); `Value::List` input over CLI (`--ids a --ids b`) already supported by the catalogue (F-2 of nothing new).
