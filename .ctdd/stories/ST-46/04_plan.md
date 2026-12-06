# Implementation plan: ST-46 (v1)

Inputs: `01_story.md`, `02_specs.md`, `03_archi.md`. Mutation testing is suspended this sprint: each test is tried against one broken variant and the PR says which. Estimates: the frame says about 4 h of active session.

## PRs

1. **PR 1** `st-46/story`: T-1 to T-4 (build, client core, shell with Needs you, panel, Touch ID, Settings Safety) and these story files.
2. **PR 2** `st-46/screens` (on PR 1): T-5 to T-7 (Today, Sessions, Knowledge, greyed screens).
3. **PR 3** `st-46/leptos` (on PR 2): T-8 (Leptos removal, CSP).
4. **CI PR** `st-46/ci` (on main, no path under `crates/`): T-9, draft, labelled `ci-change` by Quentin.

## Tasks

| Task | Content | Covers |
|---|---|---|
| T-1 | `crates/web/ui` setup: package.json, lockfile, `.npmrc`, vite, tsconfig, tailwind; `dist/` committed | AC-7, INV-1 |
| T-2 | `api.ts`, `card.ts`, `presence.ts`, `greyed.ts` + tests (`card.test.ts`, `greyed.test.ts`) | RG-1, RG-4, RG-5, RG-7, AC-4 |
| T-3 | `store.tsx`, `route.ts`, shell (sidebar, top bar, banners, prompts), Needs you, panel | RG-2, RG-3, RG-6, AC-1, AC-5, AC-6 |
| T-4 | Settings (Safety real, rest greyed); `Placeholder` for the not-built screens | AC-1, AC-2 |
| T-5 | Today: `plan.list` in order, move up/down (`plan.move`), done, add; greyed slipped, capacity, calendar | AC-1, AC-2 |
| T-6 | Sessions (`agents.session.list/stop/launch`) and Knowledge (`memory.project.list/search/read`) | AC-1 |
| T-7 | Greyed screens: Overview, Pull requests, Progress, Inbox, Project home with its real sessions strip | AC-2 |
| T-8 | Remove Leptos and its build step; tighten the CSP; check `serve install` and the tests that name the crate | AC-8 |
| T-9 | CI check "committed build = sources", Node pin, `ci.yml` Node step | AC-9 |

Each task updates `state.json` (`tasks`) at its start and end.

## Verification

`scripts/ci.sh` green before each push; interface checked in a browser against a temporary store, compared to the wireframe PNGs; notes in `07_review.md`.
