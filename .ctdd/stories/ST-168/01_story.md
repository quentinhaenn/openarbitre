# ST-168: Shell and Cockpit

Spec: `.ctdd/cadre/refonte-6-epics.md` (row ST-168, "Rules across the chantier", "Screens (old -> new)"); layout oracle `.ctdd/cadre/ui-v2/wireframe.tsx` (colours from the theme tokens, never its hex). Light cycle, zone Std, UI only.

## Need
One shell for the v2 interface: a navigation of the new views, one global environment and project filter every view can read, the quota widget from the engine's `mode`, and a Cockpit that gathers what needs the pilot.

## Acceptance criteria
- AC-1 Navigation: Cockpit, Agenda, Review, Roadmap & C-TDD, Knowledge, Inbox, Projects, Terminals, Agents, Settings. Old hashes (`overview`, `needs`, `today`, `prs`, `progress`, `sessions`) land on the view that replaced them. Views not yet rebuilt keep their current screen component.
- AC-2 Filter: `All / Employer / Personal` and a project, one state (`scope.ts`); choosing an environment clears the project. A project filter hides what has no project.
- AC-3 Quota: top bar shows the 5 h / 7 d gauges and the `mode` word (Normal, Economy, Reserve); amber for Economy, red for Reserve only.
- AC-4 Cockpit: "Needs you" queue (gestures, open KG questions, plan reviews; critical first), today's capacity with `-30m/+30m` calling `plan.capacity.set {date, minutes}` (never the weekday base), next 3 slots, PR KPIs (open non-draft with drafts as subtitle; waiting for your review).
- AC-5 Overview is deleted. Needs and Questions stay while Project and Knowledge import them (moved in ST-169+); no double scrollbar.

## Tasks
T-1 pure logic with red tests; T-2 wire `.tsx`.
