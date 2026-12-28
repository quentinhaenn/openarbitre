# Evaluation: what background work could share

- Date: 2026-12-22 · Status: **study, the pilot decides** · Asked by the pilot: Review, Verify, builds, tests and later analyses; concurrency, progress, cancel, persistence, resume, budgets; "without imposing a generic scheduler now. First look at what exists and determine what really deserves to be shared."
- Read with: [executor](ST-37-executor.md), [Review prepared ahead](review-precompute.md), [resources after a work item](session-resource-lifecycle.md), [test folders](test-temp.md), ST-225, ST-238.
- Read in the code, unless "tried" or "measured" is written.

## In short

1. **No scheduler.** The kinds of work look alike by their words, not by their needs.
2. **Share one thing now: the machine.** Heavy suites are ordered by hand between the agents' sessions. One line, in which the suite itself holds a lock, gives them an order. No script to maintain.
3. **Make work short before making it asynchronous.** Verify took 24 min 20 s on 2026-12-22. Another session measured that one of its tests spends 48.6 s writing its traces and 0.01 s without them, and that 43 of its 50 useful tests take 14 s without traces, build excluded. A short job needs no progress, no resume and no queue.

**The question for the pilot: does every heavy suite of the agents go through that one line? Yes or no.** Recommended: yes. The reason is the rule that exists already (`AGENTS.md`, D: one heavy suite at a time), not a measure: nobody measured what two suites side by side cost.

## What exists

| Work | Runs in | At once | Cancel | Kept if the service stops | Limit |
|---|---|---|---|---|---|
| Review report (`serve/compute.rs`) | threads of the service | 2 reports, 1 summary read, 8 waiting; equal requests joined | what no page waits for never starts; nothing stops once started | nothing; asked again | none on its git processes |
| Review prepared ahead (planned) | one thread of the service | 1 pull request, after the page's requests | same | finished ones, in a file that can be deleted | to decide in its plan |
| Verify (`law.verify`) | the caller's process, and `cargo`; from the page, it holds one of the 4 HTTP workers | 1 per process, so two processes can verify together | none | nothing, and `cargo` goes on alone (tried) | none; the page waits 10 min |
| Authorized command (`agents_exec.rs`) | a process of its own | 1 per request | pilot only, stops the group | the log, and the outcome "unknown" | 30 min by default |
| Agent session | the tool's own process | 4 per work item (a setting); no limit for the machine | through the tool | its record and its conversation | none |
| Model call for a report (`diff_interpret.rs`) | a child of the calling process | 1 per data folder, a second is refused | none | that it was started, and its request | a time limit, then the group is killed |
| Refresh loops (`serve/refresh.rs`) | 2 threads of the service | equal calls joined | none | the last snapshot | per call |
| Tests and builds of the agents | outside Anvil | ordered by hand | by hand | nothing | by hand |

Left out, because light or interactive: terminals, calendar connection, forge login, store watcher, presence.

## What is the same, and what only looks it

| Question | Looks the same | Really |
|---|---|---|
| **Cancel** | "Stop it" | A process group is killed; a thread must look at a flag. Only the executor and a background Verify share the first, and it exists: `lease::stop_group` |
| **Persistence** | "Keep the result" | A verdict is evidence, in the store that never forgets. A prepared comparison can be deleted at any time, so it stays out of it. An authorized command must have an outcome even when it is lost |
| **Resume** | "Start again after a cut" | A conversation resumes; no computation does. Redoing costs seconds for a comparison, minutes for a Verify; for an authorized command it is **forbidden** without a new accord |
| **Progress** | "How far is it?" | Tests done, documents read, words of an agent: no common unit |
| **One at a time** | "One" | Per process (Verify today), per request (executor), per service (preparation), per build folder (Cargo's own lock) |
| **Priority** | "The page first" | True inside Review only, between its own requests |
| **Machine** | "Do not overload the Mac" | **Really the same:** one disk, one processor, one memory, whoever starts the work |

One lock for everything would be wrong. "Who may build in this folder", "who may use the machine" and "is this Verify already running" are three questions. With one lock, a one-second Review would wait for a long Verify.

## Share now: the machine

In `AGENTS.md`, D, in front of a whole suite or a cold build:

```
/usr/bin/perl -MFcntl=:flock -e '$^F=255; open H, q(>>), shift or die qq(lock: $!\n); alarm 7200; flock H, LOCK_EX or die qq(lock: $!\n); alarm 0; exec @ARGV or die qq($ARGV[0]: $!\n)' /Users/<you>/.cargo/anvil-heavy.lock <command>
```

It opens the file, waits for its turn, then **becomes** the command, which keeps the lock. So the lock lasts as long as the suite, whatever happens to the session that started it.

The pilot approved the direction on 2026-12-22 and asked for two checks: how it behaves when a session dies, and that a targeted test blocks nobody without reason. Tried with stand-ins under zsh and bash, then by the reviewer on a tiny crate with `cargo test` and `cargo nextest`:

| Case | Suite | Lock | Next caller |
|---|---|---|---|
| The session's shell is killed (KILL, TERM or HUP) | goes on | held by the suite | waits for its real end |
| Its whole group is killed, or its terminal is closed | stops; under nextest, KILL leaves the running tests alive until they end | freed, or held by those tests | starts at once, or after them |
| The suite is killed, a program it started lives on | stopped | held by that program, unless Node or Python started it: then the lock is free and it runs on unseen | waits for it; `lsof` names it |
| The suite ends and leaves a child behind | ended | held by the child | waits for it; `lsof` names it |
| **A targeted test runs beside it**, without the lock | starts at once | not concerned | not concerned |
| Five callers wait | | | served in order of arrival |
| A waiting caller is killed | goes on | | the others keep their order |
| Six sessions that queue again at once, 180 suites | | | never more than 5 suites of the others in between, the strict minimum |

Rules:

- **Whole suites and cold builds only.** A targeted test does not take the lock and never waits for it. **Nor does the pilot's own work.**
- **This line replaces the `pgrep` check** of `AGENTS.md`, D: followed to the letter, that check makes suites wait for targeted tests again.
- **Build folders are another lock, Cargo's own.** Two builds in the same folder wait for each other, whatever this line does. So nobody runs a heavy suite in a folder that a targeted test or the pilot uses, and never in the main checkout's `target/`, where Verify builds by default.
- **One command per line.** In `<line> a && b`, only `a` holds the lock. For several, `make <area>` or `sh -c 'a && b'`. Variables such as `CARGO_TARGET_DIR=…` go before `/usr/bin/perl`.
- **Not run** gives an exit code other than 0: 142 after two hours of waiting, otherwise a code with a message (2 when the lock or the command is not found, 13 when it may not be run). A suite can return these codes too: the message decides. Do not relaunch in a loop.
- **A wait that seems too long:** `lsof /Users/<you>/.cargo/anvil-heavy.lock` lists who holds the file and who waits. A person or the orchestrator decides what to stop. With the test runner of ST-228, a child that outlives its test was seen for a moment only (25 of 5,036 tests, before the runner waited for them), never for minutes. A test that starts a server and does not stop it would do it.
- **Never inside a suite:** it would wait for itself, two hours.
- **The file:** never delete it, or two callers can hold two different locks. Absolute path: another `HOME` would be another lock. Not in the temporary folder, which macOS cleans.
- **It binds only those who use it.** A whole suite started without the line runs beside the others, and nothing prevents it.
- **Disk:** the floor stays a check before starting. The two scripts use 14 GB to start, and stop at 11 or 10 GB. The right value is not known.

Forms refused: `lockf -k <file>` with a `pgrep` check inside (**the first version of this page: do not use it**; a suite held the lock while it waited for the targeted test of another session, and everyone behind it waited too); `lockf` on an inherited file (0 of 16 runs in order of arrival; a caller was passed over by 34 suites, which is hours with real ones); one file per waiter (two suites could start together).

It replaces the waiting part of these scripts, not their other uses (choosing a build folder, renewing dates, keeping a log).

**Later, only if missed:** an urgent rank (needed once, on 2026-12-22, and done by hand), a readable list of who waits, a log of the waits, Review's preparation staying quiet while a suite runs. The first design of this study had them, with one file per waiter. The review showed three ways for it to let two suites run together.

## Leave apart

- `lease.rs`: it takes a lock on an output file, looks at it, and stops the process group behind it. The executor uses all of it, the sessions only the lock. A background Verify would be the second user of the stop, and can use it as it is. **One danger to know:** a process that left the group keeps the file locked after the group is gone (tried on a small case). The group's number may then belong to someone else, so a second stop could kill the wrong process. Whoever adds a loop tries once.
- `compute.rs`: a page's newest request replaces its older ones. That suits a screen, not a Verify. Review's preparation extends it in the same file.
- The size of build folders: an automatic purge was dropped by ST-229 (not merged yet), because it could remove builds still in use. Its check refuses to start `nextest` above 10 GB in `target/debug` and removes nothing.
- Build folders: never shared between two worktrees (ST-229: tests that pass on the wrong code).
- Progress and resume: nothing in common today. The words of the states can be aligned when a page shows a second one.

## What would make a scheduler worth it

One of these is enough:

1. Work must start by itself, at a time or after an event, **and** survive a restart of the Mac.
2. A second machine runs work for the same store.
3. Anvil itself starts three kinds of work that each last more than a minute on all processors. Today it starts one, Verify.
4. Suites wait more than 15 minutes, three times in a week, **and** another order would have avoided it. Nothing records this today; one line of log per run would.

Until then, a scheduler would be a second source of truth about what runs, beside the processes and their locks.

## Not known

- The time that sessions lost waiting for each other on 2026-12-22.
- Whether two suites side by side cost more than one after the other on this Mac.
- The right disk floor.

## Review

Independent review (Opus, code read, locks tried on small files): go with corrections, two of them blocking. The shared command was a script of about 60 lines with one file per waiter; it is replaced by `lockf`. The facts of the table were corrected. A second reading moved a check into the `lockf` line; the orchestrator then found that this check made suites wait for targeted tests. The line was replaced the same evening, after the trials above; the same reviewer attacked it: the line holds, go once the rules are completed. They are, and were not read again.
