# Decision: Review keeps one comparison per merge base, then prepares it ahead of the click

- Date: 2026-12-22 · Status: **proposed; the pilot answers Q-1 to Q-4 below.** Nothing here is built, except step A which is in progress.
- Read with: [event waits](event-waits.md), [proportional compute](proportional-compute.md), ST-225 (`.ctdd/stories/ST-225/`), ST-234 (watched repositories).
- An independent challenge (Opus, 2026-12-22) refused the first version. Its findings are folded in below.

## Goal (pilot, 2026-12-22)

A prepared report opens in under 500 ms; navigation is available at once; nothing heavy runs on a click when the data is already known; the state of the preparation is visible at once, prepared or not. No paid call, no implicit download, no storage without a retention policy.

## Facts

Eight real pull requests of this repository, throwaway store, one trial per case unless a range is given.

| Fact | Measure |
|---|---|
| Comparison never built, parse cache full | 0.9 to 13.5 s each, 31 s for the eight |
| Report whose comparison is stored, machine load 7 to 16 (`main` before #607) | 0.10 to 0.38 s |
| The same on the deployed build, machine load about 20 | 0.3 s (#482), 1.0 to 1.3 s (#589), 2.4 to 5.6 s (#510) |
| Where the time goes on #510 | 78 % rereads the changed documents, several git processes per file (`declared::collect`) |
| Size of a comparison | 1.4 MiB on average, 3.8 MiB at most here, 8 MiB at most by rule |
| Merges into `main` on 2026-12-22 | about 50, with 16 open pull requests |

1. **The key follows the tip of `main`, the content does not.** The signed key holds the requested base (RG-25). Each time the local `main` moves, the next opening rebuilds the comparison. The analyzers only see the merge base: #588 built against two positions of `main` with the same merge base gave two comparisons that differ only by `base.requested_oid` and `key`.
2. **The main store never forgets.** It is an append-only log. Preparing each open pull request there after each merge could add 50 × 16 × 1.4 MiB, about 1.1 GB a day. Opening a report after `main` moved already adds a full copy today.
3. **500 ms is not proven.** On #510 at load 20, the time left once the documents are read cheaply would still be about 0.5 to 1.2 s. The first opening after `main` moved also rereads the stored reports of every pull request (`reports_of`), which a throwaway store hides.

## Decision proposed

### Step A. Make the opening itself light

`declared::collect` reads through the shared reader of #607. A missing story sheet stays distinct from an unreadable one. No contract change. Then measure the first opening after `main` moved, on a store of realistic size, part by part, and decide what to do about `reports_of`.

### Step B. One comparison per merge base

A separate SQLite file beside the parse cache keeps the comparison under (segmentation, analyzer versions, **extractor version**, merge base, head). After the git guards, `diff.report` looks for the signed key as today, then for this entry, sets the two fields that name the requested base, and goes on through the existing path. A move of `main` then costs no analysis for a pull request whose merge base did not move.

- **Only sound results are kept.** Every analyzer succeeded and no git read failed for a passing reason (process refused, timeout). Today such a failure lasts until `main` moves; without this rule the file would carry it to every later base. The build does not report this yet: step B adds it.
- **A comparison too large to be kept** is stored as that reason, so it is not rebuilt at each opening.
- **The file can disappear.** It is opened for each operation; an entry that does not decode or does not match its key is dropped; an unreadable file is recreated.
- **Retention:** the current head of open pull requests. A replaced head or another version is dropped. A closed pull request is dropped only on a complete snapshot. Ceiling 256 MiB of content, checked before writing: at the ceiling nothing more is kept, and nothing current is evicted to make room, which would rebuild in a loop.
- **The cleanup opens that file only.** Verdicts, decisions and stored reports are in the main store: it cannot reach them.

### Step C. Prepare ahead, on events. Not for signature now

One background thread in `serve` fills the same file, one pull request at a time, only when no page request waits. It never fetches, never calls a model (`diff.interpret` stays a gesture of the pilot), never writes a verdict. Eligible: open, repository watched (ST-234; nothing for a dormant one), head in the local clone.

| Trigger | Observable today | Missing |
|---|---|---|
| `serve` starts | yes | nothing |
| The pull request snapshot changed | only while a page is open: only the page asks for `prs.refresh` | a refresh by the server (Q-2) |
| A head arrives in the local clone, `main` moves locally | no | a cheap read of the refs at each pass |
| A repository becomes watched or dormant | no | ST-234 |

Its plan must also settle: a page that joins the preparation under way without taking the second slot; a time limit, because the build's git processes have none; the signal that tells the page the state changed, since the file is not the main store; one new try at the next start after a passing failure.

States shown at once: prepared, being prepared, waiting, head not in the local clone, failed with its cause, space limit reached, repository not watched.

### What does not move

The report, the carried decisions, the verdicts and the git guards are read at each opening. Another head is another key, so a kept comparison never stands for another revision. What the page calls current is still the last snapshot, as today.

## Questions for the pilot

- **Q-1** Sign step B: the separate file, its key, its rule on sound results and its 256 MiB ceiling?
- **Q-2** For step C, may `serve` refresh the list of pull requests by itself, for watched repositories only? It reads GitHub and calls no model. Recommended: without it, a pull request pushed while no page is open is prepared only when the pilot opens Review, which is too late.
- **Q-3** The main store keeps a full comparison each time a report is opened after `main` moved. Recommended: a separate study, because verdicts rely on those records (ST-206, ST-207). The alternative is to accept the growth for now.
- **Q-4** A head that is not in the local clone stays unprepared, and the page says so. Recommended: fetching it would be a download nobody asked for.

## Not chosen

- Preparing into the main store: up to 1.1 GB a day at today's pace, never freed.
- Changing the signed key to the merge base: a new contract and unreachable old records, for the same gain.
- More analysis threads or longer limits: they hide the cost and take the machine from the builds.
- Preparing the report itself: it holds decisions that must be read fresh.

## Order and checks

| Step | Needs | Check |
|---|---|---|
| A | nothing | same reports on the eight pull requests; git processes counted; time before and after at the same load |
| B | Q-1 | `main` moves, same merge base: no analysis; merge base or extractor version moves: new analysis; a passing git failure is not kept; file deleted or damaged: rebuilt; ceiling reached: no loop |
| C | Q-2, ST-234, its own plan and contract rows | five pull requests opened during a preparation; restart in the middle; several dozen known pull requests; no git process for a dormant repository |

Cold opening, prepared opening and the response time of the other screens are measured apart.
