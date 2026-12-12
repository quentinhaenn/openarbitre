# ST-173: plan

Light cycle. Red tests first (owner), one fresh coder, owner checks `git diff --name-only <red>..HEAD` has no test file.

## T-1 pure logic: `src/roadmapView.ts`, `src/markdown.ts`, `gantt.ts`/`left.ts` (`repo` on forecast milestones and diamonds)
Brief: reuse `progress.ts` `cells`, `gantt.ts` `buildGantt`, `left.ts` `toForecast`, `scope.ts` `inScope`, `roadmap.ts` `projectOf`. Red tests: `roadmapView.test.ts`, `markdown.test.ts`, `gantt.test.ts` unchanged.
## T-2 screens: `screens/Roadmap.tsx` (tabs), `screens/RoadmapGantt.tsx` (from `Gantt.tsx`), story page moved to `screens/Story.tsx` (from `Progress.tsx`: `useStories`, `openStory`, `ProjectProgress`, `PlanReview`, `PhaseReview` with markdown blocks); delete `Progress.tsx` and `Gantt.tsx`; `App.tsx` and importers (`Cockpit`, `Project`, `Needs`) re-pointed.
Brief: theme tokens of the wireframe, no hex, no new dependency; markdown through `mdBlocks` as React text.
## Wrong case
Render a document with `<script>` through a `dangerouslySetInnerHTML`-like path: the markdown test fails.
