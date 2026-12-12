# ST-173: Roadmap (What's left, Gantt, phase documents)

Chantier 6, epic U. Light cycle (size M, zone Gen, UI only, nothing of authorization). Shares one PR with ST-174.

## Need
One "Roadmap & C-TDD" screen replaces `Progress` and `Gantt`: stories as an 8-phase bar with their active tier, a Gantt readable at a glance, phase documents rendered as data. Layout: `.ctdd/cadre/ui-v2/wireframe.tsx` (`activeView === 'roadmap'`).

## Acceptance criteria
- AC-1 What's left lists the stories of the global scope; each shows an 8-segment phase bar (done / current / to do) and the phase name.
- AC-2 A story's tier is the `tier` of its live session in `agents.session.list`; without a live session the card says so (no guess).
- AC-3 Gantt milestones are keyed `(repo, milestone)` and filtered by the global scope (`scope.ts`); same-named milestones of two repos stay distinct.
- AC-4 Gantt axis labels are dates at a step wide enough to read, milestone labels never overlap (lanes).
- AC-5 Phase documents are markdown rendered as data blocks: no `dangerouslySetInnerHTML`, HTML in a document appears as text (R-UI-8).
- AC-6 Tabs: What's left, Gantt, Laws (ST-174). Tokyo Night theme tokens only, no hex.

## Out of scope
Engine changes; epic drop and the epics tab of the old screen (dropped, listed in the PR).
