# Functional specifications: ST-216 (S-A2) Recovery: owed launches and sessions cannot vanish

## Traceability

- Source: `01_story.md` (AC-1..AC-18, PD-1..PD-4, Q1..Q3); framing `cycle/03-requirements.md` (RA-E1..E3, RA-R1..R3, RA-S1..S3, RA-S5, RA-W4, RA-W6, INV-A1, A5, A8, scenarios 1, 2, 3, 8, 10, 11, 12, 13, 18) and `cycle/04-architecture.md` §4, §5, §6, which are the normative text: these rules derive from them and add nothing that contradicts them. `cross-review-abc.md` XR-13 (C is on A's session words), `scenarios/S4-interrupted-orchestration.md` (steps 3, 4, 5, S4-V9). `cycle/05-breakdown.md` S-A2, AR-A4, AR-A5, AR-A6.
- Rule ids: `RG-216-n`. Status: DRAFT v1.1 (amended at plan: see "Amendments" at the end). Where the framing makes no decision and a rule needs one, the item is a pilot decision `PD-n` (index in "Decisions and open items") with a recommendation; a rule that depends on one states the recommended reading and names it. Settlements the specs make without asking the pilot are `SD-n` (listed, each reversible in the plan review).
- Assumption "as S-A1 will be": S-A1 (ST-208, PR #505) has merged with the surface read at `5d5644bc` of the `st-208` worktree: `Rec.attempt: Option<u32>`, `Chantier::{rev, attempt}`, `fenced(c, session_attempt, released)`, `session_fence(&Stored, &Rec)` (`agents_chantier.rs`), `launch_gate(.., expected: Option<u32>)` keyed by attempt with `launch_exists` and `phase_changed`, `launch_next` (post-decision driver, treats `launch_exists | phase_changed` as success), `decide_write` computing `idle: bool` from the session records, `submit_by` re-reading the session under the lock (M-3), `refusal.rs` ids `rev_stale`, `session_fenced`, `phase_changed`, `phase_waiting`, `not_pilot_action`, `input_invalid`. Where the S-A1 branch and this text differ, the S-A1 branch wins and the plan states the delta. Unverified items are in "Assumptions about S-A1".
- Existing code read (S-A1 branch unless noted): `crates/agents/src/{session,launcher,lease,machine,resource,refusal,chantier}.rs`, `adapters/claude_code.rs` (`launch` l.376, `list`, `run`), `crates/agents/tests/{mvp_fault_launcher.rs,common/mvp_fault_launcher.rs}` (F-STORE); `crates/cli/src/wiring/agents_session.rs` (`Rec` l.303, `recs_now`, `read_at`/`write_read_at` l.587, `launch_of` l.910, `reserve`, `make_copy`, `undo` l.1241, `started`, `session_list` l.1298, `session_stop`, `stop_live`, `open_before` l.730), `agents_chantier.rs` (`launch_gate` l.2375, `launch_next` l.1746, `list_chantiers` l.2595, `decide_write`), `agents_end.rs` (`ended_state`, `session_verdict` use), `agents_exec.rs` (`recover` l.386), `serve/refresh.rs` (`spawn_sessions`, `recover`).
- Test vocabulary as in the story: "pure" = `crates/agents`, no store; "wiring" = `crates/cli` with `SimStore`, the fault-injecting launcher (F-STORE: `FaultyLauncher` over `SimLauncher`, `Fault::{LaunchErrStarted, LaunchOkListedLate, LaunchErrNothing, CrashBeforeLaunch, ReadUnavailable, ResumeErr, StopErr}`), a pinned clock, scratch Git repositories. Times are milliseconds unless a name says `secs`.

## Glossary

| Term | Definition |
|---|---|
| owed launch | A live work item whose current phase is `in_progress` and for which no session record holds the current attempt (RG-216-3). Derived, never stored. |
| holds | A session record holds `(item, attempt)` when its `chantier` is the item and its `attempt == Some(n)`, whatever its lifecycle (released included). Only a deleted record frees a key (RA-S1, INV-A1). |
| lifecycle | The session word `reserved`, `running`, `ended`, `lost`, `released` (RG-216-1). Derived by one pure function from stored facts. |
| observation | The poll's word for a `running` session (`active`, `waiting_permission`, `inactive`, `unknown`) or `unavailable` (RG-216-17). Never changes W. |
| lease | An advisory `flock` on `<data>/sessions/<session id>.lease`, taken by the launching process before the reserved record is written and released after the tool reference is written (RG-216-13). |
| `lost` | A session that may still run and that Anvil can no longer tie to a tool entry. Counts toward the cap, is not live, is pilot-owned. Never deleted. |
| reconcile | One run of `agents.reconcile`: derive facts, `plan_reconcile`, execute (RG-216-7, 8). |
| transient / terminal | Class of a launch refusal (RG-216-5). |
| pilot caller | `Principal::Pilot` or `LocalCli`. System caller: `Principal::Agent { session: None }` (`Author::System`). Session caller: `Agent { session: Some(_) }` verified by its token. |
| `D_OBSERVE` | 300 000 ms (5 min). New constant `D_OBSERVE_SECS = 300` in `session.rs` next to `P_SESSION_SECS`. |

## Decisions the specs rest on

| Id | Decision used below |
|---|---|
| SD-1 | The session lifecycle is **derived** from stored facts (`released`, `lost`, `adopted`, `tool_ref`, `state`) by one pure function; the only new stored facts are `lost` (`"1"`), `lost_at` (ms), `lost_why`, `adopted` (`"1"`). "Stored lifecycle" of RA-S1 is read as "from stored facts, no timer, no recomputation from a clock". |
| SD-2 | Classes are a closed table; an id that is not in it is **terminal** (never retried). The tool's own refusal (`launch_refused` as an error id, `LaunchError::Refused`) is **transient** (amended, F-1: the adapter maps every non-zero exit to it, nothing started, the backoff bounds the retries); `LaunchError::Untrusted` stays terminal. `session_lost` (a lost record of any attempt of the item) is terminal and is added to the table of RA-E3 (RG-216-5, RG-216-16). |
| SD-3 | `launch_refused` on the work item is an object `{id, class, message, at, attempt, tries, not_before?, cause?}`, served only while it concerns the current attempt and no record holds it. Add-only; the decide output keeps its two string fields. |
| SD-4 | A pilot caller of `agents.reconcile` retries a terminal refusal once per call and ignores `not_before`: "reconcile now" is the pilot's act that the remedy is done (AR-A4 stays: the system never retries a terminal one). |
| SD-5 | A new adapter outcome `LaunchError::Unconfirmed(String)` (exit 0 with no tool reference, or timeout) separates "may have started" from `Other` (non-zero exit, spawn failure: proved nothing started). |
| SD-6 | `declare-lost` and `declare-ended` write no history entry and do not grow `rev` (S events have no W effect, INV-A5). |
| SD-7 | `pr` on the `chantier.list` row is the whole number after `#` in the stored `review` locator, `null` when no review or no `#n` (Q3, RG-216-26). |

---

## A. Facts and pure functions (`crates/agents`)

**RG-216-1 Session lifecycle and the cap** `@Invariant` (AC-10, RA-S1, SD-1)
- Pure `lifecycle(f: &SessionFacts) -> Lifecycle` with `Lifecycle = Reserved | Running | Ended(EndedAs) | Lost | Released`, `EndedAs = Stopped | NotFound`. `SessionFacts { released, lost, adopted, has_tool_ref, state: Option<State> }`. First match wins:

| # | Condition | Lifecycle |
|---|---|---|
| 1 | `released` | `Released` |
| 2 | `has_tool_ref` and `state == Some(Stopped)` | `Ended(Stopped)` |
| 3 | `has_tool_ref` and `state == Some(NotFound)` | `Ended(NotFound)` |
| 4 | `lost` | `Lost` |
| 5 | `has_tool_ref` or `adopted` | `Running` |
| 6 | otherwise | `Reserved` |

- `live(l)`: `Reserved` and `Running` only. `counts_toward_cap(l)`: `Reserved`, `Running`, `Lost`. `Ended` and `Released` count for neither. Rows 2 and 3 before row 4: an observed stop of a referenced session is proof, a ref-less `lost` is not (RG-216-17).
- Given a record `{has_tool_ref, state: Some(Active)}` / then `Running`, live, counts. Given `{has_tool_ref, lost, state: Some(NotFound)}` / then `Ended(NotFound)`. Given `{lost, !has_tool_ref, state: None}` / then `Lost`, not live, counts. Given `{lost, released}` / then `Released`. Given `{}` / then `Reserved`, live, counts.
- Boundary: `{adopted, !has_tool_ref, !lost}` is `Running` (adopted by acting, RG-216-15). `{state: Some(Stopped)}` without a tool reference is not `Ended` (a state without a reference is not an observation of a session): it is `Reserved`.
- Wiring: the cap in `reserve` counts `counts_toward_cap` records of the work item and scope (today: `state_of(r).live()`); with `N_SESSIONS = 4` and records `[running, running, lost, reserved]` / a fifth launch is `session_cap_reached` (4 live-or-lost); with `[running, running, ended, released]` / a launch is accepted.
- Counterexample: counting `lost` as not counting lets a lost, possibly running, session be doubled by a launch beyond the cap.

**RG-216-2 Attempt and fence facts of a session** (AC-16, RA-S4, Q1)
- Pure `session_fenced(item: Option<&Chantier>, session_attempt: Option<u32>, released: bool) -> bool`: `false` when `item` is `None` (a pseudo work item: orchestrator, setup, triage, story draft, or a missing record), else `fenced(item, session_attempt, released).is_err()` of RG-208-16.
- Table (current attempt 5, live item): `Some(5)` not released: `false`; `Some(3)`: `true`; `None`: `true`; `Some(5)` released: `true`; `Some(5)` with the item `Ended`: `true`; no item: `false`.

**RG-216-3 `owed`** (AC-1, RA-E1, INV-A6)
- Pure `owed(c: &Chantier, holders: &[Option<u32>]) -> Option<u32>`: `Some(attempt)` when `c.live().is_ok()`, `c.current()` is `Some(i)`, `c.phases[i].state == InProgress`, and no element of `holders` equals `Some(c.attempt())`; else `None`. `holders` is the `attempt` of every session record of the work item and project scope, every lifecycle (released included).
- Pure rows (one per fact): live, `code in_progress`, attempt 5, holders `[]` / `Some(5)`. Holders `[Some(3)]` / `Some(5)` (an older attempt does not hold it). Holders `[None]` / `Some(5)` (a pre-S-A1 record holds no attempt). Holders `[Some(5)]` / `None`. Holders `[Some(5)]` with that record `Released` / `None` (released still holds). Phase `to_validate` / `None`. Item `Ended` / `None`. All phases validated (no current) / `None`.
- Wrong case: counting a record of attempt 3 as holding attempt 5 yields `None` for the first older-attempt row and fails the test.
- A custom cycle non-pilot phase validated on its session's submit (RG-208-24) is owed like any other: the attempt starts at that `validated` entry (by the session), the next phase is `in_progress`, no holder. Test: `Spec::new("x", &[role], false)` then `y`; after the submit on `x`, `owed == Some(attempt of that entry)`.

**RG-216-4 What an owed launch asks for** (AC-2, RA-E1, AR-A4)
- Pure `owed_launch(c, name, story) -> Option<Launch>` replaces the "decided" filter of `machine::next_launch` (`last.by == "pilot"` and `last.kind in {validated, resumed, reopened, amended}`): the entry that started the current attempt is `history[attempt - 1]`; the launch is owed whatever the last entry is (a `law_saved` or `rebound` appended since does not hide it) and whatever its author (a `validated` by a session in a custom cycle starts an attempt). Role, base and message are computed as `next_launch` does today from `phases[i].roles[0]`, `machine::tip(c)`, the note of the attempt's entry when it is `resumed` or `reopened`, round `phase.round + 1`; `attempt: c.attempt()`.
- `created` (attempt 1, no session holds it) is owed too. This is the only state in which the record exists with no session: a launch cut between the record write and the session write cannot happen (one `apply`, `reserve`), so the case arises only if a holder was removed by hand; the reconciler launches the first role of the first phase.
- Boundary: after `[created, submitted, validated, law_saved]` with `code in_progress` and no holder, `owed_launch` is `Some` with attempt 3 (position of `validated`), role `codeur` (first role of `code`). `next_launch` itself keeps its signature and result for the post-decision driver (the entry it just wrote starts the attempt); the plan reduces it to a call of `owed_launch` or leaves it, the test is the same table.
- Counterexample: keeping `last.by == "pilot"`: after a `law_saved` entry (S-A5) the item has no driver and nothing owes it.

**RG-216-5 Refusal classes** `@Invariant` (AC-3, RA-E3, AR-A4, scenario 11, SD-2)
- Pure `class_of(id: &str) -> Class` with `Class = Transient | Terminal`, one table:

| Id | Class | Source today |
|---|---|---|
| `session_cap_reached` | transient | `check_cap` |
| `quota_economy` | transient | `router::gate` |
| `copy_failed` | transient | `base_of`, `make_copy` |
| `launch_failed` | transient | `LaunchError::Other` (non-zero exit, spawn failure) |
| `launcher_cannot_launch` | transient | `check_start` |
| `escalation_exhausted` | terminal | `reserve` |
| `cycle_cap_reached` | terminal | `launch_gate` |
| `story_blocked` | terminal | RG-216-22 (prerequisites) |
| `repo_not_trusted` | terminal | `LaunchError::Untrusted` |
| `permissions_not_accepted` | terminal | card gate |
| `quota_reserved` | terminal | `router::gate` |
| `session_lost` | terminal | RG-216-16 (added by this story, SD-2) |
| `launch_refused` (the tool's own refusal, `LaunchError::Refused`, every non-zero exit of the tool) | transient | `tool_ref_error` (added, SD-2, amended F-1) |
| any other id (`sandbox_unsupported`, `base_unsupported`, `project_ambiguous`, `role_has_no_card`, `chantier_invalid`, ...) | terminal | closed table, default terminal |

- Outcomes that are not refusals and are never stored: `launch_exists` and `phase_changed` (success or superseded, RG-208-20), `phase_waiting` and `chantier_ended` (nothing owed). A driver reads them as "nothing to do".
- Given each row's id / then the class shown (`launch_refused` gives `Transient`). Given `"does_not_exist"` / then `Terminal`. Given `""` / then `Terminal`.
- Wrong case: the default being transient makes the last row retry forever; the test for `"does_not_exist"` fails.
- `launch_failed` stays reachable only from a non-zero exit or a spawn failure (RG-216-14): a launch that may have started is never `launch_failed`.

**RG-216-6 The `launch_refused` field and backoff** (AC-3, RA-E3, PD-1, SD-3)
- Stored by a **driver** (the post-decision driver `launch_next` and the reconciler) when its launch is refused with an id that is not a no-op outcome of RG-216-5; never by a hand launch (the pilot reads the error). Stored as text fields of the work item record, under the store lock and re-read first (M-3): `launch_refused_id`, `_message`, `_at` (ms), `_attempt`, `_tries`, `_not_before` (ms, transient only), `_cause` (RG-216-22). No history entry, no `rev` change (SD-6 reasoning: not a W transition).
- Served on `agents.chantier.show` and each `list` row as `launch_refused: {id, class, message, at, attempt, tries, not_before, cause}` (`not_before`, `cause` omitted when empty) or `null`. It is `null` unless `_attempt == current attempt` **and** no session record holds the current attempt. A record written later makes it `null` without any cleanup write; a new attempt (resume, reopen, amend, validate) makes it `null` the same way. A stored `session_lost` refusal (terminal) is additionally valid only while some non-released record of the work item is `Lost` (amended, DA-1): once the pilot has declared that record ended, the stored refusal is derived invalid, with no write and no `rev`, and the next `System` reconcile launches the owed attempt. `valid_for(current, holders, any_lost)`.
- `tries`: `1` on the first refusal of `(attempt, id)`; the previous `tries + 1` when the stored refusal is for the same `attempt` and the same `id`; `1` when the id differs.
- `not_before` (transient only): `at + delay(tries)` with `delay(n) = min(10_000 * 2^(n-1), 300_000)`. Pure `backoff_ms(tries)`. A terminal refusal has no `not_before`.
- Ceiling (amended, DA-6, PD-10): `MAX_TRIES = 10` (about 40 minutes of backoff). A stored transient refusal with `tries >= MAX_TRIES` is treated as terminal by the `System` caller (no action, reported `skipped` with `why: "tries_exhausted"`); a pilot caller still retries it (SD-4). Boundary: stored `tries 9` and `now >= not_before` / a `System` launch (it stores `tries 10`); stored `tries 10` / `System` skips, pilot launches. The class stays `transient` in the field.
- Table: `tries` 1 / 10 000; 2 / 20 000; 3 / 40 000; 4 / 80 000; 5 / 160 000; 6 / 300 000; 7 / 300 000; 64 / 300 000 (no overflow).
- Given attempt 5, stored `{id: copy_failed, attempt: 5, tries: 2}` / when `copy_failed` again / then `tries 3`. Given `{id: copy_failed, tries: 3}` / when `session_cap_reached` / then `tries 1`. Given stored `{attempt: 5}` and the current attempt is 6 / then `show.launch_refused` is `null`.
- Wiring: a refused driver launch leaves `rev` unchanged and appends no entry.
- Counterexample: clearing the field by a write at launch time loses it when the process dies between the launch and the write; deriving validity from `attempt` and the holders has no such window.

**RG-216-7 `plan_reconcile`** (AC-5, RA-R2, AR-A4, AR-A5)
- Pure `plan_reconcile(facts: &Facts) -> Vec<Action>`, no I/O, in `crates/agents/src/reconcile.rs`. `Facts { now, caller: Caller (Pilot | System), read_ok: bool, items: Vec<ItemFacts>, sessions: Vec<SessionRow> }`.
  - `ItemFacts { key, name, owed: Option<u32> (RG-216-3), refused: Option<StoredRefusal> (valid for the current attempt), decision_ok: DecisionCheck, merged: Option<bool> }`.
  - `SessionRow { id, chantier_key, lifecycle, lease_free: Option<bool> (reserved only), launching: bool (reserved only, PD-11), found_by_name: Option<ToolRef>, observation: Observation, fenced, copy_in_use }`.
- `Action = MarkLost { session, why } | UndoReserved { session } | Adopt { session, tool_ref } | StopFenced { session } | Launch { chantier, attempt } | Warn { chantier, id } | MergedOutside { chantier }`.
- Rules, each one table row in the pure test; actions are emitted in the order 1, 2, 3, 4, 5 below, items sorted by key, sessions by id (deterministic):
  1. For every `Reserved` session with `lease_free == Some(true)` (amended RA-S2, PD-11): `MarkLost { session, why: "launcher_died" }` when `launching`, else `UndoReserved { session }` (nothing started: record and copy undone, key free, the owed launch retried by the usual rules). `lease_free == Some(false)` or `None`: nothing.
  2. `Adopt { session, tool_ref }` for every `Lost` session, and every `Running` session with no tool reference (adopted by acting), with `found_by_name == Some(ref)`. Only when `read_ok`.
  3. `StopFenced { session }` for every `Running`, `fenced`, referenced session whose `observation == Inactive` and `!copy_in_use` (RG-216-21).
  4. `Launch { chantier, attempt }` for every item with `owed == Some(attempt)` such that: no stored refusal; or the stored refusal is transient and `now >= not_before`; or `caller == Pilot` (SD-4). A terminal refusal, or a transient one with `tries >= MAX_TRIES` (DA-6), with `caller == System`: no action.
  5. Report-only: `Warn` for each `decision_ok` mismatch (RG-216-11); `MergedOutside` for each item with `merged == Some(true)` and a live record (RG-216-27). Never followed by a write.
- Pure rows (a table of facts to actions): (a) reserved s-7, lease free, `launching` / `[MarkLost s-7]`; same without `launching` / `[UndoReserved s-7]` (PD-11). (b) reserved, lease held / `[]`. (c) lost s-7, found by name `ref-9`, `read_ok` / `[Adopt s-7 ref-9]`. (d) lost s-7, `read_ok == false` / `[]`. (e) running s-7, fenced, `Inactive` / `[StopFenced s-7]`; same with `Active`, `WaitingPermission`, `Unknown` / `[]`. (f) item owed 5, no refusal / `[Launch at-10 5]`. (g) owed, transient `session_cap_reached`, `not_before = 70_000`, `now = 69_999` / `[]`; `now = 70_000` / `[Launch]` (boundary). (h) owed, terminal `repo_not_trusted`, System / `[]`; Pilot / `[Launch]`. (i) owed `None` / `[]`. (j) an owed item and a reserved lease-free record of an older attempt / `[MarkLost, Launch]` in that order (the launch will then be refused `session_lost`, RG-216-16). (k) owed, transient `launch_failed` with `tries 9`, `now >= not_before`, System / `[Launch]`; `tries 10`, System / `[]`; `tries 10`, Pilot / `[Launch]` (DA-6).
- Property: for any facts, `plan_reconcile` contains at most one `Launch` per item and never a `Launch` for an item whose `owed` is `None`.
- Wrong case: planning a launch for `repo_not_trusted` under `System` fails row (h).

---

## B. Reconcile (`crates/cli`, `serve`)

**RG-216-8 `agents.reconcile`** (AC-6, RA-R1, RA-W6)
- New action `agents.reconcile {chantier?: string, project?: string}` (`scope::project_input()` as the other agents actions), `mutating`, not `pilot_only`. Callers: pilot (CLI, MCP, GUI), system. A session caller (verified token) is refused `not_pilot_action` (field `caller`). On no card (cards unchanged).
- Steps of one run, in this order: (1) read the tool list once (`launcher.read(T_READ)`): `read_ok` and the entries by name; (2) for each `Reserved` record, `lease::take(lease_path(id))`, keeping the guard until the end of the run (RG-216-13); (3) gather `Facts`; (4) `plan_reconcile`; (5) execute each action under the launch lock re-reading its subject first (the action is dropped silently when its precondition no longer holds); (6) return the report. The executor performs at most one `Launch` that **reaches the tool** per run (D-2, refined by DA-5, PD-9): the slot is consumed only by a launch that started a session or ended `Unconfirmed`; a refusal, a `launch_exists` or a `phase_changed` leaves the slot free and the executor moves to the next owed item in key order, bounded by the item count. The planned `Launch` actions are tried in key order; a pilot caller's reconcile therefore retries every owed terminal item in one call (each refusal frees the slot), and a refused or blocked first item cannot starve the others (a system caller plans nothing for an item in backoff or terminal). The `law.save` leftover intents (RA-R1, S-A5 PR 2) join step 5 later, before any launch of their work item; not in this story.
- Output (every list present, possibly empty): `{launched: [{chantier, session, attempt}], refused: [{chantier, attempt, id, class}], skipped: [{chantier, why: "backoff" | "terminal" | "tries_exhausted" | "blocked_by_session"}], lost: [session], adopted: [session], stopped: [session], warnings: [{chantier, id, message}], merged_outside: [chantier], observation: {available: bool, since: ms | null}}`. A `launch_exists` from a driver appears nowhere when a record of the current attempt exists (success); when it comes from a live pre-attempt record (RG-208-48: a record that holds no attempt) the item is reported `skipped` with `why: "blocked_by_session"` (read-only, nothing stored, DA-18).
- Entry points: CLI and MCP (the catalogue); `serve` calls it (a) once at start, on the `refresh` thread right after `recover` and before its first `wake`, (b) after each `poll_sessions` on the `session` thread, i.e. every `P_SESSION_SECS` (10 s), both as the system caller; errors are logged once until they change (`to_log`). Concurrent calls of one `serve` are coalesced by `FLIGHTS.joined("agents.reconcile", env, ..)`; two processes are serialised by the launch lock and the `(item, attempt)` key.
- "Before serving" (RA-R1) is read as "before the loops, not before the listener accepts": a launch can last `LAUNCH_TIMEOUT`, and an unreachable pilot interface is worse than a launch a few seconds later (PD-5).
- Wiring: a session token calling it / `not_pilot_action`, nothing run. Two concurrent system calls / one run (the second returns the first's report). Start with an owed launch and a dead launcher's record (reserved, lease free): the start run returns `launched: [..], lost: [..]`.
- Counterexample: a reconcile that launches with `chantier` filter set to another item.

**RG-216-9 Driving an owed launch exactly once** (AC-2, RA-E1, RA-E2, INV-A8, scenario 3)
- The executor of `Launch { chantier, attempt }` is `launch_machine(name, repo, role, base, prompt, Some(attempt))` with the `owed_launch` values (RG-216-4): the same path and gate as the post-decision driver, so a hand launch, the post-decision driver and the reconciler of one attempt are the same launch (RG-208-19). Result mapping: `Ok` started; `launch_exists`, `phase_changed`: nothing (success, superseded); `session_lost` from an unconfirmed start: the session is `lost` (RG-216-14), reported in `lost`; any other refusal: `refused` and stored (RG-216-6).
- Given a decision written (`validate` of `sheet` at rev 2) and the process dying between the decision write and the driver (amended, F-2: a test seam `decided` in `decide()`, `cfg(test)`, panics `SimCrash`, caught by the test; `Fault::CrashBeforeLaunch` fires inside `launch`, after the record exists, and serves RG-216-13) / then the entry is committed, no record holds attempt 3; a reconcile launches once: one session record with `attempt 3`, `launched` has one row. A second reconcile launches nothing.
- Two drivers: two `Agents`, each built **in its own thread** on one data directory (`Sync` is irrelevant: each thread owns its handle; amended DA-7, the F-7 sequential test is kept as a smoke test only). A `cfg(test)` barrier seam inside `reserve` (after `launch_gate`, before the record write) blocks driver A until driver B reaches the same point; both then proceed / one record holds `(at-10, 3)`, one result is `started`, the other `launch_exists`, not an error and not in `refused`. Wrong case: remove the data lock from `reserve`; the test goes red with two records.
- Superseded: `resume` then `reopen sheet` before any driver runs (attempts 3 then 4): the reconciler launches the `sheet` role for attempt 4 only; a stale `Launch { attempt: 3 }` planned before the second decision gives `phase_changed`, nothing written.
- Wrong case: keying the driver on `(phase, round)` launches twice after `resume` + `reopen` and fails the superseded test.

**RG-216-10 Transient retried, terminal waits, the pilot's levers** (AC-3, AC-4, RA-E3, scenarios 11, 13)
- Transient: retried by the system at the first reconcile with `now >= not_before` (RG-216-6, RG-216-7 row g). Terminal: never retried by the system; ends only through a pilot act: `resume` (new attempt, RG-216-23) with `extend_cap` for `escalation_exhausted` and `cycle_cap_reached`, a remedy outside W (trust, permissions, a prerequisite, declare ended) followed by `agents.reconcile` from the pilot (SD-4), `reopen`, `abandon`.
- Wiring (scenario 11): `N_SESSIONS = 1`, one `running` session of another item in the scope: the owed launch of `at-10` is refused `session_cap_reached`, stored `{class: transient, tries: 1, not_before: at + 10_000}`; the session is stopped at once; a reconcile at `at + 9_999` skips (`skipped: [{at-10, "backoff"}]`); at `at + 10_000` it launches. A terminal `escalation_exhausted` is stored and the next system reconcile reports `skipped: [{at-10, "terminal"}]` and calls no launcher (`Calls.launch` unchanged).
- Wiring (scenario 13, AC-4): with `escalation_exhausted` stored for attempt 5, `resume rev=<current> extend_cap=true` is accepted (RG-216-23), attempt becomes `rev`, the old session record (attempt 5) is fenced, `show.launch_refused` is `null`, the next reconcile launches with the raised cap and the launch message carries the pilot's note.
- Boundary: a pilot `agents.reconcile` on `repo_not_trusted` (the repository still untrusted) calls the launcher once and stores the refusal again with `tries 2`; a second pilot call stores `tries 3` (one attempt per call, no loop).

**RG-216-11 Report, never repair** (AC-7, RA-R3)
- Pure `decision_check(c: &Chantier, pointer: &str, pointer_open: bool) -> DecisionCheck` with `Ok`, `Missing`, `Unexpected` (amended, F-4: decision item ids are hashes, so an item cannot be attributed to a work item; the check reads the work item's stored pointer and whether that item is open). `Missing`: the item is live, its current phase is `to_validate`, and `pointer` is empty or its item is not open. `Unexpected`: the current phase is not `to_validate` and `pointer` names an open item. A final item is `Ok`. A stray `ph-` item nobody points to is not detectable and is not claimed.
- Wiring (amended in PR 2): `show` gains `decision_warnings: [{id, message}]` (the existing `warnings` field is unchanged), ids `decision_missing` and `decision_unexpected` (reconcile and `show` compute it from the same pure function); `agents.reconcile` repeats them in its report `warnings`. Nothing is created, closed or rewritten.
- Given `sheet to_validate`, `decision ""`, `pointer_open false` / then `decision_missing`, and after the reconcile the store holds the same items and fields (byte-equal export before and after). Given `code in_progress`, `decision "ph-ab12"` open / then `decision_unexpected`. Given `sheet to_validate`, `decision "ph-ab12"` open / then no warning.
- Counterexample: a reconcile that opens the missing decision item is a violation (it repairs).

**RG-216-12 No timeout decides** `@Invariant` (AC-6, RA-W6, scenario 10)
- No system event of the reconciler or the poll validates, resumes, ends, abandons or declares lost. Pure: over generated facts, `plan_reconcile` never emits an action that appends a W entry or sets `lost` for a `Running` session (it sets `lost` only for `Reserved` with a free lease, RG-216-7 row 1); `Action` has no variant that does. Wiring: the pinned clock moved by 30 days with a `to_validate` phase, a `running` session and a transient refusal: after a reconcile the history is byte-equal, the `running` session is `running`, and only the retry of the owed launch happened.
- Wrong case: a `Running` session whose observation was unavailable for 30 days becoming `lost` by the poll fails the test.

---

## C. Session lifecycle: lease, lost, adoption, observation

**RG-216-13 Launch lease** (AC-8, RA-S2, INV-A1)
- `lease_path(data, id) = <data>/sessions/<id>.lease` (`id` passes `exec::id_is_file_name`). `lease::take(path)` (`crates/agents/src/lease.rs`, reused as is) is called by `launch_of` **before** `reserve` writes the reserved record, and its guard is dropped **after** `started` has written the tool reference (or after `undo`, or after the `lost` marking of RG-216-14). `TakeError::Unavailable(why)` or `Busy` on a fresh id is refused `launch_failed` (transient) "the launch lease cannot be taken: <why>" with nothing written. The file is removed with the record (`undo`, release) and otherwise left (a free lock file is inert); `ponytail:` comment: one device only (a free `flock` means its holder exited, RA-T6).
- A reconcile takes the lease of each `Reserved` record without waiting (`take`): `Busy` means a live launch, nothing to do; `Ok` means the holder exited, the record is a candidate for `MarkLost`. The guard is held through step 5 of RG-216-8 so the holder state cannot change, and the record is re-read under the lock first: only a record that is **still** `Reserved` (no `tool_ref`, not `adopted`, not `lost`) is marked (the race of a launcher finishing between the read and the take).
- Wiring (all with the lease on real files in a scratch data dir):
  - Process dies after reserve (the sim launcher panics in `launch` after the record is written, the guard is dropped by unwinding): a reconcile marks `lost`, `lost_why "launcher_died"`, no timer: the pinned clock is not moved.
  - A slow live launch (a launcher whose `launch` blocks on a channel while the test calls `reconcile` from another thread): the record is not marked (`Busy`), `lost == []`; once the launch returns Ok the record is `running`. Same-process `Busy` is required: two `File` handles of one process conflict under `flock`.
  - A reconcile between the lease and the reserve: the lease file exists, no record: nothing planned for it.
  - The re-read: the launcher writes `tool_ref` between the reconcile's read and its take (hook in the test): the record stays `running`, `lost == []`.
- **Amended RA-S2 (PD-11 accepted, DA-12).** Before the original text, "a reserved record whose lease is free is `lost`", stood alone; it is replaced by this rule. The `launching` marker (`Rec` text field, `launching = "1"`; written `"0"` at the reserve) is persisted after the copy and **before** `launcher.launch`, and the launcher is called **only if that write succeeds**: a failed marker write is `launch_failed` (transient), nothing started, the record undone, retried by the usual rules. A present marker means a launch **was possible**, not that it happened: such a record with a free lease is `lost` (`launcher_died`, needs the pilot's gesture) and **no second automatic launch** is ever started for it. A `Reserved` record without the marker and with a free lease is undone (`UndoReserved`), not `lost`. Older records (written before this change, field absent) are decoded as marker present, so `lost`, unless provably nothing started: there is no such proof (`ponytail:` ceiling; nothing to save before users), so none is undone. Needs the amendment of `.ctdd/cadre/mvp/cycle/03-requirements.md` RA-S2 by the orchestrator or in the contract PR (cadre files are not edited here).
  - Wiring (red first, `Fault::CrashBeforeLaunch` and the seams of T-6a; wrong case of each in the plan, T-6a/T-6b/T-10a): (1) interruption before the marker: record undone, `sim.launched() == []`, owed launch relaunched once. (2) After the marker, before the call: `lost`, `sim.launched() == []`, a reconcile never launches that attempt again (`session_lost`, terminal). (3) After the launch, before its reference is recorded (`CrashAfterLaunch`): `lost`, adopted by name, `sim.launched().len() == 1`. (4) Lease still live (a slow launch): never marked `lost`, never undone. (5) Marker write failure: the launcher is not called, record undone. Plus an old record (no field): `lost`, never undone.
- Counterexample: marking `lost` on a record age ("reserved for 60 s") instead of the lease state is a timer and fails the slow-launch test.

**RG-216-14 What a launch outcome does to the record** (AC-9, RA-S3, scenario 18, SD-5)
- New `LaunchError::Unconfirmed(String)` (`launcher.rs`). The Claude adapter returns it when the tool exits 0 and neither the name lookup nor the stdout yields a reference (today `Other("no session reference in: ..")`, `claude_code.rs` l.399), and on `Ran::TimedOut` (today `Other("the tool did not answer")`). `Ran::SpawnFailed` and a non-zero exit stay `Other` / `Untrusted` / `Refused` (proved nothing started). `resume` keeps `Other` (out of scope).
- Outcome table of the launch in `launch_of` (after the reserve):

| Launcher answer | Effect on the record | Hand launch returns | Driver stores |
|---|---|---|---|
| `Ok(ref)` | `tool_ref` written, lease dropped: `Running` | `started` | nothing |
| `Err(Other(why))` | `undo`: copy removed, record deleted, key free | `launch_failed` (tool error, transient) | `launch_failed` |
| `Err(Untrusted)` | `undo` | `repo_not_trusted` | `repo_not_trusted` |
| `Err(Refused(why))` | `undo` | `launch_refused` (the tool's first stderr line is the message) | `launch_refused` (transient, F-1) |
| `Err(Unconfirmed(why))` | **not** deleted: `lost = 1`, `lost_at = now`, `lost_why = "no_reference"` (`"timed_out"` for a timeout), lease dropped: `Lost` | `session_lost` (field `session`, message names the id and "may be running") | nothing: a record holds the attempt |
| `make_copy` error | `undo` | `copy_failed` | `copy_failed` |
| process dies after reserve, before the marker | record stays `Reserved`, no marker, lease freed by the kernel | n/a | n/a (the reconcile undoes it, RG-216-13, PD-11) |
| process dies after the marker | record stays `Reserved` with the marker, lease freed | n/a | n/a (the reconcile marks `lost`, RG-216-13) |

- Wiring (scenario 18, `FaultyLauncher`): `LaunchErrStarted { times: 1, listed_after_reads: 2 }` (exit 0, no reference, session exists, listed after two reads): the launch gives `session_lost`; the record is `lost`, `copy` and `sessions/<id>/` still exist; reconcile 1 and 2 read the list without the name: still `lost`, `adopted == []`; reconcile 3 finds it: `Running` with `tool_ref sim-1`, `adopted == [id]`; the number of records holding `(item, attempt)` is 1 throughout and `sim.launched().len() == 1`. `LaunchErrNothing { times: 1 }` (exit 1), two cases (DA-11): a hand launch stores nothing, the record is gone, a reconcile at the same clock launches once (`sim.launched().len() == 1`); a post-decision driver stores transient `launch_refused` with `not_before = t + 10_000`, a reconcile at `t + 9_999` skips (`backoff`) and at `t + 10_000` launches once. The crash window after the tool answered `Ok(ref)` and before `started` writes it (DA-4): a `cfg(test)` fault `CrashAfterLaunch` leaves a `Reserved` record, a free lease and a running session; reconcile 1 marks it `lost` (`launcher_died`), reconcile 2 finds `an-<id>` by name and adopts it `Running`, `sim.launched().len() == 1` and the owed launch is not driven again in between (the `Lost` record holds the attempt). Wrong case: drop the adoption rule and a second session appears on the third reconcile. `LaunchOkListedLate`: `Ok(ref)`: `Running` at once (the reference is the tool's answer).
- The `F-STORE` helper `common/mvp_fault_launcher.rs` returns `LaunchError::Other("sim: no reference")` for `LaunchErrStarted` today: it must return `Unconfirmed(..)` (a test-support change made in the tests-first stage by the story session, never by the fresh coder). Adapter test (pure, `crates/agents`): a fake executable (a shell script in a temp dir passed as `ClaudeCode`'s binary) printing nothing and exiting 0, with `agents --json --all` printing `[]`: `launch` returns `Unconfirmed`; the same script exiting 1: `Other`; one that sleeps past the launch timeout in a test-sized override: `Unconfirmed`.
- `undo` order (amended, F-10): the record is deleted **first**, then the copy, the private files and the lease file; a crash between leaves an inert orphan worktree, never a `Reserved` record that would be marked `lost` although the tool exited non-zero.
- Wrong case: mapping `Ok`-without-reference to `Other` deletes a record whose session runs (a second session on the next reconcile): fails the "one session only" assertion.

**RG-216-15 Lookup by name and adoption** (AC-9, RA-S3, PD-3)
- The name of a session is `tool_name(rec.id)` (`LaunchSpec.name`). One list read per reconcile serves every record: an `Observation.name` equal to it is "found". An unreadable list (`ReadError`) gives `read_ok == false`: no `Adopt`, no change (an unread list is never "not found").
- By observation: `Adopt { session, tool_ref }` writes `tool_ref` and clears `lost` only (amended, F-9: no `state`, so the next poll maps it and raises the alerts of `alert_transition`). A `lost` record found **at another attempt** than the current one (PD-3, recommended) is adopted the same: it becomes `Running` of its own attempt; being fenced it is then stopped at its next idle (RG-216-21). A found `lost` record with a stopped state is `Ended(Stopped)` (rows 2 and 3 of RG-216-1). A record whose `lost_why` is `declared` is **not** adopted by name (PD-13, recommended; amended DA-19): the pilot declared it gone, it leaves through `declare-ended`, which stops it when found; only `launcher_died`, `no_reference` and `timed_out` are adopted by name. Adoption by acting (below) adopts any `Lost` record. `session.list` serves `lost_why` (RG-216-24).
- By acting: when a session whose token is verified acts on a work item (today `submit`; S-A4, S-A6 add theirs and call the same helper), the helper `adopt_if_lost(ctx, rec)` runs **before** `session_fence`: a `Lost` record (or `Reserved` with a free lease) gets `adopted = 1`, `lost` cleared, under the lock; the action then proceeds or is refused `session_fenced` as usual (acting proves liveness even when it has no authority). A record `Ended` or `Released` is not adopted by acting (S4 step 5 after step 4: stays `ended`).
- Given `lost` s-7 at the current attempt (no tool reference), `submit` with s-7's token / then `submit` is accepted by the fence and s-7 is `Running` (adopted, no `tool_ref`); the next reconcile that finds `an-s-7` fills `tool_ref`. Given `lost` s-7 at attempt 3, current 5, `submit` / then `session_fenced`, and s-7 is `Running` and `fenced` (AR-A5 stops it at idle). Given `Ended` s-7, `submit` / then `session_fenced`, still `Ended` (amended, phase 8 S-2: an `Ended` or `Released` record is fenced at any attempt, the current one included).
- Wrong case: adopting after the fence check leaves a fenced, running, lost-marked session that nothing ever stops.

**RG-216-16 `session_lost`** (AC-10, RA-S1, RA-W5, RA-W2)
- A `Lost` record gives `session_lost` for **any** attempt of its work item while it counts toward the cap, until the pilot declares it ended (RG-216-19) or an observation ends it (rows 2, 3 of RG-216-1). Pilot-owned, not retried.
- Where it is returned: (a) `resume` of that item (RG-216-23); (b) a launch of that item (hand, post-decision, reconcile) when any non-released record of the item is `Lost`, checked in `launch_gate` after `launch_exists` and before the cap; field `session`, message "<id> may still be running: declare it ended first"; (c) a launch that itself ended `Unconfirmed` (RG-216-14). `session_lost` is terminal (RG-216-5): stored by a driver, shown as `launch_refused`, no retry until the pilot declares ended and calls `reconcile` (or `declare-ended`'s `reconcile: "due"` is followed by the next tick, RG-216-19).
- The release of a work item that ends keeps a `Lost` record: `session_verdict` takes the lifecycle, not `(state, has_tool_ref)`: `Reserved`, `Running` and `Lost` are `Kept(SessionLive)`; only `Ended` and `Released` are `Recoverable` (amended, F-6: a `Reserved` record with a free lease is the launcher-died case, its session may run; no lease probe in `end`; it becomes `Lost` at the next reconcile and leaves through `declare-ended`. Today `(false, _)` = "never started" frees the copy of a possibly running session). The end question stays open for a kept record.
- Given `[lost s-7 (attempt 3)]` and an owed launch of attempt 5 / then the launch is `session_lost`, stored `terminal`, no record written. Given the same after `declare-ended s-7` and a reconcile / then the launch happens. Given an `end` of an item with `lost` s-7 / then the pass lists s-7 under `kept` with reason `session_live` and the copy stays.
- Counterexample: treating `lost` as `Recoverable` at end deletes the working copy of a session that is still writing into it.

**RG-216-17 Observation unavailable** (AC-11, RA-S5, scenario 12)
- Pure `observation_since(read_at: Option<u64>, earliest_running_started: Option<u64>, now: u64) -> Option<u64>`: base = `read_at.or(earliest_running_started)`; `Some(base)` when there is a base and `now - base > D_OBSERVE` (strictly), else `None`. `since` is the time of the last good read (the moment Anvil stopped seeing). `earliest_running_started` is the smallest `started_at` of a `Running` record; with no running record there is nothing unavailable (`None`).
- `read_at` is the device file `sessions/read-at` that `session.refresh` already writes on a good read.
- Served: `session.list` row of a `Running` session carries `observation: "unavailable"` and `observation_since` (ms) instead of the poll word (RG-216-24); `agents.reconcile` returns `observation: {available: false, since}`; the reconciler changes nothing in W (RG-216-12). A transient `launch_failed` shown as `launch_refused` is the provider side of scenario 12.
- Boundary: `read_at = 1_000_000`, `now = 1_300_000` / `None` (exactly 300 000); `now = 1_300_001` / `Some(1_000_000)`. `read_at` absent, earliest running start 1_000_000, same `now` values / same results. No running record / `None`.
- Wiring (pinned clock, `Fault::ReadUnavailable { reads: N }`): reads fail for 5 minutes (a good read at T, then failures, clock at T + 300 001): `observation unavailable since T`; a successful read at T + 400 000 clears it (`available: true`).

**RG-216-18 `declare-lost`** (AC-11, RA-S5, scenario 12, SD-6)
- New action `agents.session.declare-lost {id, confirm}`: `pilot_only`, `mutating` (behind the presence window of `serve` like the other pilot gestures; a session or system caller gets `pilot_only` from the existing check). `confirm` is required and must be the boolean `true`: absent or false is refused `confirmation_required` (new id, field `confirm`), nothing written.
- Accepted when the session is `Running` and `observation_since(..)` is `Some` (D_OBSERVE elapsed). Refusals (new ids unless stated): unknown id or not `Running`: `session_not_live` (existing); readable list or less than `D_OBSERVE` unavailable: `observation_available` (field `id`, "the tool list is readable: stop the session instead").
- Effect (under the launch lock, record re-read): `lost = 1`, `lost_at = now`, `lost_why = "declared"`. No history entry, `rev` unchanged. Output `{id, lifecycle: "lost", since: now}`.
- Given a `Running` s-7 with reads failing for 300 001 ms / `declare-lost {id: s-7, confirm: true}` / then `lost`, `rev` unchanged. Boundary: at 300 000 ms exactly / `observation_available`. `confirm: false` / `confirmation_required`. Reads healthy / `observation_available`. s-7 `Ended` / `session_not_live`. A session token calling it / `pilot_only`.
- Counterexample: a declare-lost that appends a history entry makes `rev_stale` appear for a tab that did nothing wrong.

**RG-216-19 `declare-ended`** (AC-11, RA-S5, scenario 12, SD-6)
- New action `agents.session.declare-ended {id, confirm}`: `pilot_only`, `mutating`; same `confirm` rule. Accepted for a `Lost` record, and for a `Running` record with **no tool reference** that the tool list does not show (an adopted record never listed: it has no other exit, `stop` needs a reference; amended DA-8), else `session_not_lost` (new id, field `id`; the message says "declare-ended applies to a lost session or an adopted one with no reference"). A `Running` record with a reference is stopped, not declared ended.
- Effect, under the lock with the record re-read: the list is read once. Found by name with a reference: `launcher.stop(tool_ref)`; on `Err(why)` the refusal is `stop_failed` (existing id) and the record stays `Lost`. Found and stopped, or not found in a readable list: `state = Stopped` (we stopped it) or `NotFound`, `tool_ref` written when found, `lost` cleared, `stopped_by = "pilot"`: lifecycle `Ended(Stopped | NotFound)`. List unreadable: nothing can be stopped; the record is ended as `NotFound` with the output saying `found: "unknown"` (the pilot's confirmation covers it; `ponytail:` a ref-less session that exists and cannot be listed keeps running; the ceiling is the tool list). If the item's stored `launch_refused.id` is `session_lost` it is left to the derivation: it is invalid as soon as no non-released record of the item is `Lost` (amended DA-1, RG-216-6), so no cleanup write is needed and the next `System` reconcile launches.
- Output `{id, lifecycle: "ended", ended_as: "stopped" | "not_found", stopped: bool, found: "yes" | "no" | "unknown", reconcile: "due" | "none"}`. `reconcile` is `"due"` when `owed(..)` is `Some` after the write (amended, F-3: an `Ended` record still holds its attempt, RG-216-3, so a same-attempt record owes nothing and the way forward is `resume`; the next reconcile launches only for a `Lost` record of an older attempt), else `"none"`. A due launch is driven by the next reconcile (at most `P_SESSION_SECS`).
- Given `Lost` s-7 listed as `an-s-7` / then `stop` called once with its reference, `Ended(Stopped)`, `found "yes"`. Given not listed (readable) / `Ended(NotFound)`, `stop` not called, `found "no"`. Given `ReadUnavailable` / `Ended(NotFound)`, `found "unknown"`. Given `StopErr` / `stop_failed`, still `Lost`. Given `Running` s-7 / `session_not_lost`. After it, `resume` is accepted (RG-216-23) and the reconcile launches the new attempt; for a `Lost` record of an older attempt the next `System` reconcile launches the owed attempt itself (F-3, DA-1). Test with the store in the "stored first" state: reconcile as `System` with the owed launch refused `session_lost` and stored; `declare-ended`; the next `System` reconcile launches once.
- Wrong case: `Ended` written before the `stop` call result is known leaves a running session marked ended when `stop` fails.

**RG-216-20 Exits and silence change nothing in W** `@Invariant` (AC-12, INV-A5, scenarios 1, 2)
- Pure: no S event (`Adopt`, `MarkLost`, `StopFenced`, an observation `Stopped` or `NotFound`, a `declare-*`, silence age) is an input of `Chantier::apply`; `Chantier` has no function taking a session fact. Property over generated session events applied to a record: `phases`, `history`, `end` equal before and after.
- Wiring (scenario 1): a `Running` session whose observation turns `NotFound` (the sim list returns without it): the record is `Ended(NotFound)`; `show` gives the same `rev`, phase and entries; the condition set by S-A3 will read `no_live_session` (a record of the attempt exists, none live or lost); `resume` is accepted (RG-216-23). Scenario 2: a session `Inactive` with nothing returned raises the existing alert `ended without returning` (ST-194); phase unchanged; `resume` accepted.
- Counterexample: a stopped session making the phase `to_validate` or `validated` is a violation (an agent's failure never counts as validation).

**RG-216-21 Fenced sessions are stopped at their next idle** (AC-14, AR-A5, PD-2)
- A `Running`, referenced session with `session_fenced == true` and a fresh observation `Inactive` is stopped by the reconciler (`stop_live`, `stopped_by = "system"`; amended, F-8: `passes_of` counts a session stopped by `system` like one stopped by the pilot, a superseded session is not a failed pass and does not raise the routing tier). Never when the observation is `Active`, `WaitingPermission` or `Unknown`, never by a kill: the session finishes its turn (RA-S6's closing push, when queued, makes it idle sooner). `copy_in_use` (a gesture holds the copy): skipped, retried at the next tick.
- Wiring (sim launcher script: `active` until t = 40 000 then `inactive`): fenced at t = 0 by `resume`; a reconcile at t = 30 000 stops nothing; at t = 40 000 it stops `s-7` once (`sim.stopped() == ["sim-1"]`); a second reconcile stops nothing more. An unfenced `Inactive` session is never stopped (it is waiting for the pilot or for a peer).
- Wrong case: stopping on `fenced` alone interrupts a turn in progress and fails the `active` row.

---

## D. Launch preconditions and resume

**RG-216-22 Prerequisites on every launch** (AC-13, RA-W4, scenario 8)
- Pure `prerequisite(dep: Option<&Chantier>) -> Prereq` with `Prereq = Finished | Open | Abandoned | NotStarted`: `None` (no record) is `NotStarted`; `end in {Ended, OutsideCycle}` is `Finished`; `end == Abandoned` is `Abandoned`; a live record is `Open`.
- The check moves from `session_launch` into `launch_of`, before any write, for every launch of a work item (hand, post-decision, reconcile); orchestrator, setup, triage and `story-<hex>` drafts are unaffected. The dependencies are the `after` ids of the epic row of the work item, as `open_before` reads them; an id that is not a story of the epic is ignored (as today).
- Behaviour change (amended, F-11): a dependency is `Finished` only when its work item has ended (`ended`/`outside_cycle`), not when the epic row reads `finished` (all progress steps validated). A dependency fully validated whose PR is not merged blocks its dependents (RA-W4) while the epic row can read "finished". `open_before` and its tests are deleted.
- The first dependency that is not `Finished` refuses the launch `story_blocked` (terminal), field `chantier`, message "<item> is after <dep> (<state>)", and `launch_refused.cause` is `prerequisite_open`, `prerequisite_abandoned` or `prerequisite_not_started`. The cause is also the decide output's `launch_refused_message` text. S-A3 reads `cause` for its three conditions.
- Rows: dep `ended` / launch accepted; dep `outside_cycle` / accepted; dep `abandoned` / `story_blocked`, cause `prerequisite_abandoned`; dep with no record / `story_blocked`, `prerequisite_not_started`; dep live (reopened or in progress) / `story_blocked`, `prerequisite_open`. Two open dependencies / the first in epic order is named, the cause is its own.
- Wiring (scenario 8): `at-11` after `at-10`; `at-10` `reopen sheet`: the post-decision driver of `at-11`'s next phase is refused `story_blocked` with cause `prerequisite_open`, stored; the pilot's `agents.reconcile` retries it once (still blocked, `tries 2`); after `at-10` ends, the pilot's reconcile launches. The system's reconcile never retries (terminal).
- The decision item report: the refusal and its cause appear in the `decide` output (`launch_refused`, `launch_refused_message`) and in `show.launch_refused`; the `decision_warnings` of `show` carry RG-216-11 (the existing `warnings` is unchanged). (Reading of "the decision item report states them", AC-13: see assumption A-5.)

**RG-216-23 `resume` with no session ever run, and after a lost one** (AC-4, RA-W5, scenarios 1, 12, 13)
- S-A1's RG-208-13 (idle, at least one non-released record of the attempt) is replaced by the pure `resume_sessions(records: &[Rec]) -> Result<(), Refusal>` over the work item's non-released records, in this order:

| Records (non-released, any attempt) | Result |
|---|---|
| any `Lost` | `session_lost` (field `session`, names it) |
| any `Live` holding the **current** attempt | `phase_transition_refused` ("the phase is in progress: resume needs every session ended"), as S-A1 |
| otherwise (none at all; only older attempts; or all of the current attempt `Ended`) | accepted |

- `resume` on `to_validate` stays accepted regardless of sessions (RG-208-13) except `session_lost`. `extend_cap` as today (RG-208-13, `decide_write`).
- The shape follows S-A1's `idle: bool` of `decide_write`; the plan replaces it by this function's input (assumption A-2).
- Given the item at `code in_progress` attempt 5, no record holds 5 and an older record of attempt 3 is `Ended` / `resume` accepted: attempt = `rev` after the entry, record of attempt 3 fenced. Given a `Running` record of attempt 5 / refused as S-A1. Given an `Ended` record of attempt 5 / accepted. Given a `Lost` record of attempt 3 (current 5) / `session_lost`. Given `resume` right after `declare-ended` / accepted.
- Counterexample: refusing `resume` when "no session ever ran" (S-A1's rule) leaves a terminal refusal with no way forward except `reopen`.

---

## E. What C and S-A3 read (`session.list`, `chantier.list`, `chantier.show`)

**RG-216-24 `session.list` rows: lifecycle, observation, fenced, attempt** (AC-16, Q1, XR-13)
- Add-only fields on each row of `agents.session.list`; the existing fields (`state`, `shown`, `silent_secs`, `alert`, ...) are unchanged.

| Field | Type | Values and rule |
|---|---|---|
| `lifecycle` | text | `reserved`, `running`, `ended`, `lost`, `released` (RG-216-1) |
| `ended_as` | text | `stopped` or `not_found` when `lifecycle == ended`, else `""` |
| `observation` | text | While `running`: `active`, `waiting_permission`, `inactive`, `unknown` (the mapping of `state`; `stopped` and `not_found` cannot occur while running), or `unavailable` when `observation_since` is `Some` (RG-216-17). Every other lifecycle: `""` |
| `observation_since` | int or null | ms of the last good read when `observation == unavailable`, else `null` |
| `fenced` | bool | `session_fenced(item, attempt, released)` (RG-216-2) |
| `attempt` | int or null | 1-based whole number, `null` on a record that holds none (pre-S-A1) |
| `lost_since` | int or null | `lost_at` when `lifecycle == lost`, else `null` |
| `lost_why` | text | `launcher_died`, `no_reference`, `timed_out`, `declared` when `lifecycle == lost`, else `""` (DA-19) |
| `other_actions` | list | RG-216-25 |

- Not served (closed): C's `working`, `waiting_peer`, `silent`, `exited`, `failed` as lifecycle or observation values. Mapping for C (XR-13, C is on A's words): `working` = `lifecycle running` and `observation active` (or `waiting_permission` while a permission is asked); `waiting_peer` is not a session fact (a request or delivery condition of the work item, S-A6); `silent` = `running` with `silent_secs` present (an age, never a state: the existing `shown` word `silent` and `silent_secs` stay the source); `exited` = `ended` with `ended_as stopped`; `failed` = `ended` with `ended_as not_found`, or `lost` (never "failed": a lost session may be running). Silence never changes `lifecycle` or W.
- Given the F-STORE `s4` profile planted (three `running` sessions, attempts `a2`, `a1`, `a1`) / `session.list` rows: `lifecycle running`, `observation active`, `fenced false`, `attempt` 2 (at-10), 1, 1. Given at-10 resumed (attempt 3) / the s-7 row: `fenced true`, `attempt 2`. Given a `lost` s-7 / `lifecycle lost`, `observation ""`, `lost_since` its `lost_at`. Given reads failing 300 001 ms / the running rows: `observation unavailable`, `observation_since` the last good read. Given an old record with no attempt / `attempt null`, `fenced true`.
- Wrong case: serving `lifecycle: "silent"` for a quiet running session fails the silence row.

**RG-216-25 `other_actions`** (AC-16, Q1, RA-C1)
- Each `session.list` row carries `other_actions: [{action, label, enabled, reason, expects}]`, always the same five entries in this order over the closed set, a disabled one listed with its `reason`:

| `action` | `enabled` when | `reason` when disabled (closed) | `expects` |
|---|---|---|---|
| `stop` | `lifecycle == running`, session has a reference | `not_running` | `{id}` -> `agents.session.stop` |
| `declare_lost` | `running` and `observation == unavailable` | `not_running`, `observation_available` | `{id, confirm: true}` -> `agents.session.declare-lost` |
| `declare_ended` | `lost` | `not_lost` | `{id, confirm: true}` -> `agents.session.declare-ended` |
| `reconcile_now` | always | (never disabled) | `{chantier}` -> `agents.reconcile` |
| `resume` | the W `resume` is accepted for the session's work item (a dry run of the same guard: RG-208-13 table plus RG-216-23) | `no_work_item`, `work_item_final`, `session_live`, `session_lost`, `phase_not_resumable` | `{chantier, rev}` -> `agents.chantier.decide` option `resume` |

- `enabled` entries have `reason ""`. `label` is plain text for the pilot ("Stop", "Declare lost", "Declare ended", "Reconcile now", "Resume"). The W actions proper (`validate`, `back-q`, `abandon`, ...) stay in the `actions` of S-A3's `show`; `resume` here mirrors one of them so a session row can offer it, and S-A3 must call the same pure guard (test: for generated records, `other_actions[resume].enabled` equals "`resume` in the dry-run set of `actions`", the property of RA-C2).
- Rows: `running`, readable list / `[stop enabled, declare_lost disabled observation_available, declare_ended disabled not_lost, reconcile_now enabled, resume disabled session_live]`. `lost` / `[stop disabled not_running, declare_lost disabled not_running, declare_ended enabled, reconcile_now enabled, resume disabled session_lost]`. `ended`, current attempt, phase `in_progress` / `resume enabled`. `ended`, item `Ended` / `resume disabled work_item_final`. Pseudo work item (orchestrator) / `resume disabled no_work_item`.
- Not in the closed set (DA-20): "open transcript" (architecture section 6, a working session) is stream C's own link, not an action; "stop a session to free the cap" is the `stop` entry. C does not wait for a transcript entry.
- The `resume` guard (DA-10): `resume_guard` calls `Chantier::decide_in("resume")` for the phase part (no second copy of the RG-208-13 table) and adds only the session part (`no_work_item`, `session_live`, `session_lost`). The property test runs the real `agents.chantier.decide` option `resume` on a sim store over a bounded table of (phase x records) and compares acceptance and the refusal-id to reason mapping.
- Counterexample: listing `resume` as enabled while a `lost` record holds the item makes C offer an action RG-216-23 refuses.

**RG-216-26 `agents.chantier.list` and `show`: `pr`, `launch_refused`, `warnings`** (AC-16, Q3)
- `list` rows and `show` gain `pr` (SD-7): the whole number after the last `#` of `review` (`acme/app#7` gives `7`), `null` when `review` is empty or has no `#<digits>` suffix (a bare URL form is `null` in this story; the locator parser of `agents_end.rs` is reused if it already splits URLs). They also gain `launch_refused` (RG-216-6) and, on `show` only, `decision_warnings` (RG-216-11) and the PR state fact of RG-216-27.
- Recommendation for Q3: **yes**. `pr` is a fact the work item already holds (`review`); C needs it for "one PR, one state"; S-A3 builds its view on the same row and confirms (it adds nothing, it reads `pr`). Add-only; an old client ignores it.
- Rows: `review "acme/app#7"` / `pr 7`; `review ""` / `null`; `review "acme/app"` / `null`; `review "acme/app#"` / `null`; `review "acme/app#07"` / `7`; `review "x#12#34"` / `34`.
- Counterexample: `pr` as text `"7"` breaks C's number comparison; the field is an integer.

**RG-216-27 `merged_outside` is shown, the pilot ends** (AC-15, RA-W7, AR-A6, scenario 15 part)
- The reconciler reads the forge snapshot of each live item that has a review (`ForgeKind::Review` at the locator, as `ended_state` does) and reports `merged_outside: [chantier]` for the items whose review reads `Merged`. It writes nothing: no `end`, no entry, no field, no alert. An unreadable review is not reported (the existing end flow already says `unreadable` when the pilot ends). `show` carries the same fact as `merged_outside: bool` computed at read time from one forge read (add-only); S-A3 turns it into the condition.
- Wiring (sim forge, review `acme/app#7` merged, item live): `reconcile` returns `merged_outside: ["at-10"]`, history, phase and fields byte-equal before and after, two reconciles in a row give the same output; then the pilot's `end` (S-A1 RG-208-27) ends it (`ended` or `outside_cycle`). Review open: `[]`. Review unreadable: `[]`.
- Wrong case: an auto-`end` fails the byte-equal check.

---

**RG-216-30 A session the tool just answered for is not `not_found`** (DA-21, session-cannot-vanish)
- `state_now` returns a stored `Stopped | NotFound` unchanged forever. A poll between `Ok(ref)` and the first listing of the name would store `NotFound` for a session that runs, whose copy is then recoverable and which no longer counts toward the cap. Rule: the poll does not store `NotFound` for a record that holds a reference and whose `started_at` is younger than `D_LISTING_GRACE_SECS = 60` (pure `not_found_is_final(started_at, now)` in `session.rs`); after the grace an absent name is `NotFound` as today. Boundary: `started_at + 59_999` keeps it `Running`, `+ 60_000` stores `NotFound`. Test: poll once with the name absent right after `Ok(ref)`.
- Wrong case: drop the grace; the first poll stores `NotFound` and the test goes red.

## F. Evidence, contract, order

**RG-216-28 Live test and demo evidence (Q2)** (AC-17)
- One ignored test `#[ignore = "live agent, ST-216"]` in `crates/cli/tests/agents_recovery_live.rs`, by hand: `cargo test -p anvil --all-features --test agents_recovery_live -- --ignored --nocapture`. Stream A runs it (decided, Q2), on a scratch repository outside the working copy (`$ANVIL_LIVE_DIR`, default `$HOME/Documents/anvil-live/recovery`), trusted once by the tool, built from F-STORE: a tiny repository with the source file of the AT-10 story and the F-STORE `s4` item names; the item state is planted with the F-STORE loader pointed at the scratch path (A-3: `plant` takes no repository path today; the test-support change belongs to the tests-first stage). Cheapest model and role, budget cap as `agents_session_live.rs`.
- The scenario, with the real `serve` restart: (1) launch the AT-10 coder for real through the post-decision path; (2) kill the launcher process mid-launch (`SIGKILL` of a test child that holds the lease, a second run) and kill the real session; (3) kill and restart `serve` (R3, S4 step 3); (4) the start reconcile handles the record (`lost` or launched), `observation unavailable` is forced by making the tool list unreadable for the test (the binary path override of the adapter) for 5 minutes (a clock of 301 s is not faked in the live run; the unit tests cover the boundary): the pilot declares `lost` then `ended` (S4 steps 3, 4); (5) `resume` accepted, a new attempt launches and the old session is fenced; (6) the old session, if it comes back, is refused `session_fenced` (S4 step 5).
- Recorded in the `07_review.md` evidence section (not the contract), one block per run: date, git head, `claude --version`, the scratch path, the exact commands; `agents.chantier.show` and `agents.session.list` JSON before the kill, after the kill, after the restart reconcile, after declare-ended, after resume; the `serve` log lines of the start reconcile; the S4 observations (what the pilot would read at steps 3, 4, 5) and the R3 verdict ("the state machine matches real agent work": yes, or the divergence found); the cost shown by the tool; the cleanup done (worktree, copies, sessions stopped). A divergence goes to the pilot as an amendment, not into the code silently (the frozen framing).
- Cost and consent: PD-4 (one run by hand, with the pilot's go). The test refuses to start without `ANVIL_LIVE_PAID=1` (a message naming the cost).

**RG-216-29 Contract, glossary, laws, order** (AC-18)
- `docs/contract/ST-216.md`, add-only, one section, **proposed, signature pending** (mandatory stop 1 and 3): error ids `session_lost`, `confirmation_required`, `observation_available`, `session_not_lost` (and the reused `launch_failed`, `repo_not_trusted`, `launch_refused`, `story_blocked`, `stop_failed`, `session_not_live`, `not_pilot_action`, `pilot_only`); actions `agents.reconcile`, `agents.session.declare-lost`, `agents.session.declare-ended`; outputs `session.list` rows (RG-216-24, 25), `chantier.list` and `show` (`pr`, `launch_refused`, `warnings`, `merged_outside`); the stored session facts `lost`, `lost_at`, `lost_why`, `adopted`; the stored work item fields of RG-216-6; the `LaunchError::Unconfirmed` adapter outcome; the class table; `D_OBSERVE`; the backoff formula; the unchanged decide output strings; `MAX_TRIES = 10`, `D_LISTING_GRACE_SECS = 60`, `lost_why` on `session.list`, `skipped.why` values `tries_exhausted` and `blocked_by_session`; the F-12 deployment step (end or `resume` every in-progress item that has only pre-S-A1 records, PD-12). "Amends": none to an existing signature (the `launch_refused` id of the tool's own refusal keeps its meaning; the new `launch_refused` field is a different thing in a different action: stated once in the contract).
- Glossary (`docs/glossary.md`): owed launch, lease, `lost`, reconcile, and `observation` (A's meaning).
- `laws/cycle.law`: the S machine rows that S-A1 left out are added as `\transition` rules (`reserved -> lost` on a free lease, `lost -> running` on a find or an act, `lost -> ended` on a declare, no transition from `lost` to deleted), tagged by the pure tests of RG-216-1, 13..15, 19, with INV-A1 and INV-A5; `anvil law compile --check` clean. If S-A1's `cycle.law` does not hold the S machine, this story adds it; `Vacuous` until S-A5 PR 1 is stated as in S-A1 (assumption A-4).
- Order: merges after S-A1 on `agents_chantier.rs`, `agents_session.rs`, `agents_end.rs`, rebased on it; before S-A3 and S-A4 PR 1. A test file changed by the fresh coder is a violation; boy-scout fixes small.

---

## Decisions and open items

| Id | Question | Recommendation | Rules |
|---|---|---|---|
| **Q1** | `session.list` fields and `other_actions` | A's words, derived lifecycle, add-only fields, five-entry closed set with reasons, `resume` mirrored from W | 1, 2, 24, 25 |
| **Q2** | Who runs the S4 and R3 demos | Stream A, scratch repository from F-STORE, real `serve` restart, one ignored live test, evidence in `07_review.md` (list in RG-216-28) | 28 |
| **Q3** | PR on `chantier.list` | **Yes**, `pr` integer or null, add-only; S-A3 confirms | 26 |
| **PD-1** | Backoff of transient retries | **Per-item `not_before` on `launch_refused`, doubling from 10 s to a cap of 5 min; the tick is the retry; no new timer.** Alternative: retry at every tick | 6, 7, 10 |
| **PD-2** | Stop at idle (AR-A5) | **Stop a fenced session when its observation reads `inactive`; no force-kill; the closing push (RA-S6) already helps.** Alternative: stop only on a pilot gesture | 21 |
| **PD-3** | `lost` found by name at another attempt | **Adopt it as `running` of its own attempt, let the fence and PD-2 handle it.** Alternative: stop it on sight (acts without the pilot) | 15 |
| **PD-4** | Live test cost | **One run by hand with the pilot's go, cheapest role and model, `ANVIL_LIVE_PAID=1` guard.** | 28 |
| **PD-5** (new) | "Before serving" (RA-R1) | **Reconcile first thing on the `refresh` thread, before its loop, not before the listener accepts.** Alternative: synchronously before the listener (a slow launch delays the interface up to `LAUNCH_TIMEOUT`) | 8 |
| **PD-6** (new) | `session_lost` as a terminal launch refusal (SD-2) | **Yes, added to the table of RA-E3:** a lost record of any attempt blocks a launch until the pilot declares it ended (RA-S1). Alternative: let the launch go and rely on the fence (a possibly running old session keeps spending) | 5, 16 |
| **PD-7** (new) | A pilot `agents.reconcile` retries terminal refusals (SD-4) | **Yes**, once per call, as "reconcile now" after a remedy outside W. Alternative: terminal refusals are re-driven only by a new attempt | 7, 10 |
| **PD-9** (new, DA-5) | D-2 refined: the one-launch-per-run slot is consumed only by a launch that reached the tool | **Yes**: refusals and no-ops move to the next owed item in key order, bounded by the item count | 8 |
| **PD-10** (new, DA-6) | Ceiling on transient retries | **`MAX_TRIES = 10` (about 40 min): after it the system waits for the pilot, the pilot's reconcile still retries.** Alternative: retry forever every 5 min | 5, 6, 7 |
| **PD-11** (new, DA-12) | A crash before the tool was called | **DECIDED (pilot, 2026-12-21): accepted, RA-S2 amended.** `launching` marker persisted before the launcher call, the call only if the write succeeds; marker present + free lease = `lost`, no second automatic launch; no marker + free lease = undone; old records read as marker present | 13 |
| **PD-12** (new, DA-14) | Pre-S-A1 in-progress items on the first tick (F-12) | **Deployment step, no guard:** end or `resume` every in-progress item that has only pre-S-A1 records before the upgrade. Alternative: one more `owed` condition (the attempt's history entry carries an attempt stamp) | 3, 29 |
| **PD-13** (new, DA-19) | Adoption by name of a record the pilot declared lost | **Do not adopt `declared`** (it leaves through `declare-ended`, which stops it). Alternative: adopt every `Lost` record, the declaration is undone when the tool lists it | 15 |
| O-1 | `declare-ended` when the list is unreadable | End as `not_found`, output `found: "unknown"`, `ponytail:` ceiling | 19 |
| O-2 | A `stop` failure in `declare-ended` | Refuse `stop_failed`, record stays `lost`; no `force` flag (YAGNI); the pilot retries or uses the tool by hand | 19 |
| O-3 | Where `lost` is stored | Facts, no `lifecycle` column (SD-1); decode defaults: absent `lost`/`adopted` = false | 1 |

## Assumptions about S-A1 (could not be verified: S-A1 is open as PR #505)

- A-1. `launch_gate` after S-A1 keeps today's order (`launch_allowed`, `launch_exists` by attempt, caps) and returns `phase_changed` for a stale `expected`; RG-216-16(b) inserts the `session_lost` check after `launch_exists`.
- A-2. `decide_write` gives the pure `decide` an `idle: bool` (read at `5d5644bc`); RG-216-23 replaces it by the records' input; if S-A1's final shape differs (for example a `Sessions` struct) the plan adapts the function, the table stays.
- A-3. The F-STORE loader `plant(store, project, profile)` writes `REPO = /anvil-fixture/app` (read in `mvp_store_snapshot.rs`); a repository-path parameter is a test-support addition for the live test.
- A-4. S-A1's `laws/cycle.law` has the W machine and INV-A2; whether it already has the S machine rows is not known.
- A-5. "The decision item report" (AC-13) is not a defined artifact in the code; read as the decide output plus `show.launch_refused` and `show.decision_warnings`. If the pilot meant the text of the `ph-` pending-decision item, that item is closed when the phase leaves `to_validate`, and a prerequisite refusal happens after it closes: nothing to write there.
- A-6. `Principal::Agent { session: None }` is the system caller (`Author::System` in `call.rs`); the `session` thread of `serve` calls actions as `Author::System`.
- A-7. The review locator form is `owner/repo#n` (as `REVIEW_AT = "acme/app#7"`); other forms give `pr null`.

## Traceability

| Rule | RA / INV / scenario | AC | Test kind |
|---|---|---|---|
| RG-216-1 | RA-S1 | AC-10 | pure (tables) + wiring (cap) |
| RG-216-2 | RA-S4 | AC-16 | pure |
| RG-216-3 | RA-E1, INV-A6 | AC-1 | pure (row per fact) |
| RG-216-4 | RA-E1, AR-A4 | AC-2 | pure |
| RG-216-5 | RA-E3, scenario 11 | AC-3 | pure (class table) |
| RG-216-6 | RA-E3, PD-1 | AC-3 | pure (backoff, tries) + wiring |
| RG-216-7 | RA-R2, AR-A4, AR-A5 | AC-5 | pure (facts to actions) |
| RG-216-8 | RA-R1, RA-W6 | AC-6 | wiring |
| RG-216-9 | RA-E1, RA-E2, INV-A8, scenario 3 | AC-2 | wiring (fault injection) |
| RG-216-10 | RA-E3, scenarios 11, 13 | AC-3, AC-4 | wiring |
| RG-216-11 | RA-R3 | AC-7 | pure + wiring |
| RG-216-12 | RA-W6, scenario 10 | AC-6 | pure (property) + wiring |
| RG-216-13 | RA-S2, INV-A1 | AC-8 | wiring (real lease files) |
| RG-216-14 | RA-S3, scenario 18 | AC-9 | wiring + adapter (fake executable) |
| RG-216-15 | RA-S3, PD-3, scenario 18 | AC-9 | wiring |
| RG-216-16 | RA-S1, RA-W5 | AC-10 | pure + wiring |
| RG-216-17 | RA-S5, scenario 12 | AC-11 | pure (boundary) + wiring (pinned clock) |
| RG-216-18 | RA-S5, scenario 12 | AC-11 | wiring |
| RG-216-19 | RA-S5, scenario 12 | AC-11 | wiring |
| RG-216-20 | INV-A5, scenarios 1, 2 | AC-12 | pure (property) + wiring |
| RG-216-21 | AR-A5, PD-2 | AC-14 | wiring |
| RG-216-22 | RA-W4, scenario 8 | AC-13 | pure + wiring |
| RG-216-23 | RA-W5, scenarios 1, 12, 13 | AC-4 | pure + wiring |
| RG-216-24 | Q1, XR-13 | AC-16 | wiring |
| RG-216-25 | Q1, RA-C1 | AC-16 | pure + wiring (property with S-A3) |
| RG-216-26 | Q3 | AC-16 | pure + wiring |
| RG-216-27 | RA-W7, AR-A6, scenario 15 part | AC-15 | wiring |
| RG-216-28 | Q2, R3 | AC-17 | live, ignored |
| RG-216-29 | RA contract rules | AC-18 | review, `law compile --check` |
| RG-216-30 | RA-S3, INV-A1 | AC-9 | pure (boundary) + wiring |

Scenario traceability:

| Scenario | Rules | Test |
|---|---|---|
| 1 Session dies during a task | 20, 23 | wiring: sim list drops the session: `Ended(NotFound)`, W byte-equal, `resume` accepted |
| 2 No usable return | 20 | wiring: `Inactive` nothing returned: ST-194 alert, W unchanged |
| 3 Restart during a validation | 4, 9 | wiring: `CrashBeforeLaunch` then start reconcile: one launch |
| 8 Prerequisite reopened or abandoned | 22 | wiring: three causes, one test each |
| 10 Pilot absent | 12 | pure property, wiring with the clock at +30 days |
| 11 Resource exhausted | 5, 6, 10 | wiring: cap transient retried at `not_before`; `escalation_exhausted` terminal never retried by the system |
| 12 Provider unavailable | 17, 18, 19 | wiring: reads fail 300 001 ms, declare lost, declare ended, `resume` accepted |
| 13 Interruption and resume | 10, 23 | wiring: `resume extend_cap`, new attempt, old session fenced |
| 18 Launcher dies between reserve and start | 13, 14, 15 | wiring: `lost`, adopted by name, one session only; exit 1 deleted and retried |

Every AC of `01_story.md` is covered: AC-1 (3), AC-2 (4, 9), AC-3 (5, 6, 10), AC-4 (10, 23), AC-5 (7), AC-6 (8, 12), AC-7 (11), AC-8 (13), AC-9 (14, 15), AC-10 (1, 16), AC-11 (17, 18, 19), AC-12 (20), AC-13 (22), AC-14 (21), AC-15 (27), AC-16 (2, 24, 25, 26), AC-17 (28), AC-18 (29).

## Add-only contract changes (for `docs/contract/ST-216.md`)

| Kind | Addition |
|---|---|
| error ids | `session_lost {session}`, `confirmation_required`, `observation_available`, `session_not_lost` |
| actions | `agents.reconcile {chantier?, project?}`, `agents.session.declare-lost {id, confirm}`, `agents.session.declare-ended {id, confirm}` |
| outputs | `reconcile` report (RG-216-8); `session.list` rows: `lifecycle`, `ended_as`, `observation`, `observation_since`, `fenced`, `attempt`, `lost_since`, `other_actions`; `chantier.list` and `show`: `pr`, `launch_refused`; `show`: `decision_warnings`, `merged_outside` |
| session record | `lost`, `lost_at`, `lost_why`, `adopted`; `stopped_by` gains the value `system` |
| work item record | `launch_refused_{id,message,at,attempt,tries,not_before,cause}` |
| adapter | `LaunchError::Unconfirmed` |
| constants | `D_OBSERVE_SECS = 300`; backoff `min(10 s * 2^(tries-1), 5 min)` |
| zones | none (the plan sets them per exact file) |

## Amendments (plan phase, each from `03_archi.md` section 0)

| Flag | Rule changed | Change |
|---|---|---|
| F-1 (pilot: PD-8) | SD-2, RG-216-5 table and test, RG-216-14 table | the tool's own refusal `launch_refused` is transient, not terminal (non-zero exit retried with backoff; `Untrusted` stays terminal) |
| F-2 | RG-216-9 test premise | scenario 3 is tested with a `decided` seam in `decide()`; `CrashBeforeLaunch` (record already `Reserved`) tests the lease, RG-216-13 |
| F-3 | RG-216-19 output and last test | `reconcile` is `"due"` or `"none"` from `owed(..)` after the write; a same-attempt record owes nothing, `resume` is the way forward |
| F-4 | RG-216-11 signature and test | `decision_check(c, pointer, pointer_open)`, stored pointer instead of an open-item list |
| F-6 | RG-216-16 `session_verdict` | `Reserved`, `Running`, `Lost` are `Kept(SessionLive)`; only `Ended`, `Released` recoverable |
| F-7 | RG-216-8 and RG-216-9 wiring tests | "concurrent" tests are sequential: coalescing is tested in `refresh.rs` with a closure, two drivers with two `Agents` on one data directory |
| F-8 | RG-216-21 | `stopped_by = "system"` does not count as a failed pass |
| F-9 | RG-216-15 | `Adopt` writes `tool_ref` and clears `lost`, no `state` |
| F-10 | RG-216-14 | `undo` deletes the record first |
| F-11 | RG-216-22 | behaviour change stated: the dependency blocks until its work item `End` (`ended`/`outside_cycle`), not until the epic row reads `finished`; `open_before` is deleted with its tests |

Amendments from the devil's advocate (phase 5, see `05_da_review.md` Resolution):

| Flag | Rule changed | Change |
|---|---|---|
| DA-1 | RG-216-6, 19 | a stored `session_lost` refusal is derived invalid once no non-released record is `Lost`; `valid_for` takes `any_lost` |
| DA-4 | RG-216-14 | `CrashAfterLaunch` window tested, adoption by name |
| DA-5 | RG-216-8 | the launch slot is consumed only by a launch that reached the tool; (PD-9) |
| DA-6 | RG-216-6, 7 | `MAX_TRIES = 10`, then the system waits (PD-10) |
| DA-7 | RG-216-9 | two drivers in two threads, each with its own `Agents`, barrier seam in `reserve` |
| DA-8 | RG-216-19 | `declare-ended` also accepts a ref-less adopted `Running` record not listed |
| DA-10 | RG-216-25 | `resume_guard` calls `decide_in` for the phase part |
| DA-11 | RG-216-14 | scenario 18 `LaunchErrNothing` split in two cases (driver with backoff, hand launch) |
| DA-18 | RG-216-8 | `skipped.why` gains `blocked_by_session`, `tries_exhausted` |
| DA-19 | RG-216-15, 24 | `declared` is not adopted by name (PD-13), `lost_why` served |
| DA-20 | RG-216-25 | transcript is C's own link, not an action |
| DA-21 | RG-216-30 (new) | `D_LISTING_GRACE_SECS = 60` before `NotFound` |
| DA-12, DA-14 | RG-216-13, 29 | PD-11 decided and folded (RA-S2 amended); PD-12 open |

Not amended here (pilot lines, the plan follows the architect's recommendation and flags them): F-13/D-2 (one launch per reconcile run, RG-216-8), F-14/D-3 (forge read for a pilot caller and the start run only, RG-216-27). F-5 (`observation_since` base is `max(read_at, earliest_running_started)`, equal on every boundary row of RG-216-17) and F-12 (first reconcile after the upgrade launches for each in-progress item with no attempt-holding record) are adopted as the architect wrote them and stated in the contract and the PR body.
