# ST-176: Settings and project page

Light cycle (`docs/decisions/light-cycle.md`): size M, zone Std, UI only.

## Need
Settings lacks the difficulty tiers and the role pins; the Environments card offers Connect when already bound; Get started is orphaned; the project page hides what setup did.

## Acceptance criteria
- AC-1 Tiers: `agents.settings.get` (pilot window) lists tiers 1 to 3; `agents.settings.tier` input checked as the engine does.
- AC-2 Role pins: `agents.role.list` as pins, `agents.role.unset` per pin; an unreadable pin is flagged.
- AC-3 Environments: GitHub and Google show their binding; Connect only when unbound (or Google without a token here), never while a connect runs; base capacity stays (`plan.capacity.show {environment}`); the `prs.account.set` form lives here.
- AC-4 Get started is shown in Settings and does not block when no row is to do.
- AC-5 Project page: Remove visible in the header; setup readable (state line) and replayable; compiler status of each repository (`RulesCard`).
- AC-6 Every feature of Settings, Environments, GetStarted, Project, NewProject stays or is listed in the PR body.

## Tasks
T-1 pure logic (`agentSettings.ts`, `environments.ts`, `onboarding.ts`, `setup.ts`, `projects.ts`). T-2 Settings screens. T-3 project page.
