# ST-95 a project's capacity gauge reads its environment

Size S, zone Std, light cycle (`docs/decisions/light-cycle.md`). Contract: `docs/contract/ST-95.md`.

## Need
Pilot friction (2026-12-08): OpenArbitre is declared personal and BulQ employer, but both gauges show the global 12 h. `plan.day` sums the environments on purpose (ST-84 A-6) and had no environment input.

## Acceptance criteria
- AC-1: employer 8 h and personal 4 h: `plan.day` gives 720 minutes; `environment=personal` gives 240; `environment=employer` gives 480.
- AC-2: `environment=other` is refused with `environment_invalid`.
- AC-3 (UI): a project's page shows a gauge from `plan.day {environment: <its environment>}`; Today keeps the sum.

## Limit (ponytail)
Only the capacity is per environment. Items carry no environment, so the load is the whole day list; per-environment load and busy time come with the project-to-environment join in ST-86 (calendar events already carry their environment, ST-84 PR 1). The join project to environment is done in the UI (`arbitre.memory.project.list` gives `environment`), not in `plan`.

## Tasks
- T-1: `plan.day` `environment` input, test, contract text. Files: `crates/plan/src/dayplan.rs`, `lib.rs`, `crates/plan/tests/blocks.rs`.
- T-2: project page gauge. Files: `crates/web/ui/src/screens/Project.tsx`, `model.ts`.
