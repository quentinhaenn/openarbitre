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
- **Impact**: bounded: the proposal at open is computed live and still shows the questions (ST-13), and the signal says the night failed. Only the "waiting in Needs you at wake-up" is lost for that day, and only once a calendar is connected (today `none` never fails).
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
