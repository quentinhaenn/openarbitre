# ST-153: PRs list UX and the Overview KPI

Chantier 6, epic E6-B. Pilot UX notes (inbox): PR status icon; "no checks" looks like "checks running"; PRs screen slow, show the last known state, Refresh must show it works; PRs not scoped to the project; Overview PR tile is a stub (`Overview.tsx:77`, audit 6.6).

## Verdicts
| Note | Verdict | Evidence |
|---|---|---|
| status icon per PR (draft, open, queued, merged, closed) | confirmed missing | `prs.ts:10-26` `Pr` has `draft` only; no `state`, no `queued`. `prs.list` must give them: chantier 5 pending (see the epics file); until it does the icon degrades to `draft`/`open` |
| "no checks" renders like "checks running" | partly confirmed | words differ (`prs.ts:100`: `No checks` vs `Checks running`) and `Prs.tsx:277` passes `none` for any unknown state; whether the two icons differ is checked by T-2's test, not by eye |
| screen slow, reload on return | confirmed (UI half) | `Prs.tsx` reads `prs.list` on mount through `useRead` with no kept snapshot; the server-side "last state from the base" is chantier 5 (pending) |
| not scoped to the project | to check | the route carries the project (`#/prs/<project>`, `route.ts:6`); T-4 tests the pure filter and the coder wires it |
| Overview PR tile static | confirmed | `Overview.tsx:77` |

## Rules
**RG-153-1** `prState(pr)` is one of `draft`, `open`, `queued`, `merged`, `closed`: `merged` and `closed` from `state`, `queued` when `queued` is true and open, `draft` when `draft` and open, else `open`. `prIcon(state)` names a lucide icon and a tone; the five differ pairwise.
**RG-153-2** `checkView(state)`: `none` gives icon `minus`, label `No checks`, tone `muted`; `pending` gives `clock`, `Checks running`, `amber`; `success` and `failure` as today; no two states share icon and tone.
**RG-153-3** `listView(snapshot, load)` returns `{rows, refreshing}`: a snapshot is shown while `load` is `loading`; `refreshing` is true during a load; `refreshLabel(refreshing)` is `Refreshing…` or `Refresh`. Snapshots are kept per `snapshotKey(scope)` for the page session.
**RG-153-4** `scopedPrs(prs, project, projects)` keeps the PRs whose repository belongs to the project; no project keeps all.
**RG-153-5** `prKpi(prs)` is `{value, sub}`: open non-draft PRs, `sub` counting drafts.
**INV-153-1** The KPI tile is no longer `aria-disabled`.

## Acceptance criteria
AC-1 tests below; AC-2 returning to the PRs page shows rows before any request ends (manual, pilot); AC-3 the Refresh button changes label while loading.
