# ST-158: plan

Light, zone Std. Tests first, one fresh coder. Checks: `npm test`, `npm run build`. The inbox item shape (`proposal.to`) is `inbox.ts` today; `inbox.accept` semantics come from chantier 5.

## T-1 Background tasks
- Rules: RG-158-1. Files: `background.ts` (new), `App.tsx` (overlay bottom right, polite live region), reads `agents.session.list`.
- Red tests:
  - `nothing_running_is_null`: `indicator([])` is `null`.
  - `one_task_with_progress`: `indicator([{id:'s1',kind:'triage',label:'Triage',done:4,total:12,href:'#/inbox'}])` equals `{label:'Triage 4/12', pct:33, href:'#/inbox'}`.
  - `unknown_total_is_indeterminate`: `{label:'Setup', done:undefined, total:undefined}` gives `pct: null` and label `'Setup'`.
  - `many_tasks`: two tasks give `label: '2 background tasks'` and `items.length === 2`.
  - `from_sessions`: `backgroundTasks([{id:'s1',role:'inbox-triager',state:'running'},{id:'s2',role:'codeur',state:'running'},{id:'s3',role:'setup',state:'stopped'}], [])` equals one task `{id:'s1', kind:'triage', label:'Triage', href:'#/inbox'}` (a coder session and a stopped session are not background tasks).

## T-2 One Accept
- Rules: RG-158-2, INV-158-1. Files: `inbox.ts`, `Inbox.tsx`.
- Red tests:
  - `proposal_gives_one_accept`: `primary({id:'f1', proposal:{to:'story'}})` equals `{label:'Accept: story', to:'story'}`; `{to:'drop'}` gives `'Accept: drop'`.
  - `no_proposal_no_accept`: `primary({id:'f2'})` is `null`.
  - `accept_all_only_proposed`: `acceptAll([{id:'f1',proposal:{to:'story'}},{id:'f2'},{id:'f3',proposal:{to:'task'}}])` equals `['f1','f3']`.
  - `manual_hidden_behind_other`: `manualShown({id:'f1',proposal:{to:'story'}}, false)` is `false`, with `true` it is `true`; an item without proposal is `true` always.

## T-3 GitHub account
- Rules: RG-158-3. Files: `environments.ts`, `Environments.tsx` (`:166-172`).
- Red tests:
  - `connected_hides_connect`: `githubView({employer:'qh-pro'}, 'employer', ['qh-pro','qh-perso'])` equals `{text:'Signed in as qh-pro.', showConnect:false, switchTo:['qh-perso']}`.
  - `not_connected_shows_connect`: `githubView({}, 'employer', ['qh-pro'])` equals `{text:'Not connected.', showConnect:true, switchTo:['qh-pro']}`.

## T-4 Project page
- Rules: RG-158-4. Files: `setup.ts`, `SetupPanel.tsx` (whole-project overview above the per-repo list), `Project.tsx` (`Project settings` section in the header area holding Remove).
- Red tests: repos `a` (items: 3 knowledge, 1 epic) and `b` (items: 1 knowledge), both trusted:
  - `overview_counts_the_whole_project`: `setupOverview([a,b])` equals `{repos:2, pending:5, line:'2 repositories, 5 items to review: 4 knowledge, 1 epic'}`.
  - `nothing_to_do_is_worded`: two repos with no items give `line: 'Nothing more to integrate in 2 repositories.'`.
  - `singular`: one repo with one knowledge item gives `'1 repository, 1 item to review: 1 knowledge'`.
- No test for the Remove placement (JSX); the ST-159 journey checks it.

Wrong case: let `indicator` count `codeur` sessions; `from_sessions` must fail.

Coder brief: see `refonte-6-epics.md`, E6-E.
