## What it does
Closes ST-63. Epics appear as a section on the Progress page (one screen, no new route): per project, an epic card with its milestone, "n of m done" and its stories as the existing story rows; the stories no epic declares stay in the flat list below. Drop is a pilot-only button with a confirmation, disabled while the Touch ID window is closed. The project of an epic is derived in the client from `arbitre.project.list` repos (exactly one match, else "No project"). Overview cards (frame 01a.3) get the story bar of the project's repos; projects with critical + high come first as cards, the others fold under "Show all N projects". `greyed.ts`: the overview entry now only holds "My agent" (ST-71). `crates/web/dist` rebuilt.

## Trade-offs and where
- "High" has no server source (ST-49 states only critical): derived as a non-critical request on the live product (`urgency` in `roadmap.ts`). Replace when the server states a level.
- One progress read per overview card (`ProjectCard`, `ponytail:` comment); batch it when projects pass ~10.
- Story rows are shared by extracting `StoryTable` in `Progress.tsx`; the table is now fixed-layout so columns align across cards.
- The project home still uses critical-only `needsNow`.
- A declared story with no progress row opens "No such story" from its row.

## Wrong cases tried
`projectOf` first-of-two and no slash trim, `byProject` without "No project" last, `outsideEpics` case-sensitive, `urgency` counting critical or any scope, `fold` unsorted / zero counted / label of the folded only, `total` from the stories length: each fails a test in `roadmap.test.ts` (one survived, a case was added).

## Frames
Covered: 09 (Progress, epics added), 01a.3 (cards with progress, ranking, fold). Left out: the red/grey count pills and hover breakdown, the orchestrator line (ST-50's), "My agent" (ST-71), the 01a.1 wording ("high risk, by hand").

## Mutation catch-up
Suspended this sprint; the PR changes TypeScript only, nothing for `cargo mutants`.
