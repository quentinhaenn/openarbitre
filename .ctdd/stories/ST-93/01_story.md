# ST-93: pick a project's repositories in two clicks

Light cycle (`docs/decisions/light-cycle.md`): size S, zone `Std`. Source: pilot, 2026-12-08, "it really has to be a directory picker". A browser never returns an absolute path from the native picker, so the server-side listing (ST-80) stays; this makes it fast.

## Need

Creating a project means typing absolute paths. The picker should open on the repositories already on the machine.

## Acceptance criteria

- AC-1 `arbitre.repos.suggest` (contract: `docs/contract/ST-93.md`, `pilot_only`): git repositories under `$HOME` (home children, then `~/Documents`, `~/Perso`, `~/Code`, `~/src` down to 3 levels), sorted, at most 200, scan capped at 1.5 s. Skipped: linked worktrees (`.git` file), hidden directories, `Library`, `node_modules`, `target`, anything deeper than the depth cap; a repository is not entered.
- AC-2 New project lists the suggestions with a type-to-filter box (case-insensitive, on the path); a click adds a repository, several can be added, an added one leaves the list. The list is fetched once per page session.
- AC-3 "Browse" keeps the ST-80 path completion, starting at the home directory (the field is seeded with the home path); a typed absolute path still works.
- AC-4 When the presence window is not open on this page, one line says so with the reopen button (shared `reopenWindow`).
- AC-5 After a successful creation the pilot lands on the project page (already done by ST-80 AC-4; unchanged).

## Tasks

- T-1 Rust: scan and action in `arbitre_dirs.rs`, tests (worktree, hidden, Library, node_modules, depth cap, budget, pilot-only).
- T-2 UI: `projects.ts` model (`filterRepos`), `NewProject.tsx`, tests in `projects.test.ts`.

## Left out

- A native folder dialog (impossible in a browser). Server-side cache: the client keeps the list for the page session; the scan is bounded anyway.
