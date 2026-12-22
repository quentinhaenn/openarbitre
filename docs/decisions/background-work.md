# Evaluation: what background work could share

- Date: 2026-12-22 · Status: **study, the pilot decides** · Asked by the pilot: Review, Verify, builds, tests and later analyses; concurrency, progress, cancel, persistence, resume, budgets; "without imposing a generic scheduler now. First look at what exists and determine what really deserves to be shared."
- Read with: [executor](ST-37-executor.md), [Review prepared ahead](review-precompute.md), [resources after a work item](session-resource-lifecycle.md), [test folders](test-temp.md), ST-225, ST-238.
- Read in the code, unless "tried" or "measured" is written. The parts on Review and on build folders come from the sessions that own them.

## In short

1. **No scheduler.** The kinds of work look alike by their words, not by their needs. Two of them are already served by one small tool, `lease.rs`.
2. **Share one thing now: the machine.** Heavy test suites and builds are ordered by hand between seven sessions, and at least two sessions wrote their own script for it. One small command would replace them.
3. **Make work short before making it asynchronous.** Verify took 24 minutes on 2026-12-22. One of its tests spends 48.6 s writing its traces, 0.01 s without them; 43 of its 50 useful tests take 14 s without traces, build excluded (measured by another session). A job made short needs no progress, no resume and no queue.

## What exists

| Work | Runs in | At once | Cancel | Kept if the service stops | Limit |
|---|---|---|---|---|---|
| Review report (`serve/compute.rs`) | threads of the service | 2 reports, 1 summary read, 8 waiting; equal requests joined | what no page waits for never starts; nothing stops once started | nothing; asked again | none on its git processes |
| Review prepared ahead (planned) | one thread of the service | 1 pull request, after the page's requests | same | finished ones, in a file that can be deleted | to decide in its plan |
| Verify (`law.verify`) | the caller's process, and `cargo` | 1 per process (`SERIAL`) | none | nothing, and `cargo` goes on alone (tried) | none; the page waits 10 min |
| Authorized command (`agents_exec.rs`) | a process of its own | 1 per request | pilot only, stops the group | the log, and the outcome "unknown" | 30 min by default |
| Agent session | the tool's own process | 4 | pilot or tool | its record and its conversation | none |
| Model call (`interpret_ai.rs`) | a child of the service | one per call | none | nothing | a time limit, then the group is killed |
| Refresh loops (`serve/refresh.rs`) | 2 threads of the service | equal calls joined (`Flights`) | none | the last snapshot | per call |
| Tests and builds of the agents | outside Anvil | ordered by hand | by hand | nothing | by hand |

## What is the same, and what only looks it

| Question | Looks the same | Really |
|---|---|---|
| **Cancel** | "Stop it" | A process group is killed; a thread must look at a flag. Only the executor and a background Verify share the first, and it exists: `lease::stop_group` |
| **Persistence** | "Keep the result" | A verdict is evidence, in the store that never forgets. A prepared comparison can be deleted at any time, so it must stay out of it. An authorized command has an outcome that must be known even when it is lost |
| **Resume** | "Start again after a cut" | Nothing resumes today. Redoing costs seconds for a comparison and minutes for a Verify; for an authorized command it is **forbidden** without a new accord |
| **Progress** | "How far is it?" | Tests done, documents read, words of an agent: no common unit. A common percentage would be invented |
| **One at a time** | "One" | Per store (Verify), per request (executor), per service (preparation), per build folder (Cargo's own lock) |
| **Priority** | "The page first" | True inside Review only, between its own requests |
| **Machine budget** | "Do not overload the Mac" | **Really the same:** one disk, one processor, one memory, whoever starts the work |

One lock for everything would be wrong. "Who may build in this folder", "who may use the machine" and "is this Verify already running" are three questions; with one lock, a one-second Review would wait for a long Verify.

## Share now

### 1. The machine slot and the disk floor: one command

Real users today: the sessions that run suites (seven on 2026-12-22, ordered by hand by the orchestrator), and the private scripts written for it.

`scripts/heavy.pl <command…>`, used in front of a whole suite or a cold build:

- **A waiting line made of files.** Each caller puts a ticket in one folder of the user, named by its time of arrival, and holds a lock on it. The oldest ticket still locked runs. The system frees the lock when a process dies, so nobody cleans up after a crash. A lock alone gives no order: sessions were overtaken on 2026-12-22.
- **Visible.** The ticket holds the session, the folder and the command: listing the folder says who runs and who waits.
- **`--urgent`** goes before the others. The orchestrator moved an urgent fix ahead by hand the same evening.
- **Disk floor:** does not start under 14 GB free, stops its own command under 11 GB. Both values come from the private scripts and are to be measured.
- Not in `scripts/test-tmp.pl`: that runner starts once per test program, after the build. It is too late for the disk, and it would give one slot per program.

About 60 lines and their tests. Perl for the reason given in [test folders](test-temp.md). A targeted test does not take it.

**The pilot's own work never waits for it.** Verify and Review started from the page run at once. Verify can hold a ticket without waiting, so that the agents' suites wait for it; the preparation of Review can look at the line and stay quiet while a suite runs. These are one line each, to add when those pieces are built, not conditions of this one.

### 2. The words

The same word for the same fact, in the page and in the actions: `waiting`, `running`, `done`, `failed` (with its cause), `timed_out`, `cancelled`, `cut` (the process is gone and left no outcome). The executor keeps `unknown` for a cut command, because its effect may have happened. This is a table in the glossary, not code.

### 3. Already shared: `lease.rs`

Take, look at and stop a process group through a lock on its output file. The executor and the sessions use it; a background Verify would be the third. Nothing to extract. One limit found on 2026-12-22 (tried on a small case): a process that left the group keeps the file locked after the group is gone, so "locked" does not prove that the group's number is still ours. The second attempt on the same run is the dangerous one; whoever adds a loop must try once.

## Leave apart

- `compute.rs`: its rule (a page's newest request replaces its older ones) makes sense for a screen, not for a Verify. The preparation of Review extends it, in the same file.
- The purge of build folders: it is safe because it acts in its own folder and knows what its own run will start. A central service would not know it.
- Build folders: never shared between two worktrees (the ST-229 defect: tests that pass on the wrong code).
- Progress and resume: nothing in common to share today.

## What would make a scheduler worth it

Any **two** of these, observed and not feared:

1. Anvil itself starts three kinds of heavy work that compete for the machine. Today it starts one, Verify; the suites are started by agents in their terminals.
2. The waiting line shows waits long enough to change the pilot's day, and changing the order would shorten them. The tickets give that measure for free.
3. Work must start alone at a given time or after an event, and survive a restart of the machine.
4. A second machine runs work for the same store.

Until then, a scheduler would add a second source of truth about what runs, beside the processes and their locks.

## Order proposed

| Step | Size | Condition |
|---|---|---|
| Verify made short (ST-238: traces, named tests) | S, then S | under way |
| `scripts/heavy.pl`, and one line in `AGENTS.md` | S | the pilot's yes: it changes how every session works |
| The table of words in the glossary | XS | with the next page that shows a state |
| Measure Verify again, then decide what of its background run is still useful | none | after the first step |

## Not known

- The time lost by sessions waiting for each other on 2026-12-22: nobody recorded it.
- Whether two suites side by side cost more than one after the other on this Mac.
- The right disk floor.
