# Devil's advocate review: ST-11, Recalculate overnight, tool closed

Applied by the cycle itself, adversarially, with the `devil-advocate` skill's axes (completeness, coherence, edge cases, error cases, security, cost) and the ST-13 format (the skill returns instructions only). Inputs: `01_story.md`, `02_specs.md`, `03_archi.md`, `04_plan.md` v1, the v3 sheet and SPEC-US-13, and the code read for this pass (`crates/plan/src/{lib,dayarb,dayplan,question,agenda}.rs`, `crates/cli/src/{main,call,signals,clock,store,modules}.rs`, `serve/agent.rs`, `serve/mod.rs`, `serve/refresh.rs`, `man launchd.plist`). Not an independent read: a second pass is advisable before the PR 1 code starts if Quentin changes A-1 or A-3.

## Iteration 1

### Verdict
PASSES WITH RESERVATIONS. The shape holds (the job is `apply` minus the moves, stateless, reusing the ST-13 derivation and the ST-35 helper). One finding was blocking against the story's own promise (one calendar read), fixed in v2; the rest are fixed or accepted below.

### Findings

#### [BLOCKING] F-1: the flow read the calendar twice
- **Axis**: Coherence. **Source**: `03_archi.md` flow of `plan.recompute` (v1): `capacities(T, 1)` for the closed test, then `propose`, which calls `capacities(H)` again (`dayarb.rs` `propose`).
- **Description**: two reads per fire contradict "read the calendar once" (story point 2) and double the exposure to a transient failure (the first could succeed and the second fail: a closed-day verdict on one source and questions on another).
- **Resolution (v2)**: the closed test reads `caps[0].closed` of the capacities `propose` already holds; specs RG-ST11-1 and the flow say so. A test counts the reads of the `SimAgenda` (case 1: one read) (T-2).

#### [MAJOR] F-2: case 12 would not test the rule
- **Axis**: Edge cases. **Source**: `02_specs.md` case 12 (v1), `capacities` fallback (`day::bare_days`).
- **Description**: with a failing agenda the fallback is the setting (360 min, weekend closed). An urgent item that fits the setting yields no question either way, so "no question created" would pass with the `may_create` guard deleted.
- **Resolution (v2)**: case 12 fixes the input: an urgent item longer than the setting capacity (a question even on the fallback). Wrong case "create questions on a port failure" in the plan now fails on it.

#### [MAJOR] F-3: the job can fire in a dark wake, without network
- **Axis**: Error cases. **Source**: `man launchd.plist` (a missed interval fires at wake); A-2.
- **Description**: at 06:30 the Mac may wake for maintenance with no network: the calendar read fails `agenda_unreachable`, nothing is stored, and no other fire happens before the next login or day. The morning then lacks the stored questions.
- **Impact**: bounded: the proposal at open is computed live and still shows the questions (ST-13), and the signal says the night failed. Only the questions waiting open on the Day screen at wake-up are lost for that day, and only once a calendar is connected (today `none` never fails).
- **Resolution**: accepted, in Known consequences with the manual retry (`arbitre plan recompute`) and A-2 option (b) (hourly `StartInterval`) as the upgrade, to decide on evidence once a calendar is connected. Added to A-2 text.

#### [MAJOR] F-4: a failed calendar night leaves yesterday's questions open on a new day
- **Axis**: Coherence. **Source**: RG-ST11-4, ST-13 `may_retire`.
- **Description**: on a port failure nothing is retired, so a question keyed on yesterday stays open all morning until a successful fire or an `apply`. A question whose item was done meanwhile stays visible.
- **Resolution**: accepted. Retiring on a failed read would rest on the fallback capacity (the reason of A-3); ST-13 made the same choice. The question is answerable but `question_stale` refuses an option whose date passed (ST-13 staleness test), so no wrong effect. Listed in Known consequences.

#### [MAJOR] F-5: the job runs a binary path that may disappear
- **Axis**: Error cases. **Source**: `serve/mod.rs` `install` (`current_exe().canonicalize()`), RG-ST11-7.
- **Description**: install records the binary of the moment. A rebuilt or removed binary means launchd fails to start the job; nothing is logged by the tool (it did not run), only launchd's own record. Same property as the ST-35 agent, but the serve agent has `KeepAlive` and is noticed; a daily job that cannot start is silent.
- **Resolution**: accepted with a mitigation: the documentation says to rerun `background-task install` after moving or reinstalling the binary (as for `serve`), and the decision record lists it. A check that the plist's binary exists at `background-task` run time is impossible (the process is not running); a check in `install` that the binary is a file is already given by `canonicalize`.

#### [MAJOR] F-6: credentials from launchd are S8's question, not tested here
- **Axis**: Completeness. **Source**: v3 completion criterion, plan v4.2 ("depends on S8"), S8 sheet ("keychain readable from launchd and systemd without a session").
- **Description**: ST-11 proves the failure path through the port, but not that a launchd job (no GUI session in some cases) can read the stored token.
- **Resolution**: out of scope by the pilot's framing (no keychain code here). The ST-10 story must carry a test "job context reads the credential" (launchd `kickstart`, as T-8 does for the job); noted in the decision record and the PR body so ST-10 inherits it. `modules::all()` is the single point where the agenda is built, so ST-10 changes one place.

#### [MINOR] F-7: two fires at once (login and calendar) may fail one task
- **Axis**: Edge cases. **Source**: `item.rs` `create` refuses a taken id; architecture decision 10.
- **Description**: two concurrent recomputes can both see `new` and both `Create`; the second apply is refused whole.
- **Resolution**: accepted (decision 10): the failing run deposits a signal naming `item id is taken`, the first run's result stands, the next fire is a no-op. Cost of a lock exceeds the gain. A test is not written (not reproducible without threads); the plan lists the risk.

#### [MINOR] F-8: signal dedupe reads every signal of the device
- **Axis**: Cost. **Source**: `signals::try_show_and_mark` reads `store.records("arbitre","signal")`.
- **Description**: `deposit_once` is linear in the number of signals.
- **Resolution**: accepted; at a signal a day it is negligible; `ponytail:` comment names the ceiling (an index by source if signals grow).

#### [MINOR] F-9: closed Friday question over the weekend
- **Axis**: Edge cases. **Source**: A-4.
- **Description**: on a closed day nothing is retired, so a Friday question stays until Monday. Harmless (stale check), already listed.
- **Resolution**: accepted; in Known consequences.

#### [MINOR] F-10: the job is open to any caller as an action
- **Axis**: Security. **Source**: RG-ST11-1.
- **Description**: `plan.recompute` is a catalogue action: an agent session can run it. It only creates and retires derived questions (what `plan.arbitrate.apply` does for any caller) and writes no day and no answer.
- **Resolution**: accepted; stated in the specs. No new authorization path.

#### [MINOR] F-11: `--at` is configuration for a value that may never change
- **Axis**: Cost (YAGNI). **Source**: RG-ST11-7, A-2.
- **Description**: RENVOI-7 asks for an hour; a flag with two parse cases is small, but the hour could be a constant.
- **Resolution**: kept: the pilot's wake time varies and an edit of the constant means a rebuild; the cost is one argument and cases 33 and 34. Dropped if Quentin says so (A-2).

### Checked and found sound
- Idempotence needs no stored state: `derive` never creates an existing id (all statuses), `first_sight` writes ranks once; the second run's `ops` are empty and `write` returns without applying (`lib.rs` `write`).
- Retirement of a past day follows from the dated key: `retire` = open plan questions not derived.
- The job does not consume signals: it never calls `show_and_mark` (the reason `test.signal` is special-cased in `execute`).
- The serve plist test is untouched (case 38); `load` is extracted without changing the order bootout, write, bootstrap (the ST-35 order is write, then bootout, then bootstrap: kept as is).
- Frozen contract: no change; the action is add-only.

## Iteration 2
Not run: no iteration-1 finding changed a rule beyond F-1 and F-2 (spec text and case input). A second, independent pass is advisable if A-1 or A-3 changes.

Changes applied in v2: `02_specs.md` (RG-ST11-1 order of the closed test, case 12 input, output `skipped` values), `03_archi.md` (flow with one read, `Author::System`), `04_plan.md` (v2: read-count test in T-2, Known consequences), `arbitrations.md` (A-2 note on dark wake).

## Independent read (second pass, 2026-12-07)

Sources: all ST-11 documents, `.ctdd/spikes/S8.md`, ST-12/13 arbitrations, `crates/plan/src/{dayarb,question,dayplan,agenda}.rs`, `crates/cli/src/{signals,clock,store,modules}.rs`, `serve/agent.rs`, `serve/refresh.rs`, `wiring/agents.rs` (`gestures`), UI `store.tsx`, `screens/{Day,Needs}.tsx`, `day.ts`. Verdict: PASSES WITH RESERVATIONS; two blocking items fixed in the documents, one choice for Quentin (A-8).

### Blocking
- **B-1 "Needs you" is the wrong screen.** `Needs` lists `agents.gesture.list` (rows with a `gesture` record); plan questions have none (`pending_decision` items of creator `plan`). They show on the Day screen (`openQuestions`: state `open`; `new` ones only as "will be asked when you apply"). Story, specs and A-1 promised a screen that never shows them. Fixed: wording everywhere; value restated (answerable without Apply).
- **B-2 a hung run kills the job silently.** S8 Q1/Q2: a blocked keychain read leaves the process alive, no exit code; launchd starts no second instance of a running job, so every later fire is skipped with no signal. ST-11 had no deadline (S8 asks for one). Fixed: watchdog (`DEADLINE`, signal, exit 1), AC-3.4, RG-ST11-5, decision 11, case 40, A-9.

### Major
- **M-1 "never silent" is not met on screen** (check 1). Verified: no `signal` in `serve` or `ui/src`; `agenda` shows on Day and Week only. Smallest honest fix chosen: restate the promise as "never silently wrong" (the live proposal and the "N questions will be asked when you apply" line already tell the truth), signal stays CLI-side, and a signal read action plus one Day line is a separate story once ST-10 makes a failure possible (source `none` cannot fail). Recommendation recorded in A-5. Not chosen: carrying the failure in `plan.arbitrate` output (the `plan` module would read `arbitre` signal records: a cross-module read, against `CADRAGE.md`).
- **M-2 value** (check 2). Live proposal plus no applied move leaves one effect: questions open without Apply. `serve` already runs a loop (refresh, 30 s), and the interface could call the idempotent `plan.recompute` at open for free; with source `none` nothing needs the night. Options and recommendation in A-8 (default: PR 1 now, PR 2 and 3 gated on ST-10).
- **M-3 S8 consistency** (check 3). Added: runs from login only, no "waiting for login" state exists to show; the `RunAtLoad` run at login can precede the network and fail `agenda_unreachable` (a likely morning-after-reboot signal); a dark wake does the same. Accepted with the hourly `StartInterval` upgrade (A-2 b), now more likely to be needed; the signal message names the manual retry.
- **M-4 AC-1.4 and case 9 contradicted `first_sight`.** `propose` calls `first_sight` (which may write ranks) before the closed-day test, so "writes nothing" fails on an unranked store. Fixed: the AC and case say no question, no retirement, no planned day.
- **M-5 case 16 could pass or fail on the weekday.** D+3 on a weekend skips (nothing retired). Fixed: D Monday 2026-01-12, D+3 Thursday.

### Minor
- m-1 Calendar signal on a closed day (weekend, failed read) would be noise: none now (RG-ST11-6, case 41).
- m-2 AC-1.1 said "every question `plan.arbitrate` would show"; answered or retired ones are `closed` and stay so: now "shown as `new`". Case 17 states the same (`new` or `open`).
- m-3 `T` must be `Day.today`, not a second `today(clock)` (midnight): stated in RG-ST11-1.
- m-4 Output `skipped: none` collides with `agenda: none`: left; name the absent value `""` at implementation if the property schema allows.
- m-5 Binary tests (cases 27-29) need a weekday via `ARBITRE_TEST_NOW` (exists under `test-actions`); implementer's note.

### Checked and sound
- Idempotence and "never recreate" (check 4): `derive` states `new`/`open`/`closed` by any stored status, retire is open plan questions not derived and gated by `may_retire`; the dated id `plan-q-<kind>-<T>-<item>` gives the retirement of past days. The claim holds, except the closed-day and port-failure cases the specs already keep out.
- Cases 2, 4-8, 12-15, 18, 19 have expected values consistent with `derive` and `capacities`; case 18 is the ST-13 case 42 pattern. Cases 21-23 live in T-3 (fake tasks), cases 20, 24-30 in T-5 through the binary; every task lists a test and a wrong case that fails it.
