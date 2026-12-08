# ST-86 PR 4: devil's advocate (findings and how each is addressed)

All findings accepted, plus the pilot's decision on "critical" (2026-12-08). This file supersedes `02_specs_pr4.md`, `03_architecture_pr4.md` and `04_plan_pr4.md` where they differ; those three are kept as written for the history.

## Pilot decision: critical = CPM
The critical path is the classic one: the longest chain of dependencies, by forecast minutes, that must finish before the milestone; its stories have zero slack. Dependencies only: the serial queue of the solo pilot does NOT make a story critical, and there is no second "queue-critical" notion. With no dependency declared, the path of a milestone is its longest single story, and the read says `no dependencies declared`. Q-2 is closed on this. `forecast::critical_chain` is the pure function; ties keep the lowest declared index. The `blocking_story` of PR 3 is unchanged.

## Findings
1. `after` absent on a re-declaration keeps the stored value (never wipes it). Present replaces it as a whole; a line `ID=` clears that story's dependencies. Tests: kept, replaced, cleared.
2. Dependencies live in their own optional record field `after` (lines `ID=DEP1,DEP2`), not inside the story pairs: the stored `stories` encoding is untouched, old records decode unchanged. (D-1 amended; no third pair element.)
3. The cycle check runs in `agents.epic.open` under the epic launch lock (after `lock(...)`, against every stored epic read inside it). An id that names no story, or more than one story across the epics (ambiguous), is refused `deps_unknown`; a stored dependency that no longer resolves is ignored at read, never an error on an unrelated re-declaration. A cycle that still slips in is read as no dependency and named in the assumptions.
4. `epic_after` dropped (Q-1 closed): dependencies are story-level only. An epic depending on another is stated on its first story.
5. Colours are CSS variables `--hue-0` to `--hue-7` in `index.css`, one set per theme (D-8 and D-9 dropped: no `palette.ts`, no theme hook; a colour setting later overrides the variables). Epic shade is the pure `shadeOf(index)` (percent of the hue mixed into the card colour, 5 steps). The hatch offset is dropped: hatching means forecast only.
6. The calendar `KIND` colours are left alone (Q-3 closed), `timeline.ts`, `Timeline.tsx`, `CalendarSync.tsx` untouched.
7. Contrast is tested against `--card` of each theme (light: white), hue by hue, ratio at least 3.0 for the four themes (`gantt.test.ts` reads `index.css`). The 4.5 text check does not apply: labels are drawn beside the bars in the theme's text colour, never on a fill.
8. Accessibility: the table is the keyboard path (a focusable scroll region with a caption and headers); the SVG is ONE element with `role="img"` and a summary `aria-label`; bars are not separate tab stops. Each bar's text (`ST-52, Cockpit epic, forecast 14 Dec 2026 to 18 Dec 2026, on the critical path`) is its `<title>` and its table row; diamonds are labelled words in the chart (`M1 target`, `M1 forecast`) and rows in the table (`no target` for a milestone without one). Critical shows as a thick outline AND the word "critical".
9. Minimal scope: no `critical[]` per milestone, no epic `title`/`milestone`/`repo`/`after` fields on the forecast read (the declared epics come from `agents.epic.list`), no cross-environment scheduling (ignored and flagged `cross-environment dependency ignored`), no hue renumbering guard (the hue is the project's position in the project list; a deleted project shifts the later ones: known ceiling, noted in the PR).

## Read as built
`arbitre.roadmap.forecast` gains, add-only: per story `start`, `critical`, `after[]`; per epic `start`; a list `finished[{id, epic, start?, finish?}]` (days from the earliest task `started` and the latest `done` task `at`; absent when unknown, shown `no dates`). Today plus the earliest start to the latest finish, target, end or forecast is the axis.

## Wrong cases tried (each failed the test named, then was restored)
critical walk picking the shortest instead of the longest chain; `place` ignoring dependencies; cycle detection looking at the wrong mark; stored `after` not kept on a re-declaration; the wiring not calling `place`; bar column shifted by one; critical label worded `critical` instead of ending `on the critical path`; two epic shades equal; a hue made unreadable in the light theme (contrast test).
