# ST-153: plan

Light, zone Std. Tests first, one fresh coder. Checks: `npm test`, `npm run build`.

## T-1 PR state and icon
- Rules: RG-153-1. Files: `prs.ts`, `prs.test.ts`. Reuse: `Pr`, `toPrList` (add `state?`, `queued?`, read defensively).
- Red tests (Pr built by the existing test helper):
  - `draft_open_pr_is_draft`: `{state:'open', draft:true}` gives `'draft'`.
  - `open_queued_pr_is_queued`: `{state:'open', draft:false, queued:true}` gives `'queued'`.
  - `merged_and_closed`: `{state:'merged'}` gives `'merged'`; `{state:'closed'}` gives `'closed'`.
  - `missing_state_is_open_or_draft`: no `state`, `draft:false` gives `'open'`; `draft:true` gives `'draft'`.
  - `icons_differ_pairwise`: the five `prIcon` values have distinct `icon` + `tone` pairs (set size 5).

## T-2 Checks states
- Rules: RG-153-2. Files: `prs.ts`.
- Red tests:
  - `none_is_not_running`: `checkView('none')` equals `{icon:'minus', label:'No checks', tone:'muted'}`; `checkView('pending')` equals `{icon:'clock', label:'Checks running', tone:'amber'}`.
  - `success_and_failure`: `checkView('success').label === 'Checks pass'`, `checkView('failure').label === 'Checks fail'`.
  - `all_four_distinct`: set of `icon+tone` over the four states has size 4.
  - `unknown_state_is_none`: `checkView('weird')` equals `checkView('none')`.

## T-3 Last-known view and Refresh
- Rules: RG-153-3. Files: `prList.ts` (new), `Prs.tsx`.
- Red tests:
  - `first_load_has_no_rows_and_refreshes`: `listView(undefined,'loading')` equals `{rows:[], refreshing:true}`.
  - `snapshot_shown_while_loading`: `listView(['a','b'],'loading')` equals `{rows:['a','b'], refreshing:true}`.
  - `idle_is_not_refreshing`: `listView(['a'],'idle')` equals `{rows:['a'], refreshing:false}`.
  - `refresh_label`: `refreshLabel(true)` is `'Refreshing…'`, `refreshLabel(false)` is `'Refresh'`.
  - `snapshot_key`: `snapshotKey(undefined)` is `'all'`, `snapshotKey('bulq')` is `'project:bulq'`.

## T-4 Project scope
- Rules: RG-153-4. Files: `prList.ts`.
- Red tests: projects `[{name:'bulq',repos:['AtBulq/bulq']},{name:'other',repos:['AtBulq/other']}]`, PRs with locators `AtBulq/bulq#1`, `AtBulq/other#2`:
  - `project_keeps_its_repos`: `scopedPrs(prs,'bulq',projects).map(p=>p.locator)` equals `['AtBulq/bulq#1']`.
  - `no_project_keeps_all`: both locators, in order.
  - `unknown_project_keeps_none`: `scopedPrs(prs,'ghost',projects)` equals `[]`.

## T-5 Overview KPI
- Rules: RG-153-5, INV-153-1. Files: `prList.ts`, `Overview.tsx` (replace the dashed card by `Kpi`, link `#/prs`).
- Red tests:
  - `kpi_counts_open_non_draft`: prs `[{open,draft:false},{open,draft:true},{merged}]` give `{value:1, sub:'1 draft'}`.
  - `kpi_no_prs`: `[]` gives `{value:0, sub:''}`.

Wrong case: return `'open'` for a draft; `draft_open_pr_is_draft` must fail.

Coder brief: see `refonte-6-epics.md`, E6-B.
