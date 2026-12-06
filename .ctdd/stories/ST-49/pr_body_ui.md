## ST-49 PR 2: project in the interface (T-5, T-6)

Stacked on PR 1 (`arbitre.project.list`). Makes the project parts of the ST-46 interface real; `crates/web/dist` rebuilt from the sources.

### What is real now
- Menu: projects come from `arbitre.project.list`, each with its waiting count.
- Project home (`#/project/<name>`): environment and repositories, the project's sessions (stop works) and its requests (same rows as Needs you); the orchestrator and the story progress stay greyed (ST-50, ST-52).
- Overview: one card per project (waiting, critical, running, top 2 requests), "Needs you now" when the server counts a critical request; projects with one come first. "My agent", story progress and the ranking by high risk stay greyed.
- Needs you and Sessions: a project filter, the project name on each row, and "placed by what the agent said" on a request placed by `declared` basis (DA F-7). The "not grouped yet" texts are gone.
- A server without the action keeps the earlier look (greyed `projects` part).

### Where
`crates/web/ui/src/projects.ts` (read model, tested in `projects.test.ts`), `screens/Project.tsx`, `Overview.tsx`, `Needs.tsx`, `Sessions.tsx`, `App.tsx`, `store.tsx` (`useProjects`), `greyed.ts`. No new dependency. Frame row marked done in `.ctdd/cadre/04_plan.md`.

### Tests, wrong cases tried
`projects.test.ts` (node test runner): filter keeps the order of the list and ignores unknown ids, unlisted ids are under no project, server counts kept, critical rule. Wrong cases tried: filter inverted, placement of unlisted ids, critical threshold, basis parsing; each failed a test. Checked in a headless Chrome against a temporary store (never the real one).

### Decision for Quentin (A-9)
The server counts blocking reports from agents as waiting; the interface has never listed them in Needs you, so a project can say "3 waiting" with 2 rows (the project home says why). Recommended: show them in Needs you in a small interface story; default taken: keep. See `arbitrations.md`.

### Gaps
Project filter is per screen, not in the route. Mutation testing does not apply to the interface.
