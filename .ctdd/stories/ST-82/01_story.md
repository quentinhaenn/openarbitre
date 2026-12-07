# ST-82: UI prototype gaps (PR badge, avatar menu, project page, clean up)

Light cycle (`docs/decisions/light-cycle.md`): size M, UI only (`crates/web/ui`), no server change, no frozen-contract change. Reference: the ST-45 prototype. Follows ST-77.

## Need

Five things the prototype had and the app lacks. Each is wired only to what the server already states.

## Acceptance criteria

- AC-1 PR badge. The sidebar "Pull requests" shows a grey count: the open, non-draft PRs of `prs.list` over the environments that have a login. Nothing when the prs module is off. `prs.list` carries no level, so no red.
- AC-2 Avatar menu. The top bar has a menu with Settings and "Close the Touch ID window" (the chip's own `toggleWindow`); the second is off while the window is closed.
- AC-3 Project page. A "Pull requests for you" card lists the PRs whose repo name is the last segment of one of the project's repo paths (`prsOfProject`); a "What this project knows" card shows the first 3 notes of `arbitre.memory.search` and links to Knowledge for the project. Without memory search, one line says so.
- AC-4 Clean up. Sessions shows "Clean up N idle" when N sessions are shown idle and still held (`cleanable`): it calls `agents.session.stop` on each and reports the first failure, else the first success.

## Tasks

- T-1 `prs.ts` (`prsWaiting`, `prsOfProject`), `store.tsx` (`usePrLists`), `App.tsx` badge and `Avatar`.
- T-2 `projects.ts` (`topNotes`), `screens/Project.tsx`.
- T-3 `model.ts` (`cleanable`), `screens/Sessions.tsx`.

## Left out

- Level `high` in counts and badges: the server states `critical` only (the Overview's `high` is a client-side guess on live-product requests); no level is computed server-side.
- Per-session "Clean": the row already has Stop (the same action).
- Filtering Today, PRs, Progress by project: skipped by the pilot.
- PR to project matching is by repo name, not by remote (ponytail comment in `prsOfProject`).
