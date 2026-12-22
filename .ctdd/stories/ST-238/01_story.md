# ST-238: Verify runs in the background, with progress, a kept result and a stop

Pilot's request, 2026-12-22: diagnose the 10-minute limit of Verify, say what goes on after it, then study a run in the background with progress, a persistent result and a cancel, without blocking the rest of the application, on the existing mechanisms.

**State: diagnosis and proposal. No code before the pilot's answer** (decisions D-1 to D-5, end of this sheet; contract text in `docs/contract/ST-238.md`).

## 1. Diagnosis

The 10-minute limit is the browser's only. On the server nothing stops: the run goes to its end and its verdicts are stored. Four real defects sit around it: the page refuses every other pilot action for 10 minutes, a failure that comes late is lost, a few repeated clicks make the whole application unavailable, and a restart of the service leaves `cargo` running with no trace.

### The live run (observed by the orchestrator, read-only)

Started 21:27:44 by the deployed service, ended by itself about 21:52:05: 24 min 20 s, more than 14 minutes after the browser gave up. `cargo test -p anvil` took about 22 min, `cargo test -p anvil-agents` about 2 min 20 s. The store's journal was written at 21:52:05, which fits the verdict records; their content was not read. The hits folder of the run was removed (normal end). Not known here: the verdict itself; the Laws screen shows it.

### Proved on a throwaway store

Copy of the deployed binary (sha256 `56414c89…`), sandbox stores, one-rule repository, a stub `cargo` that sleeps then prints a libtest line, isolated `HOME` and `PATH`, free ports. No compilation, no contact with the service or the real store.

| # | Case | Result |
|---|---|---|
| A | The client leaves after 3 s, `cargo` takes 12 s | The run ends and its verdict is stored 9 s after the client left |
| B | Four clicks, each client gone after 3 s | The four HTTP workers are held: `actions` and `law.status` do not answer (2 s limit) until the first run ends. The four runs then execute **one after the other**, although nobody waits for them |
| C | `cargo` ends at once, a process it started keeps the pipe 12 s | The answer comes after 12 s: the run waits for the last holder of the pipe, with no limit |
| D | `SIGTERM` to the service during a run | The service exits, `cargo` goes on (parent 1), `law-hits/<pid>-0` stays, and after a restart `law.status` says nothing of the run |
| E | An abandoned run in which `cargo` cannot compile | `law_test_run_failed` goes to a closed connection: nothing in the store, nothing in the service log. **The failure is lost** |
| F | Other actions while one run holds one worker | They answer in 3 to 6 ms |
| G | `SIGTERM` to a process started under the service | It does not die; the same process started from a shell does. The service blocks `SIGTERM` and `SIGINT` for its own `sigwait`, and its children inherit that |
| H | Priority | The service runs at priority 4 and so do its children (`git`, `claude`, sampled), because its launchd agent says `ProcessType Background`. The same CPU loop took 0.57 s normally, 1.92 s under `taskpolicy -b` (one measure, loaded machine) |

### Only read in the code

- After the browser gives up, the rules on the Laws screen do take the new verdicts: `useRead('law.status')` reads again when the store changes. The Verify panel keeps "this may have been done, or may still be finishing"; a reload resets it and enables the button again, which leads to case B.
- While the page waits, `busy` in `store.tsx` refuses every other pilot action. It exists so that a second click does not replace a Touch ID prompt; Verify opens no prompt.
- `revision_moved`, `law_check_failed` and `verdict_not_recorded` are lost in the same way as E.
- `SERIAL` is one lock for the whole process: a Verify on another repository also waits and holds a worker.
- launchd kills what is left of the job's process group when the service stops (`man launchd.plist`, `AbandonProcessGroup`, not set). `cargo` is in that group today, so under launchd case D probably ends in a killed `cargo`, with no trace either. Not tested: it would need the real service.
- The signed binary is not at risk: the tests build in `target/debug`, and `cargo clean -p` runs only when the target folder is outside the repository. A deployment does move the checkout, so a run that spans it ends in `revision_moved`.
- G concerns the executor too: a gesture started from the page probably never sees `SIGTERM` when it is interrupted, only `SIGKILL` 5 s later. **Not tested.** Separate fix, see section 5.

### Why it takes 22 minutes

The laws name 50 distinct tests (13 in `anvil`, 37 in `anvil-agents`); `law.verify` runs every test of both crates, about 3 000 (`#[test]` counted in the sources). Review of ST-209 measured 461 s for the same command; the live run took three times as long, under background priority and with other builds on the machine. The share of each cause is not measured. Section 5 proposes the follow-up.

## 2. What exists, what it gives, what is missing

| Mechanism | Gives | Missing for Verify |
|---|---|---|
| Queue of `serve/compute.rs` (ST-225) | Keeps long work off the HTTP workers; joins identical waiting requests | Answers on the connection that asked; nothing persistent, no stop; a request equal to a **running** one runs again; a run would hold one of the two analysis slots of Review for 20 min. **Not used** |
| `Flight` of `serve/refresh.rs` | A second call takes the result of the first | The second call still holds a worker until the end. **Not used** |
| Executor: `lease.rs` and the envelope of `agents_exec.rs` (ST-37) | A process outside the service, in its own group; a kernel lock that says "running" without a PID file; a stop with 5 s of grace, then kill; a run whose process is gone is recognised | `take` (run lock), `probe` and `stop_group` (output of `cargo`) are generic: **reused unchanged**, with the envelope pattern (own group, first line within 10 s). `launch` and `wait` are not: they run a shell command and wait for the last holder of the output up to the limit, which is right for a gesture and not here |
| `serve/changes.rs` | The page learns that the store changed, and reads again | Each write makes every open page read again: right for start and end, wrong for progress |
| Verdict records of `law.rs` (ST-209) | The verdict per rule, dated by its revision, `stale` when it moved | Say nothing of a run in progress, or that failed. **Unchanged: they stay the only place of a verdict** |

## 3. Proposal

Verify started from the page runs in a process of its own, the **runner**. The runner calls the same `verify` function as the command line, with three things added around `cargo`: its output goes to a file, it can be stopped, it has a limit. One record per checkout keeps what became of the last run.

```
page ── law.run.start ──> service ── spawns ──> runner (own group): verify() ── spawns ──> cargo (own group)
  ▲                          │                    │ holds the run lock from start to outcome     │ output: one file per crate
  │                    answers at once            │ writes verdicts and outcome in ONE write
  └──── law.run.show (every 3 s while running) <── run lock + run record + output files
```

**Rules**

- **R-1 Start** answers once the runner holds the lock and has written its record; after 10 s it answers `starting`. No HTTP worker is held after that, and the page does not raise `busy`.
- **R-2 One run at a time** (decision D-5), under one lock, `<data>/law/run.lock`, in which the runner writes its `run` and its checkout as soon as it holds it. A second start on the same checkout answers `joined`; on another checkout it is refused `law_verify_running` with the name of the one that runs. A reader takes the lock for an instant to look at it, so a runner that finds it held tries again for one second before it gives up.
- **R-3 State is derived, not maintained.** Outcome recorded: that outcome. No outcome, and the lock is held **by this run** (the id written in it): `running`. No outcome otherwise: `cut`. The runner holds the lock from before its record is written until after its outcome is. A reader makes two reads, so before it says `cut` it reads the lock, then the record, once more. The record is made of separate fields: a cancel written by the service never puts back an outcome the runner has just written. Every later write names its `run` and is dropped when the record belongs to another one.
- **R-4 Outcomes:** `done` (`blocking` says whether a verdict blocks), `failed` (the refusal's id and message are kept), `timed_out`, `cancelled`, and the derived `cut`. The verdicts and `done` are one store write: **no other state can come with new verdicts**, and `done` cannot come without them. The run record never repeats them: they are read in `law.status`.
- **R-5 Attached to the revision.** The record keeps `head`, and `clean` once the revision of every domain is read. The verdicts keep their full revision and their `stale`. A run started on uncommitted changes says so, in `joined` too: an edit made in a tree that was already dirty is not seen as a move today (limit of ST-209). Amendment C (section 8) closes it.
- **R-6 Progress** is read from the output files, never written to the store: step (`checking`, `building`, `testing`), crate and its rank (`1 of 2`), tests done, time elapsed. No percentage and no remaining time: cargo does not announce the total before each program starts.
- **R-7 Restart.** The runner is outside the service's process group, so a restart or a deployment of the service should not stop it, and the page finds it again. Tested on a plain `serve` for a child process (case D); under launchd, only read in its manual: to be checked on the first real deployment. If launchd did stop it, the state would be `cut`, never a false result.
- **R-8 A dead runner** (killed, crashed, reboot) reads `cut` at once, and nothing can write a verdict after it, because the runner was the only writer. `cargo` may survive it. The next start, on any checkout, looks at the last run of the store: if it has no outcome and the output file of its `cargo` is still locked, that group is stopped, and only then are the old files removed. A run that has an outcome is never signalled: its group id may have been given to someone else. Amendment A (section 8) no longer waits for that next start.
- **R-9 Cancel** writes the request, naming the run. The runner sees it within a second while `cargo` runs, and between two steps otherwise (compile check, code index, git reads); it stops `cargo`'s group (`SIGTERM`, 5 s, `SIGKILL`), reads nothing of its output, and writes `cancelled`. It looks once more just before the final write; after that write the run is `done` and the cancel answers so.
- **R-10 Limit: 60 minutes**, a constant, seen at the same moments, same stop, outcome `timed_out`. The live run took 24; the executor's 30 would be too close. A `cargo` that dies of a signal nobody here sent ends the run as `failed`, never as a verdict on the tests that did not run.
- **R-11 No wait on strangers.** The runner waits for `cargo` itself, not for the last process that keeps its output open (case C). One output file per crate: a stray process cannot write into the next crate's result, nor hold back the next run. The file is opened and locked with the standard library, handed to `cargo`, and the runner keeps no copy: the lock then means "`cargo` or a descendant is alive".
- **R-12 Signals.** The runner unblocks `SIGTERM` and `SIGINT` before it starts anything (case G); without it a cancel is always a kill.
- **R-13 Paths.** The store is passed explicitly, as is the canonical path the repository rule checked. `repo` must be the top level of the checkout; start and show resolve it the same way, so they find the same record. No shell. The build folder is always `<checkout>/target`, whatever `CARGO_TARGET_DIR` says.
- **R-14 Command line unchanged:** `anvil law verify` stays synchronous, prints what it prints today and takes no lock; an agent session keeps `law.verify` on its own copy. Accepted for now: a run from a terminal does not appear in the page and can overlap one from the page. Cargo's own lock orders the builds, and each verdict stays dated by its revision.

**Why a process and not a thread of the service:** a thread is shorter to write, but every signed deployment restarts the service and would cut a 24-minute run.

**The page:** Verify becomes "Verify running: anvil (1 of 2), 1 240 tests done, 12 min" with Cancel, found again after a reload; then the end of the last run, its date and its revision, above the rules. It reads `law.run.show` every 3 s only while a run is in progress and the tab is visible.

**Presence and authorization.** Starting and cancelling are `pilot_only`, behind the presence window (amendment B, section 8). The page already keeps Verify off without an open window; an extra touch is asked only after a reload. What a caller gains over `law.verify`: the run outlives it.

**With the test runner of ST-228 and the build folders of ST-229** (read in `scripts/test-tmp.pl` and its decision; answers of the stream that owns them, 2026-12-22):

- The names of the tests do not change: plain `cargo test` prints the same `Running …` lines with and without the runner (tried by that stream on a small crate). `law.verify` reads only what comes before the parenthesis. A real `law.verify` of this repository through the runner has not been run yet.
- The runner stays in `cargo`'s process group, passes `SIGTERM` on and keeps the output open until it has removed its temporary folder, 2 s at most in the ordinary case. So the lock of the output file (R-8, R-11) frees after that cleanup, inside the 5 s of grace. After a `SIGKILL` the folder waits for the next run. This needs R-12: the runner gives the test the signal mask it received.
- ST-229 will compare where the test program sits with its checkout, and does not read `CARGO_TARGET_DIR`: `<checkout>/target` (R-13) passes. A refused program prints no test line; when all are refused the run is `failed`, never a verdict. When only some are, their checks would read `MISSING`: P-1 must treat a program that starts and announces no test as a `failed` run.
- The planned purge of `target/` could have removed a program that a run had not started yet. That stream closes it: no purge for the hour after a plain `cargo test` program starts. An instant remains between the end of the build and the first program; it is left open.

## 4. Size and deliveries

| Delivery | Content | Size | Needs |
|---|---|---|---|
| **P-0, apart, first** | (a) the page sends Verify outside `busy`: the other actions are free from the first second; (b) a second Verify over HTTP is refused at once with `law_verify_running` instead of holding a worker (case B) | S: about 15 lines in `serve/routes.rs`, 15 in the page, plus tests | D-1 |
| **P-1, smallest first delivery** | Start, progress, kept outcome, `cut`, limit, the page | M: pure state and progress in `crates/ctdd`, a new `wiring/law_run.rs` with the runner, `verify` and `cargo_test` given the optional watch, the Verify panel. `lease.rs` is not changed | D-2, D-5 |
| **P-2** | Cancel | S on top of P-1: the stop already exists for the limit | D-3 |

P-1 and P-2 run the full cycle. P-0 adds one contract row; the contract is thawed during the rebuild (`CONTRIBUTING.md`), so the light cycle is proposed for it, if the pilot agrees under D-1.

P-0 in detail: the "running" mark is released by a guard, so that a panic cannot block Verify until a restart; the page has its own words for the refusal, not "No verdict was recorded"; one new effect, the pilot can now move the checkout during a run, which then ends in `revision_moved`. P-0 leaves one worker held during a run, a late failure still lost, no progress, no stop.

**Tests that must fail first** (P-1, P-2): start answers while the stub `cargo` runs, and four starts leave every worker free; the second start joins, another checkout is refused; client gone, then failure: found again by `show`; service restarted during a run: still `running`, then `done`; runner killed: `cut`, no verdict, and the next start stops the surviving `cargo`; limit: `timed_out`, no verdict, group gone; cancel with a child that ignores `SIGTERM`: gone, `cancelled`, no verdict; cancel naming an older run: nothing stops; a stray holder of the output delays nothing; `show` in a loop during start and end never says `cut` for a healthy run; a cut run on A while B runs reads `cut`; a cancel written during the final write leaves `done`; a start on B stops the `cargo` left by A, and one after a normal end signals nobody; `cargo` killed from outside: `failed`; a hostile path (space, `$(…)`) as repository; the verdicts land in the store the service was given; each row of the caller table; progress read from a real cargo output. The stub of section 1 makes them fast: no compilation.

**Conformance** (frozen tooling, not touched): its generic call sends `repo: "a"`. `law.run.start` requires an absolute path and refuses `repo_not_declared` before any git call; `law.run.show` looks a path up in the records and answers `none`. Neither needs the exemption `law.verify` has. By reading; if the suite says otherwise, that is a pilot stop.

## 5. Found on the way, outside this story

1. **Run only the tests the laws name.** Probably the largest gain (50 tests instead of about 3 000), and open since ST-209 (OPEN-209-8). It changes what is measured: a case counted by an untagged test would no longer count, and the recorded command changes. It needs a measurement and its own contract line. Recommended right after P-1.
2. **Signals blocked in the children of the service** (case G), executor included: to be tested, then fixed in the Full file `agents_exec.rs` or at the root in `serve`. Separate PR.
3. **Background priority** (case H): polite to the workstation, slow for a run the pilot waits for. To be decided with a measurement, not here.
4. **Test leftovers.** `hits_left_by_a_killed_run_are_not_counted` (`law_tests.rs`) plants eight `law-hits/<pid>-0..7` folders in the real target folder and does not remove them all: these are the `82512-*` folders of 21:39, each with a 140-byte `hits.tsv`. Under `cargo test`, which runs the tests as threads of one process, it can also plant them under the run of a neighbour test. Small test fix, to go with P-0.

## 6. Decisions asked of the pilot

- **D-1** P-0 now, before the rest, as a light cycle, with its error id `law_verify_running`? Recommended: yes.
- **D-2** P-1 as described, with the contract rows of `law.run.start` and `law.run.show`? Recommended: yes.
- **D-3** Who cancels: the pilot only, behind the presence window (recommended), or whoever may start?
- **D-4** After P-1, measure then propose the run limited to the tests the laws name? Recommended: yes.
- **D-5** The request says one run per repository. Recommended instead: **one run from the interface at a time**, a start on another repository being refused with the name of the one that runs (a terminal stays outside, R-14). Each run is a heavy suite, and Verify already runs one at a time today. The alternative, one per checkout, lets several suites run side by side.

## 7. Independent review (Opus, before the PR)

Two passes, by reading only: nothing was run, and the figures of section 1 were not repeated. The first pass found five blocking points on a first design, in which the runner launched `anvil law verify` through the executor's shell: an old run could write over a new one, a dead runner left a run without a limit, the answer had no safe channel, the conformance suite would have failed, and "one per checkout" was a change of the request that was not asked. The design was replaced by the one above. The second pass closed them and found four major and five minor points on the new one, all written in: whose lock it is and the second look (R-2, R-3), separate fields (R-3), the surviving `cargo` (R-8), when a stop is seen (R-9, R-10), one path for both actions (R-13), what an untrusted client reads and the refusal over HTTP (contract). **Verdict: P-0 go; P-1 and P-2 go with these corrections.** The corrections themselves were not read a third time.

Not checked by anyone: launchd's behaviour with the runner's group, a binary signed again in place while a runner uses it, the limit when the Mac sleeps, the conformance suite by execution.

## 8. Amendments for the pilot's three reservations (2026-12-22)

The pilot's answers, relayed by the orchestrator: P-0 go, its row signed; P-1 go on the architecture, with three reservations before its contract is signed; P-2 yes, with Touch ID; D-4 yes as a comparison, no coverage removed without proof that the guarantees are equal; D-5 one at a time per store. The amendments below were written after the review of section 7.

**Paused on 2026-12-22, and not to build as written.** The pilot's new order puts a faster Verify first (section 9). An independent review (Opus, tiny crates and reading) also found, and nothing below is corrected yet:

- **C-3 is refused.** Its trigger misses a directory replaced by another one (`mv`): false PASS reproduced. It also fires after ordinary edits (`touch`, `sed -i`, an editor that saves by renaming), so its cost is not rare. Cleaning always would close it, but breaks another test run in progress in the same folder (reproduced) and its cost is not measured. **The defect itself stands**, and needs another answer.
- **C-1, C-2:** keep today's scope for untracked files, else a note written anywhere loses a run; do not hash at each `law.status`; take the dates before the contents at the start and last at the end.
- **A:** `settle` must empty the run lock's text while it cleans, else a dead run reads `running`; one attempt per run, because a stray process can keep the file held after the group is gone, and the group's number may then be someone else's; read the record after taking the lock.
- **B:** the runner's own entry point needs the executor's one-time ticket, else a session starts it directly; after a page reload a touch **is** asked, since the secret is lost; `law.run.show` refused to a session and open to an unproven caller is an exception to the rule, to be written as one.

### A. A `cargo` that outlives its runner

**The service cleans up by itself, at its start and every 10 s.** The loop that already calls `agents.reconcile` (`serve/refresh.rs`: once at start, then every `P_SESSION_SECS`) gets a second step, `settle`: the last run has no outcome, nobody holds the run lock, and the output file of its `cargo` is still locked: stop that group, with the executor's `stop_group`, which signals only while the file is held. It holds the run lock meanwhile, so that a start waits for it instead of crossing it. It writes nothing: the run already reads `cut`.

- An orphan then lives about 15 s instead of "until the next Verify". If the service died too, launchd starts it again and the start does it. A service that was started by hand and stays stopped is the case left.
- Not inside `agents.reconcile`: that would make the agents module depend on the laws. Only the loop knows both.
- Not launchd: one job per run would stop the group for us, but adds a second way to start and find processes, and works on macOS only.
- Limit: a process that leaves `cargo`'s group is not reached, here or by a cancel.

Cost: S, about 30 lines and two tests (runner killed, service alive; both killed, service started again).

### B. No right gained by dropping an identity

**`law.run.start` becomes `pilot_only`.** This is form 1 of `docs/decisions/unproven-caller.md` (ST-224, agreed with that stream): the check exists, and no caller has to be recognised. MCP, the command line, a session and a page without the window are all refused the same way.

`law.run.show` stays a read. It gives a state and no right; the text of a failure, which can hold test output, is given to the pilot with the window open only.

Limit, to decide apart: `anvil law verify` in a terminal stays open to a session that drops its identity, as today.

**Signed by the pilot on 2026-12-22, "checked on the server side".** Test asked with it, on a real throwaway server: a start without the presence secret is refused and starts nothing (no process, no record, no file), with the page's own headers forged too, on both routes (`/api/law.run.start`, `/api/pilot/law.run.start`).

Cost: less code than before (the caller table loses its exceptions), one line in `crates/cli/tests/pilot_only/ST-238.txt`.

### C. A verdict on the files really verified

Three different defects. The third was **tried on a throwaway crate and exists today**, on a clean tree too:

| | Defect today | Amendment |
|---|---|---|
| C-1 | On uncommitted changes, the record says "dirty" and not which contents | The record carries `files`: one hash over the names and contents of every file git tracks or would track |
| C-2 | An edit during the run is missed if the tree was already dirty, or if the file is put back before the end | At the end, names, contents and change times (`ctime`, which a program cannot set) must be those of the start; else `revision_moved`, nothing recorded |
| C-3 | Cargo compares dates. A file replaced by another one with an older date (`cp -p`, `rsync`, an archive) is not rebuilt: **the test of the old code passes and is recorded for the new code** | When a file has changed since the last such cleaning and its date does not say so (`ctime` later than `mtime`), the workspace's crates are cleaned before the run |

- The hash of this repository takes 0.6 s (2 974 files, 63 MiB; one measure). No git filter runs: the files are read directly.
- Refuted by the review: "C-3 costs nothing in a normal checkout".
- It applies to `verify` itself, so to the command line and sessions too. It does not depend on the background run.
- **Not covered**, and said in the contract: files git ignores, the compiler and the environment, dependencies outside the repository, a build folder another checkout also builds in (ST-229). This guards against accidents, not against a program that wants to deceive.
- **Refused for now:** verifying a private copy of the files. It is stronger (the pilot could edit during a run), but needs a second build folder, about 10 GB, and a first build from zero. To take up again if editing during a run becomes a need.

Cost: M-, about 80 lines in `wiring/law.rs` and `crates/ctdd`, full cycle. **Recommended as its own delivery, before P-1,** because C-3 can give a false PASS today.

**Option C-4**, a separate yes or no: with `files`, a verdict obtained before a commit can stay valid after it, since the contents are the same. `stale` would then compare contents instead of `head` and `dirty`. It changes signed rows of ST-209. Recommended: yes, after C-1 to C-3.

## 9. A fast Verify first: only the tests the laws name (D-4)

Condition set by the pilot: no reduction of coverage without a demonstration that the guarantees are equivalent.

### What the other tests bring to a verdict today

`law.verify` runs every test of `anvil` and `anvil-agents` (about 3 000); the laws name 50. Read in `verify`, `align`, `outcomes` (`wiring/law.rs`) and `verdicts` (`crates/ctdd/src/verdict.rs`).

| What another test can do | Counts today? | With the named tests only |
|---|---|---|
| Fail | No. `verdicts` looks at the rule's own tests only, and the exit status of `cargo test` is not read | Same verdict. Lost: nothing recorded, but a reader who took Verify for "the whole suite passes" was already wrong; the page says so |
| Not compile | Yes: no test runs, `law_test_run_failed` | Same: every test of the crate is still built |
| Record a case or an example for a rule | Yes: any test's traces count | No longer counted. This can only lower a count, so only turn a PASS into VACUOUS. **None does today:** in the 7 files involved, every test that records is named (by reading; to confirm by running) |
| Have a name close to a named test in a `#[path]` module | Yes: `align` gives a result to a check only if one test can be meant. 7 of the 50 are in that case | Kept: the full list of names is asked first (`--list`), and `align` works on it, as today |
| Disturb a named test (shared state, load) or abort its process | Yes, by accident | No longer. A PASS stops meaning "also passes amid the 3 000 others" |

| A named test that is | Today | With the named tests only |
|---|---|---|
| Missing or renamed | `MISSING` | Same: it is not in the list |
| Ignored | `MISSING`, "did not run" | Same: `--exact` still reports it `ignored` (tried) |
| In two programs under one name | One failure is enough for `FAIL` | Same: the filter runs it in both |
| The only ones of a crate, all missing | `law_test_run_failed` or `MISSING` | `MISSING`. The command is **not** started: `--exact` without a name runs everything (tried) |

**So the verdict of a rule is the same function of the same inputs, but for two things:** traces of tests that no law names, which can only make it stricter, and interference between tests.

### Design

For each crate: `cargo test … -- --list` (builds everything, gives the real names), then `align` on that list, then `cargo test … -- --exact <names>`. About 40 lines in `wiring/law.rs`. The recorded `commands` hold the exact command.

### To measure before the contract row is signed

- The 7 tests of the `anvil` library, never measured alone.
- The 50 by this design against a full run, on the same tree: same `kind`, `cases` and `examples_unread` for the 14 rules, and the same set of distinct trace lines.
- The duration, build included, cold and warm: it decides what of P-1 is still worth building.
