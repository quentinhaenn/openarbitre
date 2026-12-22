# Decision: Review prepares its comparisons ahead, in a cache that can be deleted

- Date: 2026-12-22 · Status: **proposed; the pilot decides Q-1 to Q-4 below.** Nothing here is built.
- Read with: [event waits](event-waits.md), [resources after a work item](session-resource-lifecycle.md), [proportional compute](proportional-compute.md), ST-225 (`.ctdd/stories/ST-225/`), ST-234 (watched repositories).

## Goal (pilot, 2026-12-22)

A prepared report opens in under 500 ms; navigation is available at once; nothing heavy runs on a click when the data is already known; the state of the preparation is visible at once, prepared or not. No paid call, no implicit download, no storage without a retention policy.

## Facts

Deployed build, eight real pull requests of this repository, throwaway store.

| Fact | Measure |
|---|---|
| Comparison never built | 0.9 to 13.5 s each, 31 s for the eight, with the parse cache full |
| Report whose comparison is stored, machine load 7 to 16 (`main` before #607) | 0.10 to 0.38 s |
| The same, machine load about 20 | 0.26 s (#482), 1.0 to 1.3 s (#589), 2.4 to 5.6 s (#510) |
| Where that time goes on #510 | 78 % rereads the changed documents, several git processes per file (`declared::collect`) |
| Size of a comparison | 1.4 MiB on average, 3.8 MiB at most here, 8 MiB at most by rule |
| Merges into `main` on 2026-12-22 | about 50, with 16 open pull requests |

1. **The key follows the tip of `main`, the content does not.** The signed key holds the requested base (RG-25), so every merge makes every stored comparison unreachable. The analyzers only see the merge base. #588 built against two positions of `main` with the same merge base: the two comparisons differ only by `base.requested_oid` and `key`.
2. **The main store never forgets.** It is an append-only log. Preparing each open pull request after each merge would add up to 50 × 16 × 1.4 MiB, about 1.1 GB a day. Opening a report after a merge already adds a full copy today.
3. **Preparing is not enough for 500 ms.** The time of an already stored report must drop too.

## Decision proposed

**1. Make the open itself light.** `declared::collect` reads through the shared reader of #607 instead of several processes per file. No contract change. Measure again; if a large report still exceeds 500 ms, the declared sources, which depend only on the two commits, join the prepared entry.

**2. One prepared entry per merge base and head.** A separate SQLite file beside the parse cache holds the comparison under (analyzer versions, merge base, head). `diff.report` looks for the signed key as today, then for the prepared entry, sets the two fields that name the requested base, and goes on through the existing path. A merge into `main` costs nothing for a pull request whose merge base did not move.

**3. One background thread prepares, on events.** Triggers: `serve` starts, the pull request snapshot changed, a project or its watched state changed. No timer of its own. Each trigger recomputes the list from the current state, so a duplicate, late or missed event is harmless and a restart loses nothing already prepared.

- **Eligible:** open, its repository watched (ST-234: declared in a project, not dormant), its head already in the local clone, not prepared, not failed for this key. The watched state is read again just before the job starts. A dormant repository gets no preparation, no count and no notification.
- **Order:** reviews waiting for the pilot first, then the most recently updated.
- **Bound:** one preparation at a time, inside the existing limit of two analyses, started only when no page request waits. One slot always stays for the pilot. A page that asks for the pull request being prepared waits for it, then reads the entry.
- **Never:** a fetch, a model call (`diff.interpret` stays a gesture of the pilot), a verdict, a write to the main store.

**4. The state is shown at once**, in the list and on the page: prepared; being prepared, since when; waiting, with its position; head not in the local clone; failed, with the cause; not watched. A failure is kept until the head, the merge base or an analyzer version changes, or the pilot opens the report. It is never retried in a loop.

**5. Freshness and authority do not move.** Only the comparison is prepared: it is a function of two commits. The report, the carried decisions, the verdicts and the git guards are read at each opening. Another head is another key, so an old revision can never show as current.

**6. Retention.** Kept: the current head of each open, watched pull request. Dropped: a replaced head, a closed pull request, a repository no longer watched, another analyzer version. Ceiling 256 MiB, least recently opened dropped first: 60 open pull requests at the average size take about 85 MiB. The cleanup opens that file only. It cannot reach a verdict, a decision or a stored report, and deleting the whole file costs only time.

## Questions for the pilot

- **Q-1** Sign the design above, with its separate rebuildable file and its 256 MiB ceiling?
- **Q-2** Sign one new read action, `diff.prepared.list`: `[{pr, head, state, since, cause}]`? Without it the page cannot tell "waiting" from "never prepared".
- **Q-3** The main store keeps growing by a full comparison each time a report is opened after a merge. Recommendation: a separate study, because verdicts rely on those records (ST-206, ST-207). The alternative is to accept the growth for now.
- **Q-4** Heads that are not in the local clone stay unprepared, and the page says so. Recommendation: keep it that way. Fetching them would be a download nobody asked for.

## Not chosen

- Preparing into the main store: 1.1 GB a day at today's pace, never freed.
- Changing the signed key to the merge base: a new contract and unreachable old records, for the same gain.
- A timer, more analysis threads or longer limits: they hide the cost and take the machine from the pilot's builds.
- Preparing the report itself: it holds decisions that must be read fresh.

## Order and checks

| Step | Contract | Check |
|---|---|---|
| A. Shared reader in `declared::collect` | none | same bytes on the eight pull requests; processes counted; time at the same load |
| B. Prepared entries, read at the opening | Q-1 | `main` moves: no new analysis; `main` moves the merge base: new analysis; file deleted: rebuilt |
| C. Background thread, state on the page | Q-1, Q-2, ST-234 | five pull requests opened during a preparation; restart in the middle; several dozen known pull requests; no process for a dormant repository |

Cold opening, prepared opening and the response time of the other screens during a preparation are measured apart.
