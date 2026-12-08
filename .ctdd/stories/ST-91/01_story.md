# ST-91: inbox items follow their story to the end

Light cycle (`docs/decisions/light-cycle.md`): size M, zone `Std`, add-only contract (`docs/contract/ST-91.md`). Pilot decision 2026-12-08: no review agent, CI green = merge.

## Need

Triaging an item "to a story" was final: it flipped a status and nothing ever closed the item. `story` becomes provisional ("to refine"): the item can be edited, grouped under one story or PR, and it closes itself once that story is done.

## Design

- Statuses: `new`, `story` (provisional), `backlog`, `drop` (final), `done` (final, new). `inbox.triage` now also moves `story` to another status and to `done`; refused from `drop`/`done` and to the same status.
- `inbox.edit {id, text?, ref?}`: refines an open item (`new`, `story`, `backlog`); `ref` is the existing field, now the link to a story id (`ST-90`) or a PR (`#123`, URL). Grouping = several items with one `ref`.
- Done is computed in the UI wiring (CADRAGE: joins live in the wiring, the module stays blind to stories): a `story` item whose `ref` names a story that Progress reads as finished displays as done. A PR link is closed by hand ("Done"): open PR lists cannot tell merged from closed.
- Not done: the hand-to-agent launch cannot record the PR, which does not exist yet when `agents.story.draft` returns; the pilot links it by hand once the draft PR is open.

## Acceptance criteria

- AC-1 `story` to `backlog`/`drop`/`done` works; `drop` and `done` are final; same status refused (`friction_triaged`).
- AC-2 `inbox.edit` trims and stores text and ref, refuses blank values (`friction_empty`), unknown ids (`friction_unknown`) and closed items (`friction_closed`).
- AC-3 UI: "To refine" section (grouped by link, bulk "Link them", Refine, Backlog, Done, Drop); items with a finished linked story or status `done` sit in a collapsed "Done" section.

## Tasks

- T-1 `crates/inbox`: `done` status, re-triage, `inbox.edit`.
- T-2 `crates/web/ui`: `inbox.ts` (`sections`, `isDone`, `storyOf`), `screens/Inbox.tsx`.
