# ST-185: Unified counters and two-number badge

Light cycle (size M, zone Gen: `crates/web/ui/**` only; no frozen-contract, authorization, presence or executor file touched). Epic: `.ctdd/cadre/refonte-6b-epics.md`, row ST-185 and "Counters". Builds on ST-181, ST-182, ST-183.

## Need

Each screen derives its own number, so the same thing is counted differently. One module, `src/counters.ts`, computes every count.

## Known disagreements (cause read in the code)

| Seen | Cause | Wrong side |
|---|---|---|
| Review badge 12, Cockpit "0 open" | The badge (`prsWaiting`) applies no environment or project filter; the KPI (`prKpis`) applies both | badge |
| Project page 19, list 0 | The page title adds the stories whose plan waits (`row.waiting + plans.length`); the list and sidebar show `row.waiting`. Read on this machine: `waiting` 0 and 19 stories waiting for a plan review | page (the table: requests only) |
| Inbox 26 vs 27 | Fixed in #446; pinned here by a test | none left |
| Badge vanishes | The PR list is kept since ST-182, but a failed `prs.account.list` empties the logins, and a failed `inbox.list` or project read zeroes a badge | the reads |

Also found: a PR merged by arbitre stays in the snapshot as `merged` (R-SNAP-5) and both old counts included it.

## Acceptance criteria

- AC-1 Review counts come from one object `{reviewWaiting, reviewOpen, reviewDrafts}`: the Review list's rows (same environment and project filter), state `open`; waiting = not draft and review requested; open = not draft; drafts = draft.
- AC-2 The sidebar Review badge shows waiting (amber, hidden at zero) and open non-draft (grey); nothing when open is zero. The Cockpit KPI reads the same object.
- AC-3 Projects list, project page title and sidebar project badge use `projectWaiting`; the page states the plans to review beside it, never added to it.
- AC-4 Inbox header and sidebar badge use `inboxNew`.
- AC-5 Cockpit shows how many sessions are working in the scope; the Agents header says the same from the same rule (working, as before).
- AC-6 A failed read keeps the last good answer for the counts (`lastOk`): inbox, projects, accounts, sessions. A module turned off still shows nothing.
- AC-7 No file but `counters.ts` names `prsWaiting`, `prKpis` or `waitingCount` (R-CNT-1).

## Not counted here

Cockpit "Needs you" (its queue's length), the engine's `sessions_live` on project rows, and per-screen list headings are unchanged.
