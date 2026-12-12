# ST-174: plan

Light cycle, same PR and same coder as ST-173.

## T-1 pure logic: `src/laws.ts` (`toDomains`, `lawLines`, `resolutionTable`, `modelCheck`, `verdictBadge`, `lockLine`, `compileInput`, `verifyInput`, `statusInput`, `verifyReduce`, `parseVerdictLine`)
Brief: reuse `api.ts` `list/str/num/strings`. Red tests: `laws.test.ts`, `inputs.cases.ts` + `ui-inputs.json` (owner-written).
## T-2 screen: `screens/Laws.tsx` (domain cards, `.law` with inline diagnostics, table, badges, Compile/Verify buttons); story section in `screens/Story.tsx`.
Brief: reads `law.status {repo}` for the repo(s) of the current project (project registry); Verify through `run`, state through `verifyReduce`; text only, no HTML.
## Wrong case
Place diagnostics on `line - 1`: the line placement test fails.
