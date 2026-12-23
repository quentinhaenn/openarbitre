# Decision: Review keeps one comparison per merge base, then prepares it ahead of the click

- Date: 2026-12-22 · Status: **accepted by the pilot on 2026-12-22**, with the conditions under "Pilot answers". Order: A, B, C. Step C keeps its own plan and contract rows. Only step A is in progress.
- Read with: [event waits](event-waits.md), [proportional compute](proportional-compute.md), ST-225 (`.ctdd/stories/ST-225/`), ST-234 (watched repositories).
- Two independent readings (Opus, 2026-12-22): the first refused the first version, the second accepted this one with two blocking points. Their findings are folded in below.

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

1. **The key follows the tip of `main`, the content does not.** The signed key holds the requested base (RG-25). Each time the local `main` moves, the next opening rebuilds the comparison. The analyzers only see the merge base: #588 built against two positions of `main` with the same merge base gave two comparisons that differ only by `base.requested_oid` and `key`. One pull request only: step B checks the eight.
2. **The main store never forgets.** It is an append-only log. Preparing each open pull request there after each merge could add 50 × 16 × 1.4 MiB, about 1.1 GB a day. Opening a report after `main` moved already adds a full copy today.
3. **500 ms is not proven.** On #510 at load 20, the time left once the documents are read cheaply would still be about 0.5 to 1.2 s. Two more costs are not in the 78 %, because a throwaway store holds no decided report:
   - `reports_of` reads the stored reports of every pull request;
   - carrying the decisions (`carry.rs`, `placed`) computes a canonical diff again and segments it as soon as a block only adds lines, for the last decided report and for each earlier report of the same analysis, then reads the lines it compares.
4. **The signed key already has a freshness hole.** It holds the segmentation and the analyzers' versions, all at "1". The symbols they read come from the extractor of `crates/codegraph`, which has its own version (`EXTRACTOR_VERSION`, 4 today) that only the parse cache uses. After an extractor change, a stored comparison is still served until the local `main` or the head moves.

## Decision

### Step A. Make the opening itself light

`declared::collect` reads through the shared reader of #607. A missing story sheet stays distinct from an unreadable one. No contract change. Then measure the first opening after `main` moved, on a throwaway store of representative size filled with decided reports, with three parts timed apart: the documents, `reports_of`, and carrying the decisions. What to do about the last two is decided on those numbers.

### Step B. One comparison per merge base

A separate SQLite file beside the parse cache keeps the comparison under (segmentation, analyzer versions, `EXTRACTOR_VERSION`, merge base, head). The extractor version is in this key so that the file does not make the hole of fact 4 last longer; closing the hole in the signed key is a contract change, left out here. (Closed since by the amendment ST-225 of `docs/contract/ST-206.md`: the analyzer versions now name the extractor, and the entry takes it from them.) After the git guards, `diff.report` looks for the signed key as today, then for this entry, sets the two fields that name the requested base, and goes on through the existing path. A move of `main` then costs no analysis for a pull request whose merge base did not move.

- **Condition to ship:** on the eight pull requests, the comparison rebuilt from an entry is identical, byte for byte, to a fresh one. A single difference and this step is dropped.
- **Conflict:** a comparison already stored under the signed key is served first, so the entry is not used. If another process stores a different body meanwhile, `diff.report` answers `comparison_conflict` as today, the entry is dropped, and the next opening uses the stored body.
- **Bound to its store:** the file sits in the directory of the selected store, like the parse cache. A test or sandbox store in its own directory has its own file and cannot purge the entries of the real one. Two stores in one directory would share it: the file records which store it belongs to and is ignored for another.

- **Only sound results are kept.** Every analyzer succeeded and no git read failed for a passing reason (process refused, timeout). Today such a failure lasts until `main` moves; without this rule the file would carry it to every later base. The build does not report this yet: step B adds it.
- **A comparison too large to be kept** is stored as that reason, so it is not rebuilt at each opening.
- **The file can disappear.** It is opened for each operation; an entry that does not decode or does not match its key is dropped; an unreadable file is recreated.
- **Retention:** the current head of open pull requests, on its current merge base. A replaced head, a merge base the head no longer has, or another version is dropped. A closed pull request is dropped only on a complete snapshot. Ceiling 256 MiB of content, checked before writing: at the ceiling nothing more is kept, and nothing current is evicted to make room, which would rebuild in a loop.
- **Why 256 MiB:** the 16 pull requests open on 2026-12-22 take about 22 MiB at the measured average of 1.4 MiB, and 128 MiB if every one reached the 8 MiB limit. The ceiling is twice that worst case, or about 180 pull requests at the average.
- **Without a list refreshed by the server (Q-2),** replaced heads and closed pull requests are only noticed when a page is open. They pile up meanwhile. At the ceiling, new pull requests open cold again, and the page says that the space limit is reached.
- **The cleanup opens that file only.** Verdicts, decisions and stored reports are in the main store: it cannot reach them. A test deletes the whole file and checks that no verdict, decision or stored report changed.
- **Prepared is not read.** A prepared comparison is never shown as a report that was refreshed: the page tells apart "comparison prepared" and "report read at" with its time.

### Step C. Prepare ahead, on events. Its own plan, later

One background thread in `serve` fills the same file, one pull request at a time, only when no page request waits. It never fetches, never calls a model (`diff.interpret` stays a gesture of the pilot), never writes a verdict. Eligible: open, repository watched (ST-234; nothing for a dormant one), head in the local clone.

| Trigger | Observable today | Missing |
|---|---|---|
| `serve` starts | yes | nothing |
| The pull request snapshot changed | only while a page is open: only the page asks for `prs.refresh` | a refresh at `serve` start and when Review opens (Q-2) |
| A head arrives in the local clone, `main` moves locally | no | a cheap read of the refs at each pass |
| A repository becomes watched or dormant | no | ST-234 |

Its plan must also settle: a page that joins the preparation under way without taking the second slot; a time limit, because the build's git processes have none; the signal that tells the page the state changed, since the file is not the main store; one new try at the next start after a passing failure.

States shown at once: prepared, being prepared, waiting, head not in the local clone, failed with its cause, space limit reached, repository not watched.

### What does not move

The report, the carried decisions, the verdicts and the git guards are read at each opening. Another head is another key, so a kept comparison never stands for another revision. What the page calls current is still the last snapshot, as today.

## Pilot answers (2026-12-22)

The answers were given on the version before the second reading; the change to Q-2 stays inside what was authorised.

- **Q-1, step B: signed.** Independent SQLite file, the key above, only sound results, 256 MiB ceiling. Conditions: the git guards run before any reuse; merge bases that became useless are dropped too; deleting the whole file changes no verdict, decision or durable evidence, and a test proves it; a prepared comparison stays distinct from a report really refreshed.
- **Q-2, the list of pull requests: authorised.** The server may refresh pull request metadata by itself, for watched repositories only, within the existing authorisations. It respects the forge's limits, works offline, stays proportionate and never calls a model.
  - Chosen first: at `serve` start and when Review opens. No unattended traffic, and the wait on arrival can be measured.
  - Only if that wait is still felt: a slow, bounded pace. Its risks to settle then: network use while nobody watches; request limits shared with the agents; a failure shown with the age of the list and retried at a growing interval.
- **Q-3, growth of the main store: authorised as a separate study.** It examines storing identical content once, and keeping the references needed to rebuild evidence. No durable data is purged at this stage. Until then the opening still writes the completed comparison to the main store, B and C included: the growth follows the openings, not the merges.
- **Q-4, a head that is not in the local clone:** it stays unprepared, with a visible explanation. No implicit git download.
- **Step A:** measure on a throwaway store of representative size with decided reports, including the first display after `main` moved. The 500 ms goal covers the whole path of the user; engine time and display time are measured apart.

## Not chosen

- Preparing into the main store: up to 1.1 GB a day at today's pace, never freed.
- Changing the signed key to the merge base: a new contract and unreachable old records, for the same gain.
- More analysis threads or longer limits: they hide the cost and take the machine from the builds.
- Preparing the report itself: it holds decisions that must be read fresh.

## Order and checks

| Step | Needs | Check |
|---|---|---|
| A | nothing | same reports on the eight pull requests; git processes counted; time before and after at the same load; documents, `reports_of` and carried decisions timed apart, with decided reports |
| B | nothing more | rebuilt comparison identical byte for byte to a fresh one on the eight pull requests; `main` moves, same merge base: no analysis; merge base or extractor version moves: new analysis; a passing git failure is not kept; merge base replaced: old entry dropped; file deleted or damaged: rebuilt, and no verdict, decision or stored report changed; ceiling reached: no loop |
| C | ST-234, its own plan and contract rows | five pull requests opened during a preparation; restart in the middle; several dozen known pull requests; no git process for a dormant repository |

Cold opening, prepared opening, engine time, display time and the response time of the other screens are measured apart.
