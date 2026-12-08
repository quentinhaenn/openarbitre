# ST-100: one-pass project setup and project settings

Light cycle, zone Std, UI only (no server change).

## Need

Pilot, live test 2026-12-08: setup is repository by repository (trust, start, paged review per card) and Remove is buried at the bottom of the project screen.

## Acceptance criteria

- AC-1: one action trusts the untrusted repositories and starts setup on every repository not running; the repositories to trust are listed before the Touch ID gesture; one window, the other calls ride on it.
- AC-2: all pending items of the project are reviewed together, grouped by repository then by kind (knowledge classes, epics); full text, files as chips; bulk tick per group; one validation for all ticked items.
- AC-3: per-item edit, "left out" summary and failure display kept; items of an untrusted repository cannot be validated.
- AC-4: the project screen has a "Project settings" card: declared repositories, and a labelled danger zone holding Remove with its existing confirmation.

## Tasks

- T-1: `groups` and `startPlan` in `setup.ts`, with tests.
- T-2: rewrite `SetupPanel.tsx` (one-pass start, grouped review, single validation).
- T-3: settings card in `Project.tsx`, Remove moved into it.
