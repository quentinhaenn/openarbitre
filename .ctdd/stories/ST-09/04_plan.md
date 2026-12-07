# Implementation plan: ST-09, Load and capacity per day, simulated calendar

Traceability: `01_story.md`, `02_specs.md` (RG-ST09-1 to 4, cases 1 to 18), `03_archi.md`. Mutation testing is suspended: catch-up on `crates/plan/src/agenda.rs`, `day.rs`, `dayplan.rs`. Each behaviour has one test tried against one broken variant, listed in the PR.

| Task | Content | Files |
|---|---|---|
| T-1 | Port types, error ids, `SimAgenda`, unit tests of the sim | `agenda.rs`, `Cargo.toml` |
| T-2 | `day_bounds`, `calendar_day` with unit tests (cases 1 to 12); `read_days` for a week | `day.rs`, `agenda.rs` |
| T-3 | `Plan { agenda }`, effective capacity, `plan.day` fields, overflow and push on it (cases 13 to 18) | `dayplan.rs`, `lib.rs`, callers |
| T-4 | Module-level tests with a `SimAgenda` | `tests/agenda.rs` |
| T-5 | Fast local checks, wrong cases tried, review, PR | docs |

Risks: conformance replays every action (new output fields must be declared); `&Plan` call sites change to `Plan::default()`.
