# ST-152: plan

Light cycle, zone Std (display only; the merge gate stays chantier 5). Tests first, one fresh coder. Checks: `npm test`, `npm run build`.

## T-1 Impact radius
- Rules: RG-152-1. Files: `prReview.ts`, `prReview.test.ts`. Reuse: `list`, `str` (api.ts).
- Red tests:
  - `no_impact_key_is_null`: `impactOf({})` is `null`.
  - `one_caller_and_one_test`: `impactOf({impact:{untouched_callers:[{symbol:'a::f',file:'crates/x/src/lib.rs'}],tests:['t1']}})` equals `{callers:[{symbol:'a::f',file:'crates/x/src/lib.rs'}], tests:['t1'], line:'1 caller outside this PR, 1 test'}`.
  - `zero_callers_says_none`: empty arrays give `line: 'No caller outside this PR'`.
  - `plural`: two callers, three tests give `'2 callers outside this PR, 3 tests'`.

## T-2 Decisions order and error words
- Rules: RG-152-2. Files: `prReview.ts`, `prs.ts` (`toDecisions` unchanged).
- Red tests: decisions `d1 respects/low`, `d2 violates/low`, `d3 uncovered/high`, `d4 uncovered/low`:
  - `violates_first_then_uncovered_by_risk`: `sortDecisions([d1,d2,d3,d4]).map(d=>d.id)` equals `['d2','d3','d4','d1']`.
  - `sort_is_stable`: two `respects/low` decisions `a`,`b` keep `['a','b']`.
  - `error_words`: `decisionsErrorWords('change_too_large')` equals `'The change is too large to read decisions (more than 1000 files).'`; an unknown id gives `'The decisions of this change could not be read.'`.

## T-3 Linked notes
- Rules: RG-152-3. Files: `prReview.ts`.
- Red tests:
  - `context_input_is_exact`: `contextInput('bulq',['a.rs'],['a::f'])` equals `{project:'bulq', files:['a.rs'], symbols:['a::f'], hops:1, max_notes:8}`.
  - `files_are_capped_at_fifty`: 60 files give `files.length === 50`, the first 50 kept in order.
  - `fresh_notes_first_stale_flagged`: answer notes `[{id:'n1',freshness:'stale',statement:'s1',scope:'project:bulq'},{id:'n2',freshness:'fresh',statement:'s2',scope:'global:employer'}]` give ids `['n2','n1']`, `stale` `[false,true]`.

## T-4 Rule coverage
- Rules: RG-152-4. Files: `prReview.ts`.
- Red tests:
  - `story_from_branch`: `storyOf({headRef:'st-152/prs', title:'x'})` is `'ST-152'`.
  - `story_from_title`: `storyOf({headRef:'fix/y', title:'ST-9: z'})` is `'ST-9'`.
  - `no_story_is_null`: `storyOf({headRef:'main', title:'chore'})` is `null`.
  - `coverage_line`: `coverageLine({rules:['RG-1','RG-2','INV-1'], gaps:['INV-1']})` is `'2 of 3 rules covered; missing: INV-1'`; no gaps gives `'3 of 3 rules covered'`.

## T-5 Wire the screen
- Files: `Prs.tsx` (remove `NotYet part="prsSummary"`, add four sections under INV-152-1), `greyed.ts` (drop the `prsSummary` entry). No test: JSX only; checked by `npm run build` and the sandbox journey of ST-159.

Wrong case: swap the `violates` and `respects` ranks; `violates_first_then_uncovered_by_risk` must fail.

Coder brief: see `refonte-6-epics.md`, E6-B.
