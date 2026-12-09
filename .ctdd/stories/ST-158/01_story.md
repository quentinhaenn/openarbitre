# ST-158: shell UX batch

Chantier 6, epic E6-E. Pilot UX notes ("Revue UX en bloc"): JetBrains-style background tasks overlay; triage with one Accept per proposal plus Accept all and the manual buttons behind "Other..."; GitHub account visible and Connect hidden when connected; project page (remove button too hidden, setup validation readable for a whole project). `inbox.accept` applying `proposal_to` is chantier 5 (pending).

## Verdicts
| Note | Verdict | Evidence |
|---|---|---|
| no triage progress | confirmed | `Inbox.tsx` has no indicator of a running triager; sessions are listed on `Sessions.tsx` only |
| triage needs several clicks | confirmed | `Inbox.tsx:198,291-300` shows the `TRIAGE` buttons per item plus "Accept ticked" and "Tick all"; no single accept |
| GitHub account hidden, Connect always shown | partly confirmed | `Environments.tsx:166` does show `Signed in as <login>` but `:172` renders Connect unconditionally; the account is in Settings > Environments, not a top-level Settings field |
| remove button too hidden | confirmed | `Project.tsx:156` `RemoveProject` is the last element of the page |
| setup validation per repo, hard to read | confirmed | `SetupPanel.tsx:104-` renders one section per repo with `groups(x)`, no whole-project summary |
| "setup cannot be replayed" | partly false | `SetupPanel.tsx:77` offers "Set up again" once trusted; the missing case is "nothing more to integrate" with no message |
| "inbox broken" | not reproducible here | no repro in the note; the ST-159 triage journey reproduces or closes it |
| "identity token is not for this service account" | not UI | an error id from a service account configuration, not this repository's interface |
| stories state in the database | later | needs a server migration; out of chantier 6 |

## Rules
**RG-158-1** `backgroundTasks(sessions, extra)` lists running `inbox-triager`, `setup` and `orchestrator` sessions and `extra` tasks (calendar sync). `indicator(tasks)`: none gives `null`; one gives `{label:'Triage 4/12', pct:33, href}` (`pct: null` when the total is unknown); many give `{label:'N background tasks', items}`.
**RG-158-2** `primary(item)`: an item with a proposal gives `{label:'Accept: <to>', to}`; without one `null` (manual buttons stay visible). `acceptAll(items)` lists only items with a proposal. `manualShown(item, expanded)` is true when there is no proposal or the user chose "Other...".
**RG-158-3** `githubView(logins, env, available)`: connected gives `{text:'Signed in as <login>.', showConnect:false, switchTo:[other available]}`; else `{text:'Not connected.', showConnect:true, switchTo:[available]}`.
**RG-158-4** `setupOverview(repos)` summarizes the whole project: `{repos, pending, line}`; `nothing to integrate` is worded when no repo has items.
**INV-158-1** Accept applies the proposal as the server defines it; the UI invents no routing.

## Acceptance criteria
AC-1 tests; AC-2 the indicator shows one bar per task and opens a list (manual); AC-3 "Remove this project" is reachable from a header section `Project settings` (manual).
