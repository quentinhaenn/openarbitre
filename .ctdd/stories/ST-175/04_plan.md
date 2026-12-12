# ST-175 plan

Red tests: `crates/web/ui/src/kg.test.ts` (rules AC-1 to AC-7), `setup.test.ts` (node.add). Skeleton: `src/kg.ts`.

- T-1 fill `src/kg.ts`. Brief: rules AC-1..AC-7; files `kg.ts`; reuse `api.ts` helpers (`list`, `str`, `strings`), `scope.ts` types.
- T-2 `screens/Knowledge.tsx` on `kg.ts`: search + scope select + class pills + list + inspector + neighbours + lineage + forms + questions. Reuse `ui.tsx`, `store.tsx` (`useRead`, `run`), theme tokens only (no hex), layout of `.ctdd/cadre/ui-v2/wireframe.tsx` (`activeView === 'knowledge'`, list mode).
- T-3 `setup.ts` `plan` writes through `nodeInput` (ST-176 owns the function).
- T-4 move `Row`, `Pinned`, `PlanRow` out of `Needs.tsx` (Project uses them), delete `Needs.tsx` and `Questions.tsx` and `questions.ts`' v1 parts, remove the v1 entries from `inputs.uncovered.json`, add cases to `inputs.cases.ts`, regenerate the fixture.
