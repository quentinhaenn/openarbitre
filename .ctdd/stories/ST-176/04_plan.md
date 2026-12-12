# ST-176 plan

Red tests: `crates/web/ui/src/tiers.test.ts`. Skeletons marked `ST-176 skeleton` in `agentSettings.ts`, `environments.ts`, `onboarding.ts`, `setup.ts`, `projects.ts`.

- T-1 fill the skeletons. Brief: rules AC-1..AC-5; reuse `EFFORTS`, `startPlan`, `canSetup` and the existing parsers.
- T-2 `Settings.tsx` (tiers card, pins card with Unset, Get started on top of Environments), `Environments.tsx` (bindings from `githubBinding` / `googleBinding`, the `prs.account.set` form).
- T-3 `Project.tsx` (Remove in the header with a two-step confirm, setup line + Replay setup, `RulesCard` per repository).
