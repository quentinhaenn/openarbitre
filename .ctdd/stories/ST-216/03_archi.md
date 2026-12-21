# Architecture: ST-216 (S-A2) Recovery: owed launches and sessions cannot vanish

Phase 3, documents only. Inputs: `01_story.md`, `02_specs.md` (RG-216-1..29, PD-1..7, SD-1..7, A-1..A-7), framing `cycle/04-architecture.md` (normative), `05-breakdown.md` S-A2. Code read on the S-A1 branch `story/st-208-bound-transitions` (worktree `st-208`, `f157b6cd` plus uncommitted edits, the surface this story rebases on): `crates/agents/src/{chantier,session,machine,lease,refusal,launcher,resource,transition}.rs`, `adapters/claude_code.rs`, `crates/cli/src/wiring/{agents,agents_chantier,agents_session,agents_end,agents_epic,agents_wake}.rs`, `crates/cli/src/serve/refresh.rs`, `scripts/full-paths.toml`, F-STORE (`crates/agents/tests/common/mvp_fault_launcher.rs`, `crates/cli/tests/support/mvp_store_snapshot.rs`). Where the S-A1 branch and the specs differ, the branch wins and the delta is written here ("as S-A1 will be").

**Marker.** `[PILOT]` = a mandatory stop or an arbitration only the pilot can make (Full zone, authorization/presence, `docs/contract/`, scope or spec change, zone lowering). Everything else is adopted by the architect. `F-n` = a spec rule found contradictory, unimplementable or silent on a real interaction (section 0). `D-n` = a design delta from the wording of the specs that keeps their intent (section 11).

## 0. Findings that change the specs (read first)

1. **F-1 `launch_refused` (tool refusal) cannot be both terminal and retried (RG-216-5 SD-2 against AC-9, RG-216-14, scenario 18).** The adapter returns `Refused(first stderr line)` for **every non-zero exit** (`claude_code.rs` l.388, `launch_failure`), and `Other` only for a spawn failure. The specs say "non-zero exit gives `launch_failed`, transient, retried" (RG-216-5 table, RG-216-14 row `Err(Other)`) and also "the tool's own refusal is terminal" (SD-2). The F-STORE `LaunchErrNothing` ("exits 1") is `Refused`, and the spec test expects the next reconcile to launch once: under SD-2 the system never retries it. Design: `class_of("launch_refused")` is **transient** (nothing started, one subprocess per backoff step, capped at 5 min, so no storm), and the text of the stored refusal keeps the tool's first line for the pilot. One row of the class table; the pure test row is changed accordingly. `Untrusted` stays terminal. [PILOT] PD-8: confirm (alternative: terminal, and AC-9 "exit 1 is retried" is restated as "retried by the pilot's reconcile").
2. **F-2 `CrashBeforeLaunch` cannot leave "no record holds the attempt" (RG-216-9 test, scenario 3).** The F-STORE crash is inside `Launcher::launch`, which `launch_of` calls **after** `reserve` wrote the record and after `make_copy`. The crash therefore leaves a `Reserved` record (scenario 18, RG-216-13), not an owed launch. Scenario 3 (restart between the decision and the launch) is tested with a new test seam `self.seam("decided")` in `decide()` between `decide_write` and `launch_next` (the S-A1 seam mechanism, `cfg(test)`, no-op otherwise) that panics `SimCrash`; `CrashBeforeLaunch` is used for the lease test of RG-216-13. Test-support change, tests-first stage.
3. **F-3 After `declare-ended` of a same-attempt `lost` record, no launch is owed (RG-216-19 "a reconcile launches the owed attempt").** `owed` counts every record of the attempt as a holder, `Ended` included (RG-216-3), so the pilot's way forward is `resume` (new attempt), as in S4. The launch is driven by the next reconcile only for a `lost` record of an **older** attempt (RG-216-16 example). The `declare-ended` output field `reconcile: "due"` is therefore `owed(..).is_some()` after the write, not a constant.
4. **F-4 `decision_check` cannot find "an open `ph-` item of this work item" (RG-216-11).** Decision item ids are hashes (`Decision::item_id`: `id("ph-", chantier\0phase\0round\0seq)`), so an item cannot be attributed to a work item without recomputing every possible `(phase, round, seq)`. Design: the check reads the work item's **stored pointer** (`Stored.decision`) and whether that item is open: `Missing` = live, current phase `to_validate`, pointer empty or its item not open; `Unexpected` = current phase not `to_validate` and the pointer names an open item. Signature `decision_check(c, pointer: &str, pointer_open: bool)`. A stray `ph-` item nobody points to is not detectable and is not claimed.
5. **F-5 `observation_since` base is wrong when `read_at` is stale (RG-216-17).** `poll_once` returns before reading (and before writing `read-at`) when no record has a tool reference (`agents_session.rs` l.1494). With `read_at` days old and a new `Running` record, the spec's `read_at.or(earliest_running_started)` reads "unavailable since days ago" for up to one poll (10 s), and `declare-lost` would be accepted on a healthy list. Design: base = `max(read_at, earliest_running_started)` (pure, boundary rows kept). With a `Running` record the poll reads every 10 s, so a base older than the newest running start can only mean "no read since it started".
6. **F-6 `Reserved` with a free lease is not `Recoverable` at end (RG-216-16, `session_verdict`).** That is precisely the "launcher died, session may run" case the story exists for; `resource.rs::session_verdict` freeing its copy is the bug S-A2 fixes for `lost`. Design: `session_verdict` is keyed by lifecycle and only `Ended` and `Released` are `Recoverable`; `Reserved`, `Running`, `Lost` are `Kept(SessionLive)` (no lease probe in `end`). A dead launcher's record becomes `Lost` at the next reconcile and leaves through `declare-ended` (found `no` gives `Ended(NotFound)`, copy recoverable).
7. **F-7 Wiring test "two concurrent system calls give one run" is not testable at the action (RG-216-8).** Coalescing lives in `refresh.rs` (`Flights`), outside the action. It is tested there with a closure (as the existing `Flight` tests); the wiring level keeps the "two drivers, one session" test through the `(item, attempt)` key (RG-216-9). Also: the wiring cannot share `Agents` across threads (`RefCell` seam, `Rc` in the fixture). "Slow live launch" (RG-216-13) is tested **without a thread**: a launcher wrapper whose `launch` hook builds a sibling `Agents` on the same data directory and calls reconcile from inside the call (`flock` conflicts across two `File` handles of one process, as the specs already state).
8. **F-8 A system-stopped fenced session counts as a failed pass (interaction missed by RG-216-21).** `passes_of` counts an ended code session with no `submitted` entry as a failed pass unless `stopped_by == "pilot"`, which raises the routing tier (`failed_passes_of`). A session fenced and stopped by the reconciler is a superseded session, not a failure. Design: `stopped_by = "system"` (derived in `stop_live` from `Principal::Agent { session: None }`) and `passes_of.pilot_stop` becomes "stopped by pilot or system". One-line change in `agents_chantier.rs`, one wiring test.
9. **F-9 The poll would swallow the alerts if `Adopt` wrote `state` (RG-216-15).** `alert_transition(prev, new)` fires on the poll's state change. `Adopt` therefore writes only `tool_ref` and clears `lost` (no `state`, and no `observed_at`: the record has no such field; `state_now` ages from `read-at`); the next poll maps the state and raises the alerts as for any session. A found-stopped `lost` record becomes `Ended` at that poll (rows 2, 3 of RG-216-1).
10. **F-10 Non-zero exit and `undo` order.** `undo` removes the copy, then the private files, then deletes the record. A crash between the copy removal and the delete leaves a `Reserved` record that the reconciler marks `lost` although the tool exited non-zero. The record delete moves first (an orphan worktree is inert, a false `lost` costs the pilot a gesture). One reorder in `undo`.
11. **F-11 Behaviour change to state, not to hide (RG-216-22).** `launch_of` now blocks on the dependency's **work item** `End` (`ended`/`outside_cycle`), not on the epic row's `finished` (all progress steps validated), which stays what the epic screen shows. A dependency fully validated but whose PR is not merged blocks its dependents, as RA-W4 says; the epic row can read "finished" while the launch says `story_blocked prerequisite_open`. `open_before` and its old tests are deleted, not bent. S-A3 and C read `cause`.
12. **F-12 Pre-S-A1 records make every in-progress item owed (RG-216-3 row `[None]`).** A record with no `attempt` holds no attempt, so the first reconcile after the upgrade launches one session for each in-progress item with only such records. Consistent with S-A1 O-5 (deployed with no live session; "nothing to save before users"); the deployment step is repeated in the contract and the PR body. No code guard.
13. **F-13 A slow launch stalls the poll (RG-216-8 tick).** The tick runs on the `session` thread after `poll_sessions`; a launch lasts up to `LAUNCH_TIMEOUT` (60 s) + the 8 s name lookup, and the poll resumes after the whole run. Several owed launches in one run could starve the poll past `D_OBSERVE` and fake "unavailable". Design D-2: the executor performs at most one `Launch` per run (the next one waits one tick, 10 s); the pure planner is unchanged. [PILOT] spec amendment of RG-216-8 (one line).
14. **F-14 The forge is read per live item at every tick (RG-216-27).** One forge call per item with a review every 10 s is a rate-limit risk for no gain (the pilot sees `show.merged_outside`, computed at read time). Design D-3: the reconcile reads the forge only for a pilot caller and for the start run; a system tick does not (`merged: None` in the facts, the pure row is unchanged).

Spec rules found unimplementable as worded: F-2 (test premise), F-4 (open-item attribution), F-7 (two-thread test). Contradictory: F-1, F-3, F-6. Silent: F-5, F-8, F-9, F-10, F-11, F-12, F-13, F-14.

## 1. Layout (module map)

```
crates/agents/src (pure: no store, no clock, no I/O but lease.rs)
  reconcile.rs  NEW   owed(), class_of(), backoff_ms(), StoredRefusal valid_for(), plan_reconcile() + Facts/Action,
                      resume_sessions() + Held, prerequisite(), decision_check(), other_actions() guard rows,
                      merged/prereq causes. The one place of the S-A2 rules that is not a session fact.
  session.rs    EDIT  Lifecycle, SessionFacts, lifecycle(), counts_toward_cap(), session_fenced(),
                      observation_since(), D_OBSERVE_SECS = 300
  machine.rs    EDIT  owed_launch(); next_launch() becomes `decided.then(owed_launch)` (same result, same tests)
  launcher.rs   EDIT  LaunchError::Unconfirmed(String) (+ SimLauncher untouched)
  adapters/claude_code.rs EDIT  launch(): exit 0 without reference and TimedOut -> Unconfirmed
  lease.rs      EDIT  session_lease_path(data, id) next to log_path (take/Taken reused as is)
  resource.rs   EDIT  session_verdict(lifecycle): only Ended and Released are Recoverable (F-6)
  chantier.rs   EDIT  PilotEvent::Resume carries `held: Held` instead of `idle: bool` (apply maps it, decide_in keeps its bool)
  refusal.rs    EDIT  new id consts: session_lost, confirmation_required, observation_available, session_not_lost
  lib.rs        EDIT  `pub mod reconcile;`
crates/cli/src (store, launcher, forge, the one lock)
  wiring/agents_reconcile.rs NEW  the action `agents.reconcile`, the executor of Action, the facts gatherer,
                                  `declare-lost`, `declare-ended`, store_refusal(), adopt_if_lost(), descriptors()
  wiring/agents_session.rs   EDIT Rec (lost, lost_at, lost_why, adopted, started_at), recs(); launch_of: prerequisites,
                                  lease in reserve, outcome table; undo order; session_list fields; stop_live `system`
  wiring/agents_chantier.rs  EDIT Stored.launch_refused; launch_gate (session_lost); launch_next stores refusals;
                                  decide_write passes `held`; seam "decided"; list/show: pr, launch_refused, warnings,
                                  merged_outside; submit_by calls adopt_if_lost; passes_of (F-8)
  wiring/agents_end.rs       EDIT session_verdict callers (lifecycle input); release_session removes the lease file
  wiring/agents_wake.rs      EDIT resume_error: one arm for Unconfirmed (exhaustive match)
  wiring/agents.rs           EDIT `#[path] mod reconcile;`, descriptors chain, dispatch (3 lines)
  serve/refresh.rs           EDIT start run after `recover`; tick after `poll_sessions` (FLIGHTS)
laws/cycle.law, laws/cycle.spec  EDIT  the S machine rows (S-A1's file holds the W table only: A-4 resolved)
docs/contract/ST-216.md NEW; docs/glossary.md; crates/agents/tests/*, crates/cli/src/wiring/*_tests.rs (tests)
```

Reuse before add: `lease::take` as is; `plan_poll`'s pattern for the planner; `map_observation`/`plan_poll` for state (not re-mapped); `stop_live`, `copy_in_use`, `forget_chantier`, `raise_cap`; `launch_machine` for every launch (one path); `launch_gate`'s `launch_exists`/`phase_changed` as the idempotence; `scope::project_input()`, `Flights`, `to_log`; `ForgeKind::Review` read as in `ended_state`; the review locator parse of `agents_end.rs` if it already splits `owner/repo#n`. **No new dependency, no `Cargo.toml` edit, no new thread** (the serve idle test documents the thread set: `session` and `refresh` are reused).

Dependency rules: `reconcile.rs` and the new `session.rs` items use `anvil_agents` types only; the wiring depends on them; nothing imports `crates/cli`. `make graph` not needed (stated in the PR body).

## 2. Pure / effect split

| Pure (`crates/agents`, table tests) | Effect (`crates/cli`) |
|---|---|
| `lifecycle`, `counts_toward_cap`, `session_fenced`, `observation_since` | read `Rec`, the `read-at` file, the lease state, the tool list |
| `owed`, `owed_launch`, `class_of`, `backoff_ms`, `StoredRefusal::valid_for` | store `launch_refused_*` (M-3 under the lock) |
| `plan_reconcile(&Facts) -> Vec<Action>` | execute each `Action`, re-reading its subject |
| `resume_sessions`, `prerequisite`, `decision_check`, `other_actions` guard | load dependencies, items, records; descriptors |
| `LaunchError::Unconfirmed` is data | the outcome table of `launch_of`: write `lost`, undo, keep the lease |

`plan_reconcile` is the `plan_poll` pattern: a function of facts, no clock (`Facts.now`), no store. `Action` has no variant that appends a W entry (INV-A5, RG-216-12 by construction; the property test generates facts and checks the variants emitted).

### 2.1 Types and signatures

```rust
// session.rs
pub enum Lifecycle { Reserved, Running, Ended(EndedAs), Lost, Released }
pub enum EndedAs { Stopped, NotFound }
pub struct SessionFacts { pub released: bool, pub lost: bool, pub adopted: bool, pub ended_by_pilot: bool, pub has_tool_ref: bool, pub state: Option<State> }
pub fn lifecycle(f: &SessionFacts) -> Lifecycle;              // RG-216-1 table, first match wins
impl Lifecycle { pub fn live(self) -> bool; pub fn counts_toward_cap(self) -> bool; pub fn as_str(self) -> &'static str }
pub fn session_fenced(item: Option<&Chantier>, attempt: Option<u32>, released: bool) -> bool;   // RG-216-2, wraps chantier::fenced
pub const D_OBSERVE_SECS: u64 = 300;
pub fn observation_since(read_at: Option<u64>, earliest_running: Option<u64>, now: u64) -> Option<u64>;  // max(), F-5

// reconcile.rs
pub fn owed(c: &Chantier, holders: &[Option<u32>]) -> Option<u32>;                 // RG-216-3
pub enum Class { Transient, Terminal }
pub fn class_of(id: &str) -> Class;                                                // closed table, default Terminal
pub fn backoff_ms(tries: u32) -> u64;                                              // min(10_000 * 2^(n-1), 300_000), no overflow
pub struct StoredRefusal { pub id: String, pub message: String, pub at: u64, pub attempt: u32, pub tries: u32,
                           pub not_before: Option<u64>, pub cause: String }
impl StoredRefusal { pub fn valid_for(&self, current: u32, holders: &[Option<u32>]) -> bool;   // RG-216-6 validity
                     pub fn next(prev: Option<&StoredRefusal>, id, msg, attempt, now, cause) -> StoredRefusal; }  // tries, not_before
pub struct Facts { pub now: u64, pub caller: Caller, pub read_ok: bool, pub items: Vec<ItemFacts>, pub sessions: Vec<SessionRow> }
pub enum Caller { Pilot, System }
pub enum Action { MarkLost { session, why }, Adopt { session, tool_ref }, StopFenced { session },
                  Launch { chantier, attempt }, Warn { chantier, id }, MergedOutside { chantier } }
pub fn plan_reconcile(f: &Facts) -> Vec<Action>;                                   // RG-216-7, order 1..5, deterministic
pub enum Held { Free, Live, Lost(String) }
pub fn resume_sessions(records: &[HeldRec]) -> Held;                               // RG-216-23; HeldRec { id, attempt, lifecycle }
pub enum Prereq { Finished, Open, Abandoned, NotStarted }
pub fn prerequisite(dep: Option<&Chantier>) -> Prereq;                             // RG-216-22
pub enum DecisionCheck { Ok, Missing, Unexpected }
pub fn decision_check(c: &Chantier, pointer: &str, pointer_open: bool) -> DecisionCheck;      // F-4
pub fn resume_guard(item: Option<&Chantier>, records: &[HeldRec]) -> Result<(), &'static str>; // reasons of RG-216-25; shared with S-A3

// machine.rs
pub fn owed_launch(c: &Chantier, name: &str, story: Option<&str>) -> Option<Launch>;           // RG-216-4, history[attempt-1]
// launcher.rs
pub enum LaunchError { Refused(String), Untrusted, Other(String), Unconfirmed(String) }
// chantier.rs (S-A1 file)
PilotEvent::Resume { note, cites, held: Held }    // apply: Lost(id) -> session_lost after the table cell; Live -> idle=false
```

`Held` is computed by the wiring from the records and passed to `apply`, so the S-A1 order (replay, live, `rev_stale`, table, specifics) is kept and a stale `rev` still wins over `session_lost`. `decide_in(.., idle: bool, ..)` keeps its signature (`idle = matches!(held, Held::Free)` inside `apply`), so no S-A1 test file changes.

`Rec` gains `lost: bool`, `lost_at: Option<u64>`, `lost_why: String`, `adopted: bool`, `started_at: Option<u64>`; one helper `Rec::lifecycle(&self) -> Lifecycle` builds `SessionFacts` (single reader of the facts; `released` is part of it).

## 3. Stored facts (all text fields on existing records; absent = false/empty)

| Record | Field | Written by | Read by |
|---|---|---|---|
| session | `lost` (`"1"`), `lost_at` (ms), `lost_why` (`launcher_died`, `no_reference`, `timed_out`, `declared`) | the launching process on `Unconfirmed`; the reconciler on a free lease; `declare-lost` | `lifecycle`, `session.list` |
| session | `adopted` (`"1"`) | `adopt_if_lost` (a session that acts) | `lifecycle` row 5 |
| session | `tool_ref` (existing) | `started`; `Adopt` (by name); `declare-ended` (when found) | everything |
| session | `stopped_by` gains `system` | `stop_live` | `passes_of` (F-8) |
| work item | `launch_refused_{id,message,at,attempt,tries,not_before,cause}` | `store_refusal` (drivers only) | `show`, `list`, `plan_reconcile` facts |
| device file | `sessions/<id>.lease` (empty, `flock`) | `launch_of` (taken in `reserve`) | reconcile, `adopt_if_lost` |
| device file | `sessions/read-at` (existing) | `poll_once` on a good read | `observation_since` |

Derived, never stored: lifecycle, `fenced`, `owed`, `launch_refused` validity, `merged_outside`, `observation`. `declare-lost`/`declare-ended` write no history entry and do not grow `rev` (SD-6): they touch only session fields.

Work item writes go through `record(CAT, key, fields)` upserts (the pattern `raise_cap` uses), so `Chantier::fields()` rewrites by decide/submit never clear `launch_refused_*`; validity is derived (attempt and holders), not cleaned (RG-216-6 counterexample).

## 4. Sequences

### 4.1 Reconcile (`agents.reconcile {chantier?, project?}`)

```
call (pilot: CLI/MCP/GUI; system: serve)  -- a session caller: not_pilot_action
 1. scope: the work items to consider (filter chantier/project; all live items otherwise)
 2. facts, no lock:
      records = recs(); items = load() each live item; refusals = Stored.launch_refused
      read_at(data), earliest running started_at -> observation_since
      read = launcher.read(T_READ) ONLY when a Lost record or a Running record without tool_ref exists (D-1); else read_ok = true
      reserved = records with lifecycle Reserved -> lease::take(path) each (try); guards kept in a Vec until the end (4.2)
      forge: Review read only when caller == Pilot or the start run (D-3)
 3. plan_reconcile(&Facts) -> Vec<Action>           -- pure
 4. execute in order; each action:
      lock(data); re-read its subject; drop it silently if its precondition no longer holds; apply; unlock
      MarkLost     still Reserved (no tool_ref, not adopted, not lost) and its guard is ours  -> lost=1, lost_at, lost_why=launcher_died
      Adopt        still Lost / Running-without-ref                                           -> tool_ref, lost cleared   (no state: F-9)
      StopFenced   still Running, fenced, referenced, state Inactive, !copy_in_use            -> stop_live (stopped_by system)
      Launch       (outside the lock, as the driver does) launch_machine(owed_launch values, Some(attempt))
                   Ok -> launched; launch_exists | phase_changed -> nothing; session_lost-from-Unconfirmed -> lost;
                   other Err -> store_refusal() + refused[]; at most ONE Launch per run (D-2)
      Warn / MergedOutside: report only
 5. drop the guards; return the report (lists always present)
```

A pilot caller sets `retry_terminal` (SD-4): the planner emits `Launch` for a stored terminal refusal; each call is one attempt, no loop. The system caller never does. The start run is `caller: System` with a flag `first` that enables the forge read only (no other effect).

### 4.2 Launch lease and the launch outcome (`launch_of`)

```
launch_of(ask)                                   -- one path: hand, post-decision driver, reconciler
  card, role, quota gate, caller, sandbox, base_of        -- as today, nothing written
  prerequisites (4.6)                                      -- NEW, before any write, for work-item launches only
  id = s-<hex>, token
  reserve():  lock(data)                                   -- L1
      gate (launch_allowed, launch_exists, session_lost NEW), cap, escalation (may refuse, writes nothing but raise_cap)
      lease = lease::take(lease_path(id))                  -- L0, try-only, taken HERE, just before the record write (D-5)
      apply(record with attempt, phase, round, started_at) -- the Reserved record exists only with its lease held
      return (.., lease)                                   -- data lock released at the end of reserve
  make_copy -> Err: undo (record delete first, F-10; remove copy, dir, lease file) -> copy_failed
  marker write (`launching = "1"`, PD-11) -> Err: undo ; drop(lease) -> launch_failed, launcher NOT called
  launcher.launch(spec)                                    -- no lock held, lease held; a panic here unwinds and frees the lease
     Ok(ref)            started(): tool_ref write ; drop(lease)                      -> Running
     Err(Other|Refused) undo ; drop(lease)                                           -> record gone, key free
     Err(Untrusted)     undo ; drop(lease)
     Err(Unconfirmed)   mark_lost(no_reference | timed_out) ; drop(lease)           -> Lost, copy and sessions/<id>/ kept
  return value: started | launch_failed | launch_refused | repo_not_trusted | session_lost (field `session`)
```

Why the lease is taken in `reserve` and not before it (D-5): every refusal (`session_cap_reached` retried each backoff step, `story_blocked`, `escalation_exhausted`) happens before the write, so no lease file is created for a launch that writes nothing; no orphan `.lease` files accumulate. The invariant is the same as the specs' ("a `Reserved` record is visible only while its lease is held"): the take happens under the data lock, immediately before the `apply` that creates the record. `Taken` is a local of `launch_of`, so unwinding (the F-STORE `SimCrash`) releases it. The lease file is removed by `undo` and by `release_session` (end pass); otherwise left (a free lock file is inert; `ponytail:` comment: one device only, a free `flock` means its holder exited, RA-T6).

`Err(TakeError)` at the take: refused `launch_failed` (transient), nothing written.

### 4.3 Lost, adoption, never delete (RG-216-14, 15)

- `Lost` is written only by (a) the launching process after `Unconfirmed` (it holds the lease), (b) the reconciler for a `Reserved` record whose lease it took **and** that is still `Reserved` after the re-read under the lock, (c) `declare-lost`. Never by the poll, never by a clock.
- Adoption by name: one list read per run (4.1 step 2). `found_by_name` = an observation whose `name == tool_name(rec.id)` (`LaunchSpec.name`). `ReadError` gives `read_ok = false`: no `Adopt`, nothing changes (an unread list is never "not found"). A `Lost` record found at an older attempt is adopted the same (PD-3); being fenced it is then stopped at idle (4.5).
- Adoption by acting: `adopt_if_lost(ctx, &rec) -> Rec` is the first call of `submit_by` (and of the S-A4/S-A6 session actions later), **before** `session_fence`. It takes the data lock (L1), re-reads the record, and for `Lost` (or `Reserved` with a free lease: `lease::take` try, L1 then L0 as the launcher does) writes `adopted = 1` and clears `lost`; it releases the lock and returns the refreshed `Rec`. `submit_by`'s existing M-3 re-read under its own lock then sees the adopted record. `Ended` and `Released` are not adopted (S4 step 5). `Reserved` with a held lease is already live: nothing to do.
- A lost session counts toward the cap (`state_now` of a ref-less record is `Unknown`, which `live()` counts: the cap code in `reserve` is **unchanged**; a pure test pins `Lifecycle::counts_toward_cap` equal to `state_now(..).live()` over generated facts, so there is one definition in effect).

### 4.4 Observation unavailable, `declare-lost`, `declare-ended` (RG-216-17..19)

- `observation_since` is computed from the `read-at` file and the records, at read time (`session.list`, `reconcile` report, the two declares). It needs no new stored fact and no poll change.
- `declare-lost {id, confirm}` (`pilot_only`, `mutating`): `confirm` must be boolean `true` (`confirmation_required`); under L1 re-read; the record must be `Running` and `observation_since(..)` `Some` (else `session_not_live` / `observation_available`); write `lost=1, lost_at, lost_why=declared`; output `{id, lifecycle: "lost", since}`.
- `declare-ended {id, confirm}` (`pilot_only`, `mutating`): record must be `Lost` (`session_not_lost`). One list read (outside L1). Found with a reference: `launcher.stop(ref)` via `stop_live` (it checks `copy_in_use` and writes `state=stopped, stopped_by=pilot`); `Err` gives `stop_failed` and the record stays `Lost` (nothing written before the result is known). Found without a reference in the item (ref-less found by name): write `tool_ref`, then stop the same way. Not found in a readable list: under L1 write `state = not_found`, `ended_by_pilot = 1`, clear `lost`. A ref-less record has no tool reference, and rows 2 and 3 of RG-216-1 need one, so the record would stay `Lost`: D-6 adds the stored fact `ended_by_pilot` and rows 2, 3 read `(has_tool_ref or ended_by_pilot)`; `SessionFacts` gains `ended_by_pilot: bool`. List unreadable: ended as `NotFound`, `found: "unknown"` (O-1). Output as RG-216-19, `reconcile: "due"` only when `owed` is `Some` afterwards (F-3).
- Both gestures run through the normal presence-gated pilot route (`pilot_only` descriptor, like `TIER_SET`); `[PILOT]` signs the two descriptors in the contract.

### 4.5 Fenced sessions stopped at idle (RG-216-21)

The poll already writes `state` every 10 s. The planner row reads `Running`, `fenced`, referenced, stored `state == Inactive` (fresh: `state_now` with `read_at`), `!copy_in_use`. The executor calls `stop_live` (the existing function): the copy check, the tool stop, `state = stopped`, `stopped_by = system` (derived from `Principal::Agent { session: None }`; a pilot-run reconcile writes `pilot`). No kill; an `Active` or `WaitingPermission` session finishes its turn.

### 4.6 Prerequisites in `launch_of` (RG-216-22)

Moved from `session_launch` to the top of `launch_of`, for work-item launches only (`ask.setup`, orchestrator, triage and `story-<hex>` skip it as today). Steps: `epic_list` (as `session_launch` does today) gives the `after` ids of the work item's epic row; each id that is a story of the epic (others ignored, as today) is loaded with `load_of`; `prerequisite(dep)` per dependency in epic order; the first not `Finished` refuses `story_blocked` (terminal), field `chantier`, message "<item> is after <dep> (<state>)", cause `prerequisite_open|_abandoned|_not_started` carried in the error data and copied to `launch_refused.cause`. `open_before` is deleted with its tests (F-11). The check is before `reserve`, so it writes nothing.

### 4.7 Stored refusal (`store_refusal`, RG-216-6)

Called by `launch_next` and by the reconciler executor on a refusal that is not `launch_exists | phase_changed | phase_waiting | chantier_ended`. Under L1: `load` the item, drop silently if `rec.attempt() != attempt` (superseded) or a record now holds the attempt; compute `StoredRefusal::next(prev, ..)` (tries, `not_before = at + backoff_ms(tries)` for a transient class); upsert the seven fields. No history entry, no `rev` change. A hand launch never stores. `show` and `list` serve it only while `valid_for(current attempt, holders)`.

### 4.8 `resume` (RG-216-23) and the S-A1 `idle`

`decide_write` replaces `idle` by `held = resume_sessions(records of this item and scope, non-released)`: any `Lost` gives `Held::Lost(id)`; any `Live` of the current attempt gives `Held::Live`; else `Free`. `apply` refuses `session_lost` (field `session`) after the table cell and before the specifics, and treats `Live` as the S-A1 "in progress: resume needs every session ended". `resume` accepted with no record at all (the S-A1 "at least one non-released record" condition is removed: its test is rewritten, an old test is not authority). `extend_cap` unchanged.

### 4.9 Serve wiring (PD-5, RG-216-8)

`refresh.rs`: a helper `reconcile(path, modules, first: bool) -> Option<String>` next to `poll_sessions` (same shape: open the store, find the action, `call::call(.., Author::System)`, return the error text), wrapped in `FLIGHTS.joined("agents.reconcile", <store path>, ..)`.
- **Start.** In the `refresh` thread: `recover(..)` then `reconcile(.., first = true)`, then the `wake` loop. "Before serving" is read as before the loops, not before the listener accepts (PD-5): a 68 s launch would otherwise hold the interface. A panic is contained by `catch_unwind` as in the poll thread.
- **Tick.** In the `session` thread: after `poll_sessions`, `reconcile(.., first = false)` through the same `FLIGHTS` key; the error text goes through `to_log` (logged once until it changes). The two entry points share the flight, so a start run and the first tick are one run. A launch stalls the `session` thread (F-13); mitigated by D-2.
- No new thread (the idle test's documented thread set is unchanged: `session`, `refresh`).
- Tests (in `refresh.rs`): one flight for two simultaneous system calls (closure, as the existing `Flight` tests); an error logged once; the start run called once before the first `wake` (a `tick`-style seam with closures, no real store).

## 5. Locks and ordering

Three levels, one rule: **the lease (L0) is only ever `try`-locked, never waited on; so lease-then-data and data-then-lease cannot deadlock.**

| Level | What | Taken by | Waits? |
|---|---|---|---|
| L0 | `sessions/<id>.lease` (`flock`, `lease::take`) | the launching process (in `reserve`, held to the end of `launch_of`); the reconciler for each `Reserved` record (held to the end of the run); `adopt_if_lost` (short, under L1) | never: `Busy` is an answer |
| L1 | `sessions.lock` (`agents_session::lock`, exclusive, not re-entrant, **kept**) | `reserve`, `decide_write`, `transition`, `submit_by` step 2, `forget_chantier`, and now: each reconcile action, `store_refusal`, `declare-*`, `adopt_if_lost` | yes (as today) |
| store | one `apply` per write | under L1 for the work item; session field upserts (`started`, poll writes) are unlocked single-field upserts as today | n/a |

- **With S-A1's fence and M-3.** `session_fence` is checked outside L1 in step 1 of `submit_by` (early answer) and again under L1 on a record re-read (authoritative, M-3). `adopt_if_lost` runs before step 1's fence and writes under its own short L1; it does not hold L1 across the fence, so the M-3 re-read inside the submit's L1 sees the adopted record. A fence by attempt is unchanged: a lost session of an older attempt that acts becomes `Running` and is then refused `session_fenced` (RG-216-15), exactly the spec order.
- **Reconcile never holds L1 across a tool call.** Facts are gathered without L1; each action takes L1 for its re-read and write only; `Launch` runs outside L1 (the driver's rule: a launch takes the lock itself in `reserve`); `StopFenced` calls the tool inside `stop_live` without L1 (the existing function does not take it).
- **Same-process conflicts.** Two `File` handles of one process conflict under `flock`, so an in-process slow-launch test sees `Busy` (4.2). A lease guard held by a reconcile run and an `adopt_if_lost` in the same process would conflict too: `adopt_if_lost` treats `Busy` as "launcher alive" and does nothing; it is only reached from a session's own action, never from inside a reconcile run.
- **Two drivers of one attempt** (gesture or post-decision driver against the reconciler, or two `serve` processes): both reach `reserve`; L1 serialises; the second sees `launch_exists` (`mine().any(attempt == Some(cur))`) and returns nothing to do. No second record can be written (INV-A1, INV-A8).
- **Pre-existing, not solved here.** The poll's unlocked `state` upsert may overwrite a `stopped` written a moment earlier by a read taken before the stop (a window of one read); the next poll corrects it (`not_found`). `lost` and `adopted` are separate fields, so the poll can never clobber them.

## 6. Crash points and recovery

| Crash after | Persisted | Recovery |
|---|---|---|
| decision `apply`, before the driver (seam `decided`) | entry; no record | `owed` Some; next reconcile launches once (scenario 3) |
| lease taken, before the record `apply` | lease file only (inert) | nothing; no record, no holder |
| record `apply` (Reserved), before `make_copy` / during it | `Reserved`, no marker, free lease, partial copy | reconcile: `UndoReserved` (nothing started, PD-11); owed launch retried by the usual rules |
| `make_copy` done, before the marker | `Reserved`, no marker, free lease, copy | same row |
| marker written, before `launcher.launch` | `Reserved`, marker, free lease, copy | reconcile: `MarkLost launcher_died`; owed launch of that attempt is `session_lost` (terminal); pilot `declare-ended` (not found, `Ended(NotFound)`) then `resume`; no second automatic launch |
| inside `launcher.launch` (tool spawned) (F-STORE `CrashBeforeLaunch`; real: SIGKILL) | `Reserved`, marker, free lease; a session may run | `Lost`; each reconcile looks `an-<id>` up: found -> `Running` with `tool_ref` (one session); never found -> pilot decides |
| `launch` returned `Ok`, before `started` | same | same (found by name, the ref filled) |
| `started` written, lease still held | `Running` | none needed |
| `Unconfirmed`, before the `lost` write | `Reserved`, free lease | as the row above (the launcher died in the window) |
| `undo`: record deleted, copy not removed (F-10 order) | orphan worktree/branch | inert; no record, no false `lost`; owed launch retried |
| `store_refusal` write cut | nothing or a full field set (one `apply`) | next reconcile refuses again, `tries` +1 |
| reconcile killed between actions | each action is one write, re-read first | next run replans from facts; no half action |
| `declare-ended`: tool stopped, state write cut | tool stopped, record `Lost` | pilot repeats: found no/stopped, ended |
| `serve` killed during a launch (R3) | as the `launch` rows | the start run is the recovery; `show`/`list` served meanwhile |

## 7. Adapter outcome `Unconfirmed` (RG-216-14)

`claude_code.rs::launch`: `Ran::Done{ok:true}` with neither name lookup nor stdout reference, and `Ran::TimedOut`, return `Unconfirmed(msg)`; `SpawnFailed` stays `Other`; non-zero exit stays `launch_failure` (`Untrusted`/`Refused`). `resume` keeps `Other` (out of scope). The exhaustive matches are `tool_ref_error` (`agents_session.rs`) and `resume_error` (`agents_wake.rs`, one arm: `resume_failed`). `SimLauncher` is untouched (it never returns the variant); the F-STORE `FaultyLauncher::LaunchErrStarted` returns `Unconfirmed` (test-support edit, tests-first stage). The adapter test uses a shell-script executable (`ClaudeCode` built on its binary path) in a temp dir, with a test-sized launch timeout. `Ran::TimedOut` already kills the process group (existing test `a_timeout_kills_the_grandchild_too`): a session the tool started detached is not ours to kill, hence `Unconfirmed`.

## 8. Contract outline: `docs/contract/ST-216.md` (proposed, signature pending; add-only)

Mirrors ST-208's file: a header; then per heading:
1. **Error ids added**: `session_lost {session}`, `confirmation_required`, `observation_available`, `session_not_lost`; ids reused with a new reach: `launch_failed`, `repo_not_trusted`, `launch_refused`, `story_blocked` (now also from every launch, with a `cause`), `stop_failed`, `session_not_live`, `not_pilot_action`, `pilot_only`. Stated once: the `launch_refused` **error id** (tool refusal) and the new `launch_refused` **field** are different things in different actions.
2. **Actions added**: `agents.reconcile {chantier?, project?}` (report shape), `agents.session.declare-lost {id, confirm}`, `agents.session.declare-ended {id, confirm}` (`pilot_only`, presence-gated).
3. **Outputs added (add-only)**: `session.list` rows (`lifecycle`, `ended_as`, `observation`, `observation_since`, `fenced`, `attempt`, `lost_since`, `other_actions[{action, label, enabled, reason, expects}]`) with the closed value sets and the XR-13 mapping for C; `chantier.list` and `show`: `pr`, `launch_refused {id, class, message, at, attempt, tries, not_before, cause}`; `show`: `warnings`, `merged_outside`.
4. **Stored facts added**: session `lost`, `lost_at`, `lost_why`, `adopted`, `ended_by_pilot`; `stopped_by = system`; work item `launch_refused_*`; device file `sessions/<id>.lease`.
5. **Adapter**: `LaunchError::Unconfirmed` and when it is returned.
6. **Classes and constants**: the class table with the F-1 row; `D_OBSERVE_SECS = 300`; backoff `min(10 s * 2^(tries-1), 5 min)`; at most one launch per reconcile run (D-2); `session_lost` is terminal (PD-6).
7. **Rules in short (wire-visible)**: lease semantics; lost is never deleted; declare gestures write no history and keep `rev`; `resume` accepted with no session ever run and refused `session_lost`; prerequisites on every work-item launch (the F-11 behaviour change); `merged_outside` shown, never acted on.
8. **Deployment step** (F-12): deploy with no live session; the first reconcile launches for every in-progress item with no record of the current attempt.
9. **Invariants and `cycle.law`**: S rows (below); INV-A1, INV-A5, INV-A8 tags.
10. **Sign-off table and stops**: stop 1 (Full zones, authorization and presence, contract), stop 3 (contract rows), stops 4 and 5; PD-1..PD-8 and D-n marked as decided or open.

`laws/cycle.law` (S-A1 holds `TR-04` and the W header only): add `\transition TR-05 "Life of a session"` over `Lifecycle` with the allowed moves `Reserved -> Running`, `Reserved -> Lost`, `Reserved -> Ended` (undo is a delete, not a state), `Running -> Lost`, `Running -> Ended`, `Lost -> Running`, `Lost -> Ended`, no move out of `Ended`/`Released`; `\refusal` for `session_lost` and `session_fenced` on a lost session of another attempt; INV titles for A1, A5, A8. The exact entity binding of `Lifecycle` against the code is confirmed at skeleton time, as ST-208 did; `law compile --check` clean; `Vacuous` until S-A5 PR 1, stated as in S-A1.

## 9. Zones (Full / Std / Gen per exact file)

`scripts/full-paths.toml` lists (always Full): `crates/agents/src/{chantier,machine,launcher,session}.rs`, `crates/cli/src/wiring/{agents_session,agents_chantier,agents_wake}.rs`. Every file not listed in the story's `zones.toml` is **Full** (the ST-208 rule: "a file not listed gets Full"), so a glob cannot lower a Full default. Proposal for `zones.toml` [PILOT: zone lowering]:

| File | Zone | Reason |
|---|---|---|
| `crates/agents/src/{chantier,machine,launcher,session}.rs` | Full (list) | executor, authorization, lifecycle |
| `crates/cli/src/wiring/{agents_session,agents_chantier,agents_wake}.rs` | Full (list) | launch path, the lock, the fence |
| `crates/agents/src/reconcile.rs` (new) | Full (omission, kept) | the planner and the class table decide what Anvil launches and retries |
| `crates/cli/src/wiring/agents_reconcile.rs` (new), `agents_end.rs`, `agents.rs` | Full (omission, kept) | executor of the plan; end releases copies; dispatch |
| `crates/agents/src/{lease,resource}.rs`, `adapters/claude_code.rs`, `lib.rs` | Full (omission, kept) | the lease, copy release verdict, the tool adapter |
| `crates/cli/src/serve/refresh.rs` | Full (omission, kept) | decides when system actions run; no lowering proposed |
| `laws/cycle.law`, `laws/cycle.spec` | Full (omission, kept) | the cycle's own law |
| `*_tests.rs`, `crates/agents/tests/*.rs` (incl. `common/mvp_fault_launcher.rs`), `crates/cli/tests/*` | Full (omission) | the tests are the specification of the zone |
| `crates/agents/src/refusal.rs` | Std | add-only id constants, contract rows signed in `ST-216.md` (as ST-208) |
| `docs/**` (contract, glossary), `AGENTS.md` (untouched here) | Gen | documents |

`zones.toml` therefore lists `Std = ["crates/agents/src/refusal.rs"]` and `Gen = ["docs/**"]`; nothing else. No file of the story is lowered below its default; no UI file is touched (C reads the new fields). Consequence: Full zones, so the Opus review pass and the pilot stops before merge.

## 10. Assumptions A-1..A-7: dependence and verification

| A | Design depends on it? | Checked against the S-A1 branch | Delta / verification at skeleton time |
|---|---|---|---|
| A-1 `launch_gate` order | yes (where `session_lost` goes) | **differs**: real order is `expected` check (`phase_changed`), then `launch_allowed`, then `launch_exists` by attempt; the cap check is in `reserve`, after the gate | `session_lost` goes after `launch_exists` in the gate (before the cap in `reserve`) as designed; plan states the real order; a wiring test asserts `launch_exists` wins over `session_lost` |
| A-2 `decide_write` gives `idle: bool` | yes (`held`) | **confirmed** (`idle` l.1840, `PilotEvent::Resume { idle }`, `decide_in(.., idle, ..)`) | `Resume { held }`; `apply` maps to `idle`; S-A1's resume tests are rewritten, none bent |
| A-3 F-STORE `plant` has no repo path | yes (live test only) | **confirmed** (`REPO = "/anvil-fixture/app"`, `plant`, `plant_sim`) | live test needs an items-only plant (planted sessions carry fake copies and refs): a test-support addition in the tests-first stage, not production code |
| A-4 `cycle.law` S rows | yes (law task) | **resolved**: `laws/cycle.law` holds `TR-04` and the W header only (946 bytes) | S-A2 adds the S rows (section 8); compile check is the verification |
| A-5 "decision item report" | partly | not a defined artifact | read as decide output plus `show.launch_refused` plus `show.warnings`; unchanged |
| A-6 `Author::System` is `Principal::Agent { session: None }` | yes (caller class, `stopped_by`) | **confirmed** (`principal_of`, `call.rs` l.36). Caveat: an agent calling with no `ANVIL_SESSION` has the same principal as the system | acceptable: the system class can only retry transient launches and never writes a gesture; the three pilot gestures are `pilot_only` |
| A-7 locator `owner/repo#n` | yes (`pr`) | not read in code beyond `REVIEW_AT = "acme/app#7"` | reuse the `agents_end.rs` locator splitter when it exists (verify at skeleton time); else a 3-line `rsplit_once('#')` with digits check; rows of RG-216-26 pin it |

Further facts relied on and checked: `Fx` builds `Agents` with `with_launcher(sim)` and `with_data(dir)` (the lease lives under that dir); `Agents<R>` is not `Sync` in tests (`RefCell` seam), hence F-7; the F-STORE launcher lives in `crates/agents/tests/common/`, so the wiring tests include it with `#[path = "../../../agents/tests/common/mvp_fault_launcher.rs"]` (test-support task); `SqliteStore` is opened per fixture, a sibling `Agents` on the same dir opens its own handle (verify the second open at skeleton time).

## 11. Design deltas from the specs (kept intent) and open items

| Id | Delta | Spec rule | Pilot |
|---|---|---|---|
| D-1 | The list is read once per run **only** when a `Lost` or ref-less `Running` record exists; the poll already reads every 10 s and owns `read-at` | RG-216-8 step 1 | no |
| D-2 | At most one `Launch` per run (F-13) | RG-216-8 | [PILOT] spec line |
| D-3 | Forge read only for a pilot caller and the start run (F-14) | RG-216-27 | [PILOT] spec line |
| D-4 | `Adopt` writes only `tool_ref` and clears `lost` (F-9) | RG-216-15 | no |
| D-5 | Lease taken inside `reserve`, under the data lock, just before the record write | RG-216-13 | no |
| D-6 | A stored `ended_by_pilot` fact so that a ref-less `lost` record declared ended is `Ended` (rows 2, 3 of RG-216-1 require a tool reference) | RG-216-1, 19 | no (contract row) |
| D-7 | `Held` replaces `idle` in `PilotEvent::Resume`; `session_lost` after the table cell, `rev_stale` still first | RG-216-23 | no |
| D-8 | `passes_of` treats `stopped_by = system` like `pilot` (F-8) | RG-216-21 | no |
| PD-8 | `launch_refused` (non-zero exit) is transient (F-1) | RG-216-5, SD-2 | [PILOT] |
| PD-1..PD-7 | as the specs recommend (backoff by `not_before`; stop at idle; adopt a found `lost` of another attempt; one paid live run; reconcile on the `refresh` thread; `session_lost` terminal; pilot reconcile retries terminal) | | [PILOT] |

## 12. What the plan must still settle

- Task order across the single PR (size L, none above L): pure first (`session.rs` lifecycle, `reconcile.rs`, `machine.rs`, adapter `Unconfirmed`), then wiring (launch path and lease, executor, declares, serve), then contract/law/live test; red tests by the story session (including the F-STORE `Unconfirmed` edit, the `decided` seam, the `#[path]` include, the sibling-`Agents` hook launcher), a fresh Haiku coder for green, `git diff --name-only` guard for test files on return (AGENTS.md "Agents and tokens").
- The live test scratch repository: items-only plant at a path (A-3), the `ANVIL_LIVE_PAID=1` guard, the evidence block in `07_review.md`.
- Wrong cases to try per test (mutation is suspended during sprint v4.1): listed per test in the PR body.
- Whether `observation_since` and the lifecycle should also feed `shown` for the `silent` word (no: unchanged, RG-216-24).

## 13. Changes from the devil's advocate (phase 5; the design holds, these are local)

- **DA-1** `StoredRefusal::valid_for(current, holders, any_lost)`: a stored `session_lost` is invalid when no non-released record of the item is `Lost`. Derived, no write; section 4.7 and the crash table are unchanged.
- **DA-3** `PilotEvent::Resume { held }` (section 2.1, 4.8) lands in one task with `decide_write` (T-9); the earlier task adds only the pure `Held` and `resume_sessions`. Every task boundary compiles (stated plan rule).
- **DA-4** one `cfg(test)` seam `launched` between `launcher.launch` and `started` in `launch_of` (the `CrashAfterLaunch` fault of the F-STORE helper); the crash table row "`launch` returned `Ok`, before `started`" gets its test.
- **DA-5** executor (section 4.1): the one-launch-per-run slot is taken only by a launch that reached the tool (`started` or `Unconfirmed`); other results continue with the next planned `Launch`. The planner is unchanged.
- **DA-7** a `cfg(test)` barrier seam in `reserve` (after `launch_gate`, before the record write), same mechanism as the `decided` seam.
- **DA-8** `declare-ended` (section 4.4) also accepts a `Running` record with no tool reference that the list does not show.
- **DA-10** `resume_guard` calls `Chantier::decide_in("resume")` for the phase part; no second W table.
- **DA-12** resolved, PD-11 accepted (RA-S2 amended): `Rec` gains a text field `launching` (`"0"` at the reserve, `"1"` written under the lock just before `launcher.launch`, the call only if the write succeeds); `Reserved` with a free lease is `MarkLost` with the marker and `UndoReserved` without; a record with no `launching` field (older) decodes as marker present.
- **DA-21** `session.rs` gains `not_found_is_final(started_at, now)` (`D_LISTING_GRACE_SECS = 60`), read by `poll_once` before it stores `NotFound`.
