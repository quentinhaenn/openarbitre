# ST-231 - Work: pull requests by project and repository

Light cycle, size M, zone Gen (interface only). Asked by the pilot on 2026-12-22, from the first real use (P1).

## Need
Work opens on one flat list: twelve pull requests of every repository, then eight fixtures under the same look. The pilot cannot fold what he is not working on, and nothing separates the list he navigates from the page he reads.

## Rules
- **R-1 groups.** The list is grouped by declared project, then by repository (`owner/name`). Projects keep the order the server gives; a repository no declared project holds sits last under "No project", which says why it is there and links to Projects. Inside a repository the order of the engine (its triage) is kept. With a project selected, only that project groups the rows. While the project list is pending or if it failed, rows are grouped by repository only, under a line that says so and that no fold hides.
- **R-2 counters.** Each header counts what is open and what is a draft: "3 open · 2 drafts"; a zero part is left out. The head of the list counts all of them.
- **R-3 fold.** Each project and each repository folds. The closed ones are remembered on this device (`localStorage`); a new project or repository starts open. Unreadable or refused storage means everything open, never an error.
- **R-4 the current one is never lost.** A closed header that hides the selected pull request carries the current mark.
- **R-5 rows.** The repository is in the header, not repeated on each row. A row says "draft" and "your review" when they hold. The title is cut at three lines; the whole title stays in its tooltip.
- **R-6 examples.** The fixtures leave the daily list. "Examples" at the bottom of the list opens them (`#/review?m=examples`), labelled as examples, with a way back. A link to one example (`#/review?sel=f476`) still opens it, with the list of examples beside it.
- **R-7 two zones.** The list is an iron rail, the reading zone is always the lit page, with or without a pull request open. The edge between them is visible in every theme and does not rest on colour alone.

## Not here
- Which repositories are watched: b-diff's scope story filters before `reviewRows()`. When `prs.list` serves the project of a pull request, `groupPrs` reads it instead of matching folder names, the one place to change.
- The old list (`m=live`) and the Agents and Roadmap tabs keep their layout.

## Tasks
- T-1: `prGroups.ts` skeleton, red tests, red browser journey.
- T-2: `prGroups.ts`.
- T-3: the list in `ReviewG3.tsx`, the examples path, `g3.css`.
- T-4: captures at 1440 and 390.
