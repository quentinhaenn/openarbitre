# ST-216 devil's advocate on the plan (phase 5)

Independent read of `04_plan.md` against `01_story.md`, `02_specs.md`, `03_archi.md`, `zones.toml`, `state.json`, the framing (`cycle/03-requirements.md`, `04-architecture.md` section 6, `05-breakdown.md` S-A2, AR-A4..A6, `cross-review-abc.md` XR-13, `execution.md` section 2), and the S-A1 code in the `st-208` worktree (`ff4325fa`): `agents_session.rs` (`launch_of`, `reserve`, `stop_live`, `session_stop`), `agents_chantier.rs` (`launch_gate`, `session_fence`, `decide_write`), `agents_wake.rs` (`reserve_resume`), `chantier.rs` (`PilotEvent::Resume`), `lease.rs`, `session.rs` (`state_now`), `core/principal.rs`, `serve/refresh.rs`.

PD-1..PD-8, D-2 and D-3 are not attacked as choices; each objection says whether the plan honours them. Zones (`zones.toml`): checked against `scripts/full-paths.toml` and the CONTRIBUTING rule "uncovered gets Full"; no Full path is lowered, no glob touches a source file, `refusal.rs` Std and `docs/**` Gen match ST-208. No objection.

## Verdict

**Go with amendments.** DA-1 and DA-2 are blocking: one promise of the plan (`declare-ended` then "the next reconcile launches") cannot hold with the stored-refusal rules the specs fix, and one red test (scenario 13 in T-9) cannot turn green in its own task. Fix both in the specs and `04_plan.md` before the skeleton. DA-3..DA-12 are fixed in the plan before the skeleton of the task they name. Minors during the work.

## Objections

**DA-1 (blocking) `declare-ended` cannot make the next system tick launch: the stored `session_lost` refusal stays valid, and the plan's F-3 test cannot pass.**
- Evidence: RG-216-16 says a launch refused `session_lost` is terminal and "stored by a driver". RG-216-6 makes a stored refusal valid while `_attempt == current attempt` and no record holds the current attempt (`valid_for`, plan T-4). RG-216-19 and F-3 then say that for a `Lost` record of an **older** attempt, `declare-ended` returns `reconcile: "due"` and "the next reconcile launches the owed attempt itself", and says the stored `session_lost` "needs no cleanup: the holder state decides". But a `Lost` record of attempt 3 never held attempt 5, so after it is ended the stored refusal (attempt 5, terminal) is still valid. RG-216-7 row (h) gives a terminal refusal under `System` no action, and the serve tick is `System` (A-6). The tick never launches. Plan T-12 test `older_attempt_lost_declared_ended_reconcile_due_and_next_reconcile_launches` would only pass if the first refusal was never stored (a hand launch), which is not the scenario RG-216-16 describes (row (j): MarkLost then Launch refused `session_lost`, stored).
- Effect: the output `reconcile: "due"` is false, and the pilot waits for a tick that never launches, in exactly the S4 recovery flow.
- Fix (pick one, state it in RG-216-6 or RG-216-19 and add the test with the store in the "stored first" state): (a) `declare-ended` upserts the clearing of `launch_refused_*` when `launch_refused_id == session_lost` (one write, under the lock, no `rev`); or (b) make `valid_for` false for id `session_lost` once no non-released record of the item is `Lost` (derived, no write, keeps RG-216-6's "no cleanup" property); or (c) `session_lost` is class `Transient` with no `not_before`. Recommend (b). Test: reconcile as `System` with the owed launch refused `session_lost` and stored; `declare-ended`; the next `System` reconcile launches once.

**DA-2 (blocking) T-9's scenario 13 test needs `agents.reconcile`, which only exists in T-10.**
- Evidence: `04_plan.md` T-9 red test `escalation_exhausted_resume_extend_cap_new_attempt_launch_refused_null` ends with "next reconcile launches with the raised cap and the note"; T-9 "needs T-3, T-6" and precedes T-10 (Order paragraph). `agents.reconcile`, the facts gatherer and the `Launch` executor are T-10's files. A fresh coder cannot make this test green in T-9 without writing T-10, and the rule is that it never touches a test. The same applies to T-9 `session_dying_leaves_phase_and_history_equal...` only if it calls reconcile (it uses the poll, fine), and to T-8's "a reconcile at at+9_999 skips" (stated in RG-216-10 but listed under T-10: fine).
- Fix: split the test. T-9 keeps "resume with `extend_cap` accepted, attempt is `rev`, old record fenced, `launch_refused` is null" (no reconcile). T-10 gets `scenario_13_next_reconcile_launches_with_raised_cap_and_the_note`. State in each task which half it owns.

**DA-3 (major) T-3 breaks the build until T-9 and does not list the file it breaks.**
- Evidence: T-3 changes `PilotEvent::Resume { note, cites, idle }` (`chantier.rs:864-868`) to carry `held: Held`; the only constructor is `decide_write` at `agents_chantier.rs:1926`, which is T-9's file ("`decide_write` builds `held`"). T-3's file list has no `agents_chantier.rs`. Its brief also says "`decide_in` keeps its `idle: bool`", so it is unclear what `apply` passes. `anvil-cli` does not compile between T-3 and T-9, and every task T-4..T-8 runs `nextest -p anvil-cli`.
- Fix: T-3 also edits `decide_write` minimally (compute `held` from the work item's non-released records with `Rec::lifecycle`, which means T-6's `Rec` fields; so either move the `Held` wiring to T-9 and keep `idle` in the variant plus an add-only `lost: Option<String>` until T-9, or reorder T-6 before T-3). State the choice; "compiles at every task boundary" becomes a stated rule of the plan.

**DA-4 (major) The central crash window of RA-S3 has no test: the launcher dies after the tool returned `Ok(ref)` and before `started` writes it.**
- Evidence: the window is real in the S-A1 code: `launch_of` calls `self.launcher.launch(&spec)` (`agents_session.rs` just before `self.started(..)`), so a SIGKILL in between leaves a `Reserved` record, a free lease, and a **running** session. T-6/T-10 only inject `CrashBeforeLaunch` ("fires inside `launch`, after the record exists", i.e. before the tool starts) and `LaunchErrStarted` (the tool answered with no reference). Scenario 18 and the R3 demo step 2 ("kill the launcher mid-launch and kill the real session") are exactly this window. Nothing asserts: record `Reserved` -> reconcile marks `lost` (`launcher_died`) -> next reconcile finds `an-<id>` by name -> `Running`, one session, `sim.launched().len() == 1`, and the owed launch is not driven a second time in between (the `Lost` record holds the attempt, so `owed` is `None`).
- Fix: add a `CrashAfterLaunch` fault (or a `cfg(test)` seam `launched` between `launch` and `started`) written by the story session in T-5's test support, and the wiring test in T-10 (`crash_after_tool_ok_before_reference_is_adopted_by_name_one_session`) with a wrong case: drop the adoption rule and the second session appears on the third reconcile.

**DA-5 (major) D-2 "at most one `Launch` per run" lets a no-op or refused item starve every other owed item.**
- Evidence: RG-216-8/F-13: "the executor performs at most one `Launch` per run", items sorted by key (RG-216-7). A `Launch` whose result is `launch_exists`/`phase_changed` (a no-op, "appears nowhere") or a refusal consumes the slot. Concretely: a pre-S-A1 live record makes `launch_gate` answer `launch_exists` ("predates the attempt count", `agents_chantier.rs`, RG-208-48) every tick for the item sorted first, forever; and a pilot caller retrying terminal refusals (SD-4, PD-7) re-launches the first terminal item in key order on every call, so the second is never retried. The test `only_one_launch_per_run` asserts the limit, not progress.
- Fix: the slot is consumed only by a launch that reached `launcher.launch` (a started or `Unconfirmed` session); a refusal or no-op moves to the next owed item, bounded by the item count. Add `a_refused_first_item_does_not_block_the_second`, `launch_exists_first_item_does_not_block_the_second`, and a pilot variant with two terminal items.

**DA-6 (major) Unbounded transient retries, made worse by F-1.**
- Evidence: RG-216-5 (as amended by F-1) makes the tool's own refusal (`launch_refused`, **every non-zero exit**) transient; RG-216-6 caps the delay at 300 000 ms and `tries` grows without bound ("64: no overflow"). A permanently failing tool (expired login, bad flag after an upgrade, full disk giving `copy_failed`) is spawned every 5 minutes forever by the system, silently, with a pilot-visible field but no condition that asks for a decision. RA-E3 asks for backoff, not for infinity.
- Fix: a closed ceiling (for example `MAX_TRIES = 10`, about 40 minutes) after which the planner treats the stored transient refusal as terminal for `System` (the pilot's reconcile still retries). One pure row, one wiring test (`transient_after_ten_tries_waits_for_the_pilot`, boundary 9 and 10). The number goes to the pilot as a recommendation like PD-1.

**DA-7 (major) RA-E2 ("drive twice concurrently -> one session") is tested sequentially, and the stated reason is wrong.**
- Evidence: RG-216-9 F-7 and T-10 `two_agents_on_one_data_dir_give_one_session (F-7, no thread)`: "`Agents` is not `Sync`". Each thread can build its **own** `Agents` on the shared data directory (the plan itself says a sibling `Agents` opens its own handle, assumption 4); `Sync` is irrelevant. A sequential second driver sees `launch_exists` whether or not the launch lock and the `(item, attempt)` key exist, so the test passes with the lock removed. It cannot fail when the code is wrong.
- Fix: a barrier seam inside `reserve` (after `launch_gate`, before the record write, `cfg(test)`) that blocks driver A while driver B (own thread, own `Agents`) runs to the same point; the result must be one record. Wrong case: remove `lock(data)` from `reserve`; the test goes red.

**DA-8 (major) An adopted record with no tool reference has no exit.**
- Evidence: RG-216-1 row 5 (`adopted`, no `tool_ref` is `Running`); RG-216-15 adoption by acting. `session_stop` refuses a record without a reference (`let tool_ref = rec.tool_ref.clone().ok_or_else(not_live)?`, `agents_session.rs`), `declare-lost` needs an unavailable observation, `declare-ended` is for `Lost` only, `resume` is refused `session_live`. Only a name lookup can fill the reference. If the name is never listed (tool eviction, a renamed session, the list order), the record counts toward the cap forever and blocks `resume`.
- Fix: let `declare-ended` accept a `Running` record without a reference (it is the same ceiling as the unreadable-list case), or extend `declare-lost` to it; add `adopted_without_reference_never_listed_can_be_declared_ended`. `other_actions` for that row then lists `declare_ended` enabled with the right reason.

**DA-9 (major) T-10 (and T-6) are too large for a closed brief and a Haiku coder.**
- Evidence: T-10 is one L task creating `agents_reconcile.rs`, the facts gatherer, four executors (`MarkLost`, `Adopt`, `Launch`, `Warn`), the lease-guard lifetime, the report, a `decide()` seam, with 17 red tests across lease races, adoption, backoff and scenario 10. T-6 changes three Full files (lease in `reserve`, outcome table, `undo` order, `session_lost` gate, cap, `session_verdict` callers) with 11 tests. The plan's own fallback ("a failed Haiku coder goes to Sonnet") means the first attempt is predictably wasted, and mandatory stop 5 ("a unit over twice its size") is not addressed: the breakdown sizes S-A2 as L with six tasks; the plan has 19 tasks.
- Fix: split T-10 into T-10a (facts, report, `MarkLost`, `Adopt`, lease guards) and T-10b (`Launch` executor, one-per-run, pilot retry, `decided` seam); split T-6 into T-6a (lease in `reserve`, `undo` order, cap) and T-6b (`Unconfirmed` outcome, `lost`, `session_lost` gate). Assign Sonnet to the four L tasks up front. State the size against the breakdown in the plan and tell the pilot at validation (stop 5 informs, it is a count change, not a scope change).

**DA-10 (major) `resume_enabled_equals_decide_dry_run_accepts` compares the guard with itself, and `resume_guard` duplicates the W table.**
- Evidence: T-16 makes `resume_guard` "shared" by `decide_write` and the session row, then tests the row against the dry run of `decide`. If both call the same function the property is a tautology; if `resume_guard` re-states RG-208-13's table (`phase_not_resumable`, `work_item_final`) it is a second implementation of `Chantier::decide_in("resume")`, which is what the cycle's DA-A41 forbids ("computed by a dry run of `step`").
- Fix: the guard calls `Chantier::decide`/`decide_in` for the phase part and only adds the session part (`session_live`, `session_lost`, `no_work_item`). The property test runs the **real** `agents.chantier.decide` option `resume` on a sim store for a bounded table of (phase x records) and compares acceptance, including the refusal id to reason mapping.

**DA-11 (major) The scenario 18 test "the next reconcile launches once" is ambiguous about backoff.**
- Evidence: RG-216-14: `LaunchErrNothing { times: 1 }` -> "the record is gone, the next reconcile launches once". If the first launch was the post-decision driver, it stores `launch_failed` (or `launch_refused`, F-1) transient with `not_before = at + 10_000`; a reconcile at the same pinned clock skips with `backoff`, so the test as worded fails or, if the clock is moved, passes without testing the retry path. If the first launch was a hand launch, nothing is stored and the "owed launch" is not owed by a driver.
- Fix: write both cases (driver at `t`, reconcile at `t + 9_999` skips and `t + 10_000` launches once, `sim.launched().len() == 1`; hand launch, reconcile at `t` launches once).

**DA-12 (major, pilot decision: PD-11 ACCEPTED 2026-12-21, RA-S2 amended) A crash before the tool was called leaves a `lost` record that only the pilot can clear.**
- Evidence: RA-S2 and RG-216-13 mark every `Reserved` record with a free lease `lost`; RG-216-16 makes `lost` block every launch of the item (PD-6) until `declare-ended`. A crash between `reserve` and `launcher.launch` (during `make_copy`, which takes seconds on a real repository, or during `pack_for`) started nothing, yet needs a pilot gesture. Every `serve` restart during a launch (R3) costs one.
- Fix (adopted): write a `launching = 1` fact just before `launcher.launch` (after the copy); a `Reserved` record with a free lease and no `launching` is "nothing started": undo it (delete, key free), never `lost`. It narrows the `lost` window to the tool call itself. Amended: the marker is written before the call and the call happens only if the write succeeds; a marker present means a launch was possible, so `lost` and no second automatic launch; older records read as marker present.

**DA-13 (minor) T-5 leaves a placeholder arm that T-6 fills.**
- Evidence: T-5 "`tool_ref_error`: one arm, mapping filled by T-6". The green coder of T-5 must write some mapping, and T-6's first red test (`Unconfirmed` is `session_lost`) is then red for a reason not stated in T-6. Fix: T-5 maps `Unconfirmed` to the final `session_lost` error id (a const in `refusal.rs`, already in T-3), and T-6 changes only the record.

**DA-14 (minor) F-12 relaunches legacy in-progress items on the first tick, which AR-A4 does not grant.**
- Evidence: AR-A4: the reconciler drives "only the launch a committed entry owes". A pre-S-A1 item whose coder ended without returning (old record, `attempt` absent) is `owed` by RG-216-3's `[None]` row, so the first tick after the deploy starts a coder the pilot never asked for again. "Deploy with no live session" does not say "no in-progress item". Fix: either one more `owed` condition (`history[attempt - 1]` entry exists with an attempt stamp) or the deployment step says "end or `resume` every in-progress item first"; the pilot confirms.

**DA-15 (minor) Two cap sites, one definition claimed.**
- Evidence: T-1 "one definition in effect"; `agents_wake.rs:326` (`reserve_resume`) counts `live_of(r).live()` itself and is not in T-6's file list (only `resume_error` is touched). Equal today by T-1's generated test, but a future change to `counts_toward_cap` skips it. Fix: route `reserve_resume` through `Rec::lifecycle().counts_toward_cap()` in T-6 and add the cap row to `agents_recovery_resume.rs`.

**DA-16 (minor) T-18's live scenario has no assertions, and step 2 kills a stand-in.**
- Evidence: "the ignored scenario itself cannot be red in CI, its check is the evidence block". A coder can write a test that prints JSON and passes. Step 2 SIGKILLs "a test child holding the lease", not a real launcher mid-launch, so R3's verdict ("the state machine matches real agent work") rests on a fake for the one window that matters (DA-4).
- Fix: list the asserts per step in the brief (lifecycle word, `adopted`, `attempt`, `fenced`, error ids), and run step 2 with the real CLI `anvil agents session launch` process killed while `claude` starts (the evidence block says which).

**DA-17 (minor) Vacuous or closure-only tests.**
- T-4 property `s_events_leave_chantier_unchanged`: `Chantier` has no function taking a session fact (RG-216-20 itself says so), so it holds for any code. The wiring byte-equal check exists for `declare-ended` (T-12) and `reconcile` (T-10) only; add `history_and_rev_equal` to the adopt, `MarkLost`, `StopFenced` and `declare-lost` tests.
- T-13 `start_run_called_once_before_the_first_wake` runs on closures, not on the real thread order of `refresh.rs`; state that the real order is covered by the live test, or extract the sequencing into one function and test that.

**DA-18 (minor) `launch_exists` from a no-op driver is invisible forever.**
- Evidence: RG-216-5/RG-216-9: `launch_exists` "appears nowhere". The RG-208-48 refusal (a live pre-attempt record) is a `launch_exists` that never clears, an owed item stuck with no `launch_refused` and no report line. Fix: report it under `skipped` with `why: "blocked_by_session"` (read-only) or store it; one test.

**DA-19 (minor, question) A `declare-lost` is silently undone by adoption.**
- RG-216-15 adopts every `Lost` record found by name, including `lost_why = declared`. The pilot declared it lost because it could not see it; when the tool comes back the record is `Running` again with the pilot's gesture cleared. That may be intended; if so state it in the contract and show `lost_why` in the row. Else adopt only `launcher_died` and `no_reference`.

**DA-20 (minor) Stream C's allowed actions are not all in `other_actions`.**
- `04-architecture.md` section 6 lists "open transcript" for a working session and "stop a session to free the cap" for a transient refusal. The closed five-entry set has `stop` but no transcript entry. Say in RG-216-25 that the transcript is C's own link (no action) so C does not wait for it. The Q1 mapping to C's words is otherwise complete and the three open questions are answered: Q1 (fields and `other_actions`: RG-216-24, 25), Q2 (stream A, T-18), Q3 (`pr` integer or null: RG-216-26, T-17).

**DA-21 (minor) A session returned `Ok(ref)` but not yet listed turns `Ended(NotFound)` for good.**
- `state_now` returns a stored `Stopped | NotFound` unchanged forever (`session.rs:75-77`). `LaunchOkListedLate` is tested only right after the launch (`launch_ok_listed_late_is_running_at_once`). A poll between the `Ok` and the listing stores `NotFound`, the session runs unseen, its copy is recoverable at release, and the cap forgets it. Pre-existing, but this story is about sessions that cannot vanish. Add a test: poll once with the name absent right after `Ok(ref)`; decide (grace for a session younger than `D_OBSERVE`, or state the ceiling).

## What holds

Fence vs adoption order (adopt before `session_fence`, M-3 re-read under the lock) is consistent across RG-216-15, T-11 and S-A1's `submit_by`. Lock order (data lock, then a try-only lease) has no deadlock. `lease::take` opens its own descriptor, so same-process `Busy` is real (`lease.rs:38-58`). Zones have no lowering error. Requirements RA-E1..E3, R1..R3 (R1's `law.save` and delivery parts are explicitly deferred), S1..S3, S5, W4, W6 and INV-A1, A5, A8 each map to a named test; scenarios 1, 2, 3, 8, 10, 11, 12, 13, 18 are covered apart from the gaps above (13 in DA-2, 18 in DA-4 and DA-11, 12 in DA-6).

## Resolution

Verdicts after folding (phase 5 closed; the plan awaits wave validation). A = accepted, M = accepted-modified, PD = left to the pilot with a recommendation. Nothing was rejected: each objection was checked against `02_specs.md`, `04_plan.md` and the S-A1 code it cites before folding.

| Id | Verdict | Where folded (and the modification, if any) |
|---|---|---|
| DA-1 | A (option b) | specs RG-216-6 (`valid_for(.., any_lost)`), RG-216-19; plan T-4, T-8, T-12 (test built "stored first"); archi 13 |
| DA-2 | A | plan T-9 keeps the no-reconcile half, T-10b owns `scenario_13_next_reconcile_launches...` |
| DA-3 | A | plan rule "compiles at every task boundary"; T-3 is additive (pure), `PilotEvent::Resume { held }` moves to T-9 with `decide_write`; archi 13 |
| DA-4 | A | `Fault::CrashAfterLaunch` and `launched` seam (T-5, T-6a); test in T-10a; specs RG-216-14; archi 13 |
| DA-5 | M: the slot is consumed only by a launch that reached the tool (started or `Unconfirmed`); no round-robin cursor (a system caller plans nothing for items in backoff or terminal, so key order does not starve) | specs RG-216-8; plan T-10b; PD-9 |
| DA-6 | A | `MAX_TRIES = 10`: specs RG-216-6, 7 (row k); plan T-4, T-10b; PD-10 |
| DA-7 | A | specs RG-216-9; barrier seam in `reserve` (T-6a), two-thread test in T-10b with its wrong case; the sequential test stays as a smoke test |
| DA-8 | A | specs RG-216-19 (`declare-ended` accepts a ref-less adopted `Running` record not listed); plan T-12 |
| DA-9 | A | T-6 split into T-6a and T-6b, T-10 into T-10a and T-10b; L tasks (T-4, T-10a, T-10b, T-15) to Sonnet; stop 5 count note (6 breakdown tasks, 21 here) |
| DA-10 | A | specs RG-216-25; plan T-16 (`resume_guard` over `decide_in`, property on the real `decide`) |
| DA-11 | A | specs RG-216-14; plan T-10b (two tests: driver with backoff, hand launch) |
| DA-12 | A (PD-11 accepted, RA-S2 amended) | specs RG-216-7, 13, 14 table; plan T-6a, T-10a, T-14 contract row; archi launch path and crash table |
| DA-13 | A | plan T-5 maps `Unconfirmed` to the final `session_lost` id; T-6b changes only the record |
| DA-14 | M: deployment step, no new `owed` condition | PD-12; plan T-14 contract text; specs RG-216-29 |
| DA-15 | A | plan T-6a (`reserve_resume` through `counts_toward_cap`, cap row in `agents_recovery_resume.rs`) |
| DA-16 | A | plan T-18 (asserts per step, step 2 kills the real CLI launch process) |
| DA-17 | M: the vacuous property `s_events_leave_chantier_unchanged` is dropped; byte-equal `history`/`rev` checks added to T-10a, T-11, T-15; T-13 states the real thread order is covered by the live run | plan T-4, T-10a, T-11, T-13, T-15 |
| DA-18 | A | specs RG-216-8 (`skipped.why: blocked_by_session`, also `tries_exhausted`); plan T-10b |
| DA-19 | M: default is "do not adopt `declared`" as pilot decision PD-13, `lost_why` served in `session.list` | specs RG-216-15, 24; plan T-10a, T-15; PD-13 |
| DA-20 | A | specs RG-216-25 (transcript is C's own link, set stays at five); plan T-16 test |
| DA-21 | M: a grace of `D_LISTING_GRACE_SECS = 60` before `NotFound` is stored, new rule RG-216-30 | specs RG-216-30; plan T-1 (pure), T-6b (poll); contract constant |

Counts: 15 accepted, 5 accepted-modified (DA-5, 14, 17, 19, 21), 0 rejected, 1 pilot decision (DA-12, now decided: PD-11 accepted). New pilot decisions raised by the folding, each with a recommendation in `02_specs.md` "Decisions and open items" and `04_plan.md`: PD-9 (D-2 refined), PD-10 (`MAX_TRIES`), PD-11 (DA-12), PD-12 (deployment step), PD-13 (declared lost not adopted).
