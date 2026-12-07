# ST-66 - Create a project where projects live

Light cycle (`docs/decisions/light-cycle.md`): size S, UI files only, no new server action, no contract, authorization, presence or executor change.

## Need

Quentin's first real use (2026-12-07): creating a project is hidden in the Knowledge screen ("Declare a project"). He wants a "New project" entry in the sidebar project list and on the overview. It asks for name, environment and repositories.

## Frames (ST-45 wireframe)

01a-overview and 01b-project-needs-you show the sidebar "Projects" list and the overview "Projects" section, but no "New project" control in either. The entries go at the end of the sidebar project list and in the overview Projects heading row; noted in the PR as an addition to the frozen frames.

## Acceptance criteria

1. The sidebar Projects block ends with a "New project" link, shown even when no project exists yet.
2. The overview Projects section has a "New project" link next to its heading.
3. Both open a "New project" page (`#/new-project`) with name, environment (employer/personal) and repositories (comma separated).
4. Submitting calls the existing `arbitre.memory.project.set` through `setting` (Touch ID window rule unchanged), name trimmed, repositories split on commas, trimmed, empties dropped.
5. A blank name is not submitted.
6. The Knowledge screen no longer holds the form; it keeps a link to the new page.

## Tasks

- T-1: `projectInput` in `projects.ts` with a unit test.
- T-2: `NewProject` screen (the form moved from Knowledge), route and title.
- T-3: sidebar and overview links; Knowledge keeps a link only.
- T-4: build `dist`, tests, review.
