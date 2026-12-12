# ST-182: Snapshot reads in the UI

Light cycle (size M, zone Gen: `crates/web/ui/**` only; no frozen-contract, authorization, presence or executor file touched). Epic: `.ctdd/cadre/refonte-6b-epics.md`, row ST-182. Builds on ST-179 (`prs.list`, `prs.version`, `prs.refresh`).

## Need

Since ST-179 `prs.list` reads a stored snapshot and nothing in the page fetches it, so the list stays empty. Opening Review must fill it, and every screen must share one reading of it.

## Acceptance criteria

- AC-1 Opening Review reads the snapshot, then sends `prs.refresh` only when `shouldRefresh`: status not `ok`, or fetched 120 s ago or more. No other screen or event fetches, except the button.
- AC-2 The "Refresh" button sends `prs.refresh` with `force: yes`; a second request while one runs sends nothing.
- AC-3 A read that is not an answer keeps the last good list, marked old; a snapshot with status `failed:<words>` keeps its rows, marked old, with the words (R-SNAP-3).
- AC-4 `prs.version` is polled every 15 s while the tab is visible; `prs.list` is read again only when `(snapshot_version, fetched_at)` moves (and, as before, when the store changes).
- AC-5 Review says how old each list is: `not fetched yet`, `updated just now`, `updated 5 min ago`, `updated 2 h ago`, `updated 3 d ago`.
- AC-6 One store for the badge, the Cockpit, the project page and Review; Review has no read and no timer of its own.

## Tasks

See `04_plan.md`.
