# ST-171: plan

Light cycle, zone Std, one PR with ST-171 and ST-172. Red tests in `crates/web/ui/src/review.test.ts` (commit "ST-171, ST-172: red tests"), then one fresh coder makes them green without touching a test. Checks: `npm test`, `npm run build`.
Brief: logic in `src/review.ts` (reuses `prs.ts`: `toPrList`, `prsOfProject`, `locatorParts`; `scope.ts` `Scope`), screen `src/screens/Review.tsx`, wired in `App.tsx` (`review`) in place of `screens/Prs.tsx`.
Wrong case to try: drop the `replace` of control characters in `mergeBlockedLines`; its test fails.
