# Functional specifications: ST-208 (S-A1) Bound transitions

## Traceability

- Source: `01_story.md` (AC-1..AC-26, PD-1..PD-4, questions 1..7); framing `cycle/03-requirements.md` (RA-T1..T8, RA-W1, RA-W3, RA-E4, RA-S4, RA-S6, RA-B5, INV-A2, A4, A9, scenarios 4, 5, 6, 13, 14, 15, 17) and `cycle/04-architecture.md` §2 and §3, which are the normative text: these rules derive from them and add nothing that contradicts them. `cross-review-ab.md` (AB-02, AB-04, AB-12, AB-14, Q-B1). ST-199: `RG-ST199-1..14` and `docs/contract/ST-199.md` (`CANON`, caller duties 1..5; read at `origin/story/st-199-line-map`, not yet on `main`).
- Rule ids: `RG-208-n`. Status: DRAFT v1. Where the framing makes no decision and a rule needs one, the item is marked **OPEN** with a recommendation (index in "Open items"); a rule that depends on an OPEN item states the recommended reading and names it. The seven pilot questions of `01_story.md` are O-1..O-7; O-8..O-17 are new.
- Existing code read: `crates/agents/src/{chantier,machine,refusal,precheck}.rs`; `crates/cli/src/wiring/agents_chantier.rs` (`decide_write` l.1441, `submit_by` l.1703, `check_submit` l.1727, `added_lines` l.1234, `launch_gate` l.1907, `merge_gate_in` l.2010), `agents_session.rs` (`Rec` l.303, `caller` l.492), `agents_end.rs` (`end_run` l.513, `close_merged` l.774), `agents_exec.rs` l.228.
- Test vocabulary as in the story: "pure" = `crates/agents`, no store; "wiring" = `crates/cli` with `SimStore`, sim launcher, pinned clock, scratch Git repositories.

## Glossary

| Term | Definition |
|---|---|
| `rev` | `history.len()` of the work item (`CH`). Starts at 1 with the `created` entry. Derived, never stored. |
| attempt | `u32`, derived: the 1-based position in `history` of the latest entry whose kind is in `K = {created, validated, resumed, reopened, amended}` while `current()` is `Some`; `0` when `history` is empty or no phase is current (RG-208-3). Never reused. Display `round` (`Phase.round`) is unchanged and is not an identity. |
| pilot event | `validate`, `resume`, `back-<q>`, `reopen-<q>`, `amend`, `rebind`, `end` (by the pilot), `abandon`. |
| session event | `submit`, `task.set`, request answer; here only `submit` and the shared fence helper. |
| event key | `<expected rev>:<option>`; options `validate`, `resume`, `back-<q>`, `reopen-<q>`, `amend`, `rebind`, `end`, `abandon`. |
| submission digest | text `sha256(head ++ "\n" ++ docs)`, lowercase hex, stored on the `submitted` entry (O-9 for `docs`). |
| validated change | the patch and anchors of the latest history entry of kind `submitted` or `rebound` that carries a `patch` (RG-208-36). |
| patch | RG-208-30. anchor | RG-208-33. `CANON` | the ST-199 command, text in `docs/contract/ST-199.md`. |
| carried | `anvil_core::line_map::Carried` (`Mapped(Anchor)` or `Unmapped`). An `Err` from `LineMap` is `Unmapped` (caller duty 1). |
| M | the merge-base `git merge-base <remote target> <head>`; M0 the one stored with the validated change, M1 the current one. |

## Decisions the specs rest on (details in "Open items")

| Id | Recommendation used below |
|---|---|
| O-1 | patch, anchors and base-move diff all come from the canonical builder (`CANON`, renames on); the normalised patch text keeps `rename from`/`rename to` and drops `similarity index`. |
| O-2 | `added_lines` keeps no rename detection, built by the same function as `CANON` with a rename mode (RG-208-29, RG-208-38). |
| O-3 | Two PRs: PR 1 = RG-208-1..20, 24..26, 45, 46 (partly), 48, 51, 52; PR 2 = the rest. The plan confirms. |

---

## A. History, `rev`, attempt

**RG-208-1 Entry shape and `rev`** `@Invariant` (AC-1, RA-T1, INV-A9)
- Every accepted W transition appends at least one entry; `rev` = `history.len()`. An entry is `{at, kind, phase, by, actor, event, attempt, note?, base?, head?, merge_base?, patch?, anchors?, digest?, cites?, warnings?}`. `actor` is `pilot`, `session` or `system`; `by` is `pilot`, `system` or the session id. A refused event appends nothing and changes no field of the record (including `alert`, which only a successful pilot decision clears, as today).
- Given a record at `rev 4` / when any accepted pilot event / then `rev` is at least 5 and entries 1..4 are byte-identical. Given a refused event / then `rev` is still 4.
- Boundary: `CH::create` gives `rev 1`, one entry `created`, `by system`, `actor system`, `attempt 1`. `finish(OutsideCycle)` appends two entries (`cycle_bypassed`, `ended`), so `rev` grows by 2. Counterexample: a transition that rewrites the `at` or `kind` of an old entry (for example to add `attempt` afterwards) is a violation.

**RG-208-2 Entries appended per event** (AC-1)

| Event (accepted) | Entries appended (in order) | `attempt` of the new current phase |
|---|---|---|
| first launch (`create`) | `created` (system) | `rev` after it (1) |
| `submit`, pilot phase | `submitted` (session; `head`, `merge_base`, `patch`, `anchors`, `digest`, `warnings`) | unchanged |
| `submit`, non-pilot phase (custom cycle) | `submitted`, `validated` (by the session id, `actor session`) | `rev` after `validated`; next phase `in_progress` |
| `validate` | `validated` (pilot; `event`, `digest`; sheet: `base` as today) | `rev` after it, next phase `in_progress`; none after the last phase |
| `resume` | `resumed` (pilot; `note`, `cites`, `event`) | `rev` after it |
| `back-<q>` / `reopen-<q>` | `reopened` (pilot; `phase q`, `note`, `cites`, `event`) | `rev` after it, on phase `q` |
| `amend` | `amended` (pilot; `event`) | `rev` after it when the list is non-empty; `0` when the list is empty and every phase is validated |
| `rebind` | `rebound` (pilot; `head`, `merge_base`, `patch`, `anchors`, `event`) | unchanged |
| `end` ended | `ended` (pilot or system; `event` when pilot) | `0` |
| `end` outside cycle | `cycle_bypassed`, `ended` (the last carries `event`) | `0` |
| `abandon` | `abandoned` (pilot; `event`) | `0` |

- Each row is one test (pure for the record, wiring for `head`/`patch`). The `event` key is written on the **last** entry the transition appends (RG-208-4).

**RG-208-3 Attempt** `@Invariant` (AC-1, 04 §2 "Attempt")
- `attempt(c)`: if `c.history` is empty or `c.current()` is `None`, `0`; else the 1-based position of the last entry with kind in `K`; `0` if none.
- Given history kinds `[created, submitted, validated, submitted, resumed]` (rev 5) / then phase 2 has attempt 5. Given `[created, submitted, validated, reopened(sheet)]` / then sheet has attempt 4 and the earlier attempt 1 is not reused. Given `[created, submitted, validated, amended]` where `amended` re-adds `da` / then `da` has attempt 4 although `da`'s previous attempt was 3 (scenario 17, DA-A01).
- `submitted`, `rebound`, `law_saved`, `cycle_bypassed`, `ended`, `abandoned` never start an attempt. A record decoded with empty history has attempt 0, which no session record holds (04 §2).
- Property: over generated event sequences, `attempt` is non-decreasing while the record is live and never equals a previous attempt of a different phase state; stored `entry.attempt` (informational copy) equals `attempt(c)` at the time each entry was written.
- Counterexample: `attempt = phase.round`: `amend` re-adding `da` after one run gives round 1 again, equal to an old key.

**RG-208-4 Event key and its entry** (AC-3, RA-T3)
- A pilot event carrying `rev = n` and option `o` has key `"n:o"`; the transition stores it in `event` of the last entry it appends. Session and system events have `event` empty, except system `end` (empty).
- Literal: `validate` at rev 4 gives `event "4:validate"`; `back-code` at rev 7 gives `"7:back-code"`; `reopen sheet` at rev 9 gives `"9:reopen-sheet"`; `end` at rev 12 outside cycle gives `ended.event = "12:end"`, `cycle_bypassed.event = ""`.
- Boundary: an absent `rev` is `input_invalid`, `rev 0` against a non-empty history is `rev_stale` (RG-208-7), never accepted as "any".

**RG-208-5 Append-only** `@Invariant` (INV-A9)
- Property over generated sequences of events (valid and refused) against `Chantier`: (a) `history.len()` never decreases; (b) `history[..k]` of the old record equals `history[..k]` of the new one for `k = old.len()`; (c) a refused event leaves the record equal to the old one. Wrong case: a mutation that `pop`s or edits `last_mut()` after the fact is caught.

## B. Pilot events: `rev`, digest, replay

**RG-208-6 Order of checks for a pilot event** (AC-2, AC-3, AC-7)
1. record unknown: `chantier_unknown`. 2. `event` key already in history: replay (RG-208-9), nothing else is checked. 3. work item final: `chantier_ended`. 4. `rev` differs from the record's: `rev_stale`. 5. (state, event) pair not in the table (RG-208-11): `phase_transition_refused` (or the existing `phase_invalid` for an unknown phase, `invalid` option, bad note). 6. for `validate`, digest differs: `gesture_changed`. 7. option-specific rules (note, cycle, `extend_cap`, cites).
- Reason: a late tab learns "stale" before any table message; a replay is not refused as ended or stale.
- Counterexample: `validate` on an `in_progress` phase with a wrong digest gives `phase_transition_refused`, not `gesture_changed` (no submission to compare).

**RG-208-7 `rev_stale`** (AC-2, RA-T2, INV-A2, scenario 5, S4-V12)
- Given the record at rev 6 after a second submit / when `validate` arrives with `rev 4` / then refused `rev_stale`; the error carries `data: {rev: 6, state: <current>}` where `state` is the `show` object (current phase, its state, attempt, last entry kind). Nothing is written, no launch.
- Applies to `validate`, `resume`, `back-<q>`, `reopen-<q>`, `amend`, `rebind`, `abandon`, and `end` by the pilot.
- Boundary: `rev` equal to `history.len()` is accepted; `len-1` and `len+1` are both refused. Missing `rev` is refused `input_invalid` (field `rev`), never read as 0 (pilot signature, 2026-12-20); a negative or non-integer `rev` is `input_invalid` too; `rev 0` is the current rev only of an item whose history is empty, else `rev_stale`. The reconciler moving the item (S4-V12: a system `validated`/`ended` entry) makes the earlier `rev` stale.
- Wiring: the same through the pilot route with presence; S1-V14 rev half: a history entry grown by another tab refuses the stale validate (the `law.save` that grows it is S-A5 PR 2).
- Counterexample: refusing on `rev <` only; `rev >` is also stale.

**RG-208-8 Submission digest and `gesture_changed`** (AC-2, RA-T2, 03 §3)
- `validate` carries `digest`, **required** (pilot decision 2026-12-21, M-1 reversed): absent, empty, non-string or not 64 lowercase hex is `input_invalid`, field `digest`, nothing written; a well-formed wrong one is `gesture_changed`. It is the submission digest the pilot was shown. The record's expected digest is the `digest` of the latest `submitted` entry of the current phase. A different digest gives `gesture_changed` (existing id `CHANGED`), field `digest`. An old entry with an empty stored digest has its expected digest computed lazily (sheet: `sheet_view.digest` at `base`; other phases: `sha256(base ++ "\n")`; old entries hold the submitted head in `base`): see "Amended after DA".
- The digest is `sha256(head ++ "\n" ++ docs)`; `docs` is the sheet digest (`sheet_view.digest`) for `sheet` and empty for the other phases until S-A4 adds document digests (O-9). The current `sheet_digest` refusal is this rule for `sheet`; its field becomes `digest`.
- Given `to_validate` with `submitted.digest = d1` / when `validate` carries `d1` at the current rev / then accepted; when it carries `d2` / then `gesture_changed`, no entry. A submission with an empty head (session with no copy) has digest `sha256("\n" ++ docs)`.
- Only `validate` takes a digest; other events with a digest are `phase_invalid` as today (`other` check in `decide_write`).

**RG-208-9 Idempotent replay** (AC-3, RA-T3, scenario 4)
- Given history holding an entry with `event == "4:validate"` / when a pilot event with key `4:validate` arrives (any `rev` value in the request equal to 4) / then output `{chantier, current, rev, already: true}` where `rev` is the position of the keyed entry and `current` the current phase now (O-16); no entry, no launch, no push. For `end` and `abandon` (answer without `already`) the cleanup pass runs again and may release more or open the end question again: see the contract's replay table.
- Wiring: double `validate` (two requests, same `rev`) gives one `validated` entry and one launch (`launch_gate` called once with the attempt of the entry; the second launch would be `launch_exists`).
- Boundary (amended after DA O-4): the key is `<rev>:<option>:<sha256 of the canonical payload>` (the FULL 64-hex digest is the internal key; the first 8 hex are display only, never compared); `4:amend` with `[X]` and then `[Y]` have different keys, the second is `rev_stale` with the current state, never `already`. The same payload replayed returns the recorded outcome, no second entry. A key never recorded (a refused event) is not a replay: it is re-evaluated (and is typically `rev_stale`). Key matching is exact text equality of the whole key.
- Counterexample: replay that re-runs the effects (a second push) when the first request failed after the write.

**RG-208-10 `validated` only through a pilot event** `@Invariant` (INV-A2)
- A pilot-gated phase reaches `validated` only through `validate` whose `rev` equals the record's (RG-208-7) or, for `sheet`, the same with the cycle choice. No session, system or reconciler path writes a `validated` entry on a `pilot: true` phase. Pure test: for every generated event by a non-pilot actor, `phase.pilot && next.state == Validated` is unreachable; the law `cycle.law` states it (RG-208-51).

## C. Machine W: the complete table

**RG-208-11 Complete transition table** (AC-7, RA-W1)
Phase `p` = `current()`. Final means `end != None`. "ok" lists the resulting state; every cell not "ok" is the refusal shown.

| State \ Event | `submit` (session) | `validate` | `resume` | `back-q` / `reopen-q` | `amend` | `rebind` | `end` | `abandon` | launch |
|---|---|---|---|---|---|---|---|---|---|
| p `in_progress` | ok: `to_validate` (pilot phase) or next `in_progress` | `phase_transition_refused` | ok if idle (RG-208-13) else `phase_transition_refused` | ok if q reached, else `phase_invalid` | ok | `phase_transition_refused` | ok per `end_for` | ok | ok |
| p `to_validate` | `phase_transition_refused` | ok: p `validated` | ok: p `in_progress` | ok if q before p | ok | `phase_transition_refused` | ok per `end_for` | ok | `phase_waiting` |
| all validated | `phase_transition_refused` | `phase_transition_refused` | `phase_transition_refused` | ok for any q | ok | ok if patch changed else `patch_unchanged` | ok: `ended` | ok | `phase_role_refused` (today) |
| final | `session_fenced` | `chantier_ended` | `chantier_ended` | `chantier_ended` | `chantier_ended` | `chantier_ended` | `chantier_ended` | `chantier_ended` | `chantier_ended` |

- Pure test: states and events generated from this table, both directions: every "ok" cell is accepted with the next state of 03 §3; every other cell is refused with the id shown, and the record is unchanged. The table lives in one pure function so the test and the law read the same data.
- `end` not all validated and not merged gives `chantier_not_ended` (today, `end_for` returns `None`); `end` is a wiring-driven transition (it reads the forge) and its cell is "ok per `end_for`".
- The final row reads "any other pair is refused `phase_transition_refused`" of RA-W1 as "any other pair of a live record": a final record keeps the existing `chantier_ended` (RG-ST39-1.11, `live()`) and a session gets `session_fenced` (RG-208-16) (O-10).
- Counterexample: accepting `validate` on an `in_progress` phase whose digest matches an old submission.

**RG-208-12 `back-q` and `reopen-q`** (03 §3)
- Both are one transition (`reopened`): phase `q` (validated or current) goes `in_progress`, every later phase `closed`; an unknown `q` is `phase_invalid` field `phase`, `q` after the current phase is `phase_invalid` "not reached yet". `back-q` is `decide` on a `to_validate` phase; `reopen-q` works on any live state, so on an `in_progress` current phase it is accepted and fences that phase's sessions (new attempt, RG-208-3).
- Given `[sheet validated, da to_validate]` at rev 6 / when `back-sheet` rev 6 / then `sheet` `in_progress` attempt 7, `da` closed. Given all validated / when `reopen-code` / then `code` attempt `rev+1`, `review` closed.

**RG-208-13 `resume` on an `in_progress` phase** (03 §3 table row, O-15)
- Accepted only when the phase has no live session of its current attempt and at least one non-released session record exists for the work item's current attempt (today's "some session ran and none is live", re-keyed by attempt). Otherwise `phase_transition_refused` ("the phase is in progress: resume needs every session ended"). The case "no session ever ran" and `lost` records are S-A2.
- Given attempt 5 in progress with one record of attempt 5 `ended` / when `resume rev` / then new attempt `rev+1`, old record fenced. Given one live record of attempt 5 / then refused. Given only records of attempt 3 (older attempts) and none of attempt 5 / then refused in S-A1 (launch is owed instead).
- `extend_cap` as today; `resume` on `to_validate` is ok regardless of sessions.

**RG-208-14 `amend` re-adding a phase already run** (AC-11, scenario 17, DA-A01)
- Given `[sheet validated, da in_progress (attempt 3, session s3 live)]` at rev 4 / when `amend` replaces `da` by `[da, code]` / then `amended` appended (rev 5), `da` `in_progress`, attempt 5, a launch is owed for `da` with key `(item, 5)`, and `s3` (attempt 3) is fenced: its `submit` is `session_fenced`. The existing rule that an amended phase may not repeat a validated name stays (`phase_invalid`, "already validated").
- Wiring: after `amend`, the post-decision driver launches once; `launch_gate` with expected attempt 3 is a no-op (RG-208-19).
- Boundary: `amend` with an empty list while every phase is validated appends `amended`, no phase current, attempt 0, no launch owed.

**RG-208-15 Launch only on `in_progress`** (AC-8, RA-W3)
- `launch_allowed` (role) and `launch_gate` refuse `phase_waiting` (new id, field `phase`, reason "<phase> is to_validate: the pilot decides") when the current phase is `to_validate`, checked before the role check. A final item stays `chantier_ended`; an all-validated item stays `phase_role_refused`.
- Given `sheet to_validate` / when launch of role `planner` / then `phase_waiting` (today: `phase_role_refused` listing roles). Given `sheet in_progress`, role `codeur` / then `phase_role_refused` still.

## D. Fence and the session record

**RG-208-16 Fence predicate** `@Invariant` (AC-4, RA-S4, INV-A4)
- Pure `fenced(record, session_attempt: Option<u32>, released: bool) -> Option<Refusal>` returns `session_fenced` (field `session`, reason naming "attempt n is not current (m)", "released" or "work item ended") when: the record is final, or `released`, or `session_attempt != Some(attempt(record))`, or `attempt(record) == 0`.
- Table (current attempt 5): attempt `Some(5)` not released: allowed. `Some(3)`: fenced. `None` (record written before S-A1): fenced. `Some(5)` released: fenced. `Some(5)` with the item `Ended`/`Abandoned`/`OutsideCycle`: fenced. `Some(6)`: fenced (never ahead).
- A session of the current attempt whose phase is already `to_validate` is **not** fenced (its `submit` is refused by the table, RG-208-11); the phase validated after it makes the attempt differ: fenced.

**RG-208-17 Fenced actions and the caller fence** (AC-4, scenarios 6 and 13)
- Session actions on the work item: `agents.chantier.submit`, and in later stories `task.set`, document submit, request answer. S-A1 ships the helper and applies it to `submit`; S-A4 and S-A6 apply it to theirs (out of scope here). `agents.chantier.review` (a session setting the main review once) keeps its own rule (`review_set`); it is not fenced here (O-17 low).
- Wiring: the attempt-1 session calls `submit` after the pilot's `resume` (attempt now 3) / then `session_fenced`, no entry, no push. The caller fence in `agents_session.rs` (`caller`, used by `submit_by`) reads `Rec.attempt` and the current attempt of its work item, in one place.
- Two launches of the same attempt are the same launch (scenario 6): the second `launch_gate` for `(item, 5)` is `launch_exists`.

**RG-208-18 Session record attempt** (AC-9, AC-22)
- `Rec` gains `attempt: Option<u32>`, stored as text field `attempt`; written by the launch with the gate's attempt. Absent or unparsable is `None` ("holds no attempt"). `round` and `phase` stay (display, the pilot-visible name).
- `None` never equals a current attempt (RG-208-16) and never counts as holding one in `launch_gate`'s `launch_exists` test; but a live, non-released record with no attempt refuses the launch (`launch_exists`, RG-208-48: end it first).

**RG-208-19 `launch_gate` keyed by attempt** (AC-9, RA-E2, RA-E4, INV-A8)
- Signature gains `expected_attempt: Option<u32>`: `Some(n)` from a driver that was told the attempt (post-decision driver, later the reconciler), `None` from a hand launch, which reads the current one under the launch lock.
- Given current attempt 7 / when `Some(5)` / then no write, refusal `phase_changed` (field `attempt`) which a driver treats as "superseded, nothing to do" (O-12). When `None` or `Some(7)` and some record holds `(item, 7)` / then `launch_exists` as today with the message "attempt 7 of <item> already has a session". When none holds it / then the gate returns `phase`, `round = phase.round + 1`, `attempt = 7`; the new session record is written with `attempt 7`.
- Wiring: `resume` then `reopen sheet` before any driver runs: two attempts exist (3, then 4); the driver of attempt 3 does nothing, the driver of attempt 4 launches the sheet role only. Running the driver of attempt 4 twice gives one session.
- The caps (`cap_da`, `failed_base`) are unchanged.

**RG-208-20 Post-decision driver** (RA-E1 minimal)
- The wiring that today launches right after `decide_write`/`reopen`/`amend` passes the attempt of the entry it just wrote. A `launch_exists` answer to this driver is success ("already launched"), not a refusal (RA-E2). The reconciler and retries are S-A2.

## E. Submit, two-step

**RG-208-21 Two-step submit** (AC-5, RA-T5)
- Step 1 (outside the lock): `check_submit` reads the record, reads `rev0` and the session's attempt, reads the copy `head` (RG-208-22) and runs the prechecks against `rev0` and `head`. Step 2 (under the lock, `transition`): the pure submit receives `expected_rev = rev0`, `head`, and the session attempt; refuses in this order: `session_fenced` (RG-208-16), `phase_changed` if `history.len() != rev0` (field `rev`, reason "the work item moved since the prechecks: submit again"), role, state.
- Wiring: a `reopen` landing between step 1 and step 2 (hook in the test) gives `phase_changed`, no entry, no push. Property: any history entry appended between the two steps gives `phase_changed`, including entries that do not change the phase (a `rebound`, a `law_saved`): conservative by design.
- The head stored is the head step 1 read and checked; step 2 never re-reads it. Counterexample: re-reading `head` under the lock lets a commit pushed between the steps be validated unchecked.

**RG-208-22 Submission entry content** (AC-1, AC-12, AC-13)
- `submitted` carries `head` and `base` (equal, `base` kept for today's readers, `machine::tip`), `merge_base`, `patch`, `anchors`, `digest`, `attempt`, `warnings`. `head` is empty and no `patch`/`anchors`/`merge_base` when the session has no copy (today `check_submit` returns an empty head); `digest` is still written (RG-208-8).
- `patch`/`anchors`/`merge_base` are computed in step 1 from `merge-base(<remote target>, head)` (RG-208-30) for every phase with a head, not only `code`.
- If the head is known but the patch cannot be read (no remote target resolved, git failure): refuse `precheck_failed`, field `phase`, reason "the change identity cannot be read" (O-13: fail closed). Test: scratch repository without the target ref.
- `rebound` and `submitted` entries are the only carriers of a validated change (RG-208-36).

**RG-208-23 Closing push** (AC-6, RA-S6)
- An accepted `submit` queues exactly one push to that session, text exactly `handed over; stop`, after the apply, as an effect keyed by the `submitted` entry's position (a second drive of the same effect is a no-op). A refused submit (any refusal of RG-208-21, precheck failure) queues none. A push that fails does not undo the transition; it is shown as a `warnings` item of the output (`closing_push_failed`) and nothing else.
- Wiring (sim launcher records pushes): one accepted submit, one push `["handed over; stop"]`; a `session_fenced` submit, zero pushes. Non-pilot phase that validates on submit: still one push.

**RG-208-24 Submit on a non-pilot phase** (03 §2 AR-A4)
- In a custom cycle, `submit` on a phase with `pilot: false` appends `submitted` then `validated` (by the session, `actor session`); the next phase becomes `in_progress` with attempt = position of that `validated`. The submitting session is then fenced (attempt changed). Built-in cycles have no such phase: the test uses `Spec::new("x", &[role], false)`.

## F. `end`, `abandon`, merge outside Anvil

**RG-208-25 `end` actors** (AC-10)
- `end` is accepted from the pilot (with `rev`, key `<rev>:end`) or from the system (reconciler, `close_merged`; no `rev`, no key). A session caller (verified token) gets `not_pilot_action` (new id, field `caller`), checked after the record lookup and before `rev`. `end` makes the record final, which fences every session (RG-208-16, "work item ended").
- Given a session token calling `agents.chantier.end` / then `not_pilot_action`, no entry. (`lost` records handled at `end` are S-A2.)

**RG-208-26 `abandon`** (AC-10)
- Pilot only, with `rev`; appends `abandoned`, `end = Abandoned`, every session fenced. A session caller is refused `pilot_only` at dispatch (`abandon` is a `pilot_only` action; `not_pilot_action` is the id of `end` only). There is no system `abandon`.

**RG-208-27 Merge outside Anvil** (AC-20, RA-W7, scenario 15, AB-14)
- When the forge reads the work item's PR merged, `end` decides with the patch of the merged PR: given every phase validated and the merged PR's patch equals the validated change's patch (and anchors, RG-208-34, with M1 = the merge base at merge time) / then `ended`; given it differs / then `outside_cycle`, alert `cycle_bypassed`, entries `cycle_bypassed`, `ended`; given not all phases validated and merged / then `outside_cycle` (today). All phases validated with no PR (`review` empty) / `ended`.
- The merged PR's patch is computed from `<base at merge>..<pr head>` (O-11): `pr head` is the head the forge snapshot reports, base is the target tip before the merge (the merge commit's first parent, or the snapshot's base sha). If either is missing or unreachable: `outside_cycle` (fail closed, never `ended`), with the entry's `warnings` item `patch_unreadable`.
- Wiring with a sim PR snapshot (merged, head `H`): patch equal gives `ended`; one byte of a line changed after the hand-over gives `outside_cycle`.
- `end_for` keeps its signature for the existing callers; the patch verdict is a new pure `end_with(merged: Option<bool>, patch_ok: Option<bool>)` that returns `Ended` only if `patch_ok != Some(false)`.

**RG-208-28 `close_merged`** (AC-19)
- After `prs.merge` of a head ref owned by a tracked session, `close_merged` runs the cycle-gate function (RG-208-40) with the merged PR's change facts instead of `rec.gate(name)`: a failing gate leaves the item live and returns `Closed::NotReady`, surfaced as the warning `close_not_ready`; a passing gate ends it as `Ended`. The branch-owner rule (`last_submitter() == rec.id`) is kept.
- Wiring: PR merged through `prs.merge` at the validated patch: `ended`; a commit pushed after the hand-over then merged: `close_not_ready`, item live.

## G. The validated change: canonical diff, patch, anchors

**RG-208-29 One canonical diff builder** `@Invariant` (AC-14, PD-1)
- One function (place decided in the architecture phase, in `crates/cli/src/wiring`, next to the Git helpers that already live there) builds the Git invocation `CANON` of `docs/contract/ST-199.md` for `<old> <new>` in a given repository path, run from the repository root with `-C`, and returns stdout text. No other `Command::new("git")` + `diff` exists in `crates/agents` or `crates/cli/src` for: the patch, the anchors, the base-move diff. Its single variation is `Renames::{On, Off}`: `Off` replaces `-c diff.renames=true` by `-c diff.renames=false`, adds `--no-renames` and drops `--find-renames=50%`; every other pin is identical (RG-208-38 uses it).
- The `-c` pins, the two environment variables, `--no-relative`, `--src-prefix`/`--dst-prefix` and the trailing `--` are never dropped.
- Wrong case: remove one pin; the matching hostile case of RG-208-37 goes red.

**RG-208-30 Patch identity** (AC-12, RA-T7, AB-02, O-1, O-8)
- `patch` = `sha256` (lowercase hex, 64 chars) of the normalised text of `CANON M head`, `M = git merge-base <remote target> <head>`; `<remote target>` is the fetched remote ref of the PR's base branch (the work item's target before a PR exists). An empty diff is the text `empty` (not hashed). One diff, never `log -p`; `git patch-id` is not used.
- Normalisation, per line of the output in order: drop lines starting `index ` and `similarity index `; every hunk header `@@ -a,b +c,d @@ fn` becomes `@@`; every other line is kept byte for byte, including `diff --git`, `rename from/to`, mode lines, `---`/`+++` (a tab suffix kept), content lines (`+`/`-`, whitespace included) and `\ No newline at end of file`. Lines are joined with `\n`, one trailing `\n`.
- Literal: for the one-line edit `-a b` / `+ab` in `f.rs`, the normalised text is `diff --git a/f.rs b/f.rs\n--- a/f.rs\n+++ b/f.rs\n@@\n-a b\n+ab\n`; `-a b/+a  b` gives a different hash (whitespace counts); a change of path gives a different hash.
- Pure test of the normaliser on literal text (including a hunk header with function context and a tab-suffixed `---` line); wiring tests on scratch repositories in RG-208-31.

**RG-208-31 Patch stability on scratch repositories** (AC-12, S1-V8, scenario 14)
- Keeps the patch (same hash): main merged into the branch without touching the PR's lines; a main edit three lines from the PR's change; a two-line insertion above the change in main; a rebase that keeps the lines. Changes it: a one-byte change inside a line the PR brings; a whitespace-only change inside such a line (`a b` to `ab`); a conflict resolution in those lines. Each of the last three gives `pr_patch_changed` at the gate.
- F-ATLAS PR #33 (one hunk and two hunks): patch equal before and after "main inserts lines above, merged".
- Counterexample: a diff against `main`'s tip (instead of the merge-base) makes the patch depend on unrelated main edits.
- Ceiling (`ponytail:`): a criss-cross history has several merge-bases; `git merge-base` returns one; the patch is then not guaranteed stable. Upgrade: refuse when `merge-base --all` has more than one.

**RG-208-32 Binary and mode-only sections in the patch** (AC-12, AC-15, O-8)
- **A binary change MUST change the patch hash.** `canon-2` (ST-199, merged) has `--full-index` but no `--binary`: a binary section reads `Binary files a/x and b/x differ` plus an `index <40 hex>..<40 hex>` line, so the text moves only through the full blob ids. For every section with a `Binary files` or `GIT binary patch` line, the normalised text keeps the full blob ids of `<path>` at `M` and at `head` (`-` for absent): the `index` line of that section, or the line `blob <path> <old> <new>` read with `git rev-parse <rev>:<path>` (not a diff invocation) if the test shows the `index` line is not enough (T-13 decides by test). A binary or `-diff` file has no anchor (RG-208-33).
- Given a binary file changed between two submissions with the same path / then the patch differs; given only its mode changed / then the text differs through the `old mode`/`new mode` lines.
- Test: scratch repository, a `.png` changed by one byte; a `.gitattributes -diff` text file edited.

**RG-208-33 Anchors recorded** (AC-13, AB-04)
- From the same normalisation input (the `CANON M head` text), for every section that has an old path (RG-ST199-2: `rename from`, else the `---` path) and every hunk header `-A[,B]`: `B > 0` gives `Range {start: A, end: A+B-1}`; `B = 0` gives `After {line: A}` (`A = 0` for the top of a file). The anchor is stored as `{path, kind: "range", start, end}` or `{path, kind: "after", line}` with the **base (old) path**, in diff order.
- Created files (no old path), mode-only sections and binary sections record no anchor (their identity is in the patch text).
- Literal: `@@ -794 +794 @@` in `x.rs` gives `{x.rs, range, 794, 794}`; `@@ -5,0 +6,3 @@` gives `{x.rs, after, 5}`; `@@ -0,0 +1,2 @@` on an existing file gives `{x.rs, after, 0}`; `@@ -792,5 +791,0 @@` gives `{x.rs, range, 792, 796}`. A PR that renames `f.rs` to `g.rs` and edits line 5 records the anchor on `f.rs`, never on `g.rs`.
- Pure test over a literal text.

**RG-208-34 Anchors at the cycle gate** (AC-13, AC-15, RA-T7, AB-04)
- Inputs: the validated change `{M0, patch0, anchors0}` and the current `{M1, patch1, anchors1}` of the PR (both from RG-208-30/33 at the current head). If `M0 == M1` the carried anchors are `anchors0` unchanged. Else the wiring runs `CANON M0 M1` once, `LineMap::parse` once, then `carry(path, anchor)` for each of `anchors0`; a parse `Err`, a `carry` `Err`, an unreachable `M0`, or a failing diff gives `Unmapped` for every anchor (fail closed).
- The validated change holds iff `patch1 == patch0` and the carried anchors, in order, equal `anchors1` exactly (same count, same path, `Mapped(a) == a1`). Otherwise `pr_patch_changed` with `detail` `patch` (patch differs) or `anchors` (anchors differ or any `Unmapped`).
- F-ATLAS PR #33: main inserts lines above the change, merged: `M1 != M0`, carried anchors shift by the inserted count, equal `anchors1`: accepted. AB-04 `h2_moved` (same edit on the identical line 46 instead of 42, same base, same patch): `anchors1` differs: `pr_patch_changed` detail `anchors`. PR #33 in one hunk and in two hunks each accepted at their own recording.
- Counterexamples: treating `Err` as `Mapped(unchanged)`; comparing sets instead of ordered lists is allowed only if sorted by `(path, start/line)` on both sides first (the order is diff order on both sides, so none is needed).

**RG-208-35 Rename and copy** (AC-15, PD-2, caller duties 2 and 4)
- Anchors are on the base path (RG-208-33), so: main renames a file the PR changed: `carry` gives `Unmapped` for that anchor (old path, with or without hunks, at any similarity): `pr_patch_changed`, `rebind` is the way out. Main makes a pure 100% rename with no hunk: the same. A copy in main of a file the PR changed: the PR's anchors on the unchanged source stay `Mapped`, the destination carries nothing and no verdict: the validation holds. A binary or `-diff` file in main's diff: `Unmapped`.
- Unit test on a hand-written `copy from`/`copy to` section (CANON cannot produce one): anchor on source `Mapped`, destination `Unmapped`. Wiring: rename in main of a changed file: refused; copy (a new file with identical content) in main: accepted.
- A rename inside the PR itself is part of the patch (RG-208-30 keeps `rename from/to`): a pure rename of a file by the PR changes the patch relative to no rename; a PR whose validated change had the rename and whose current change has none gives `pr_patch_changed` detail `patch`.

**RG-208-36 Which change is the validated one** (AC-18, AC-19)
- `validated_change(record)`: the latest history entry that has a `patch` and is either `rebound`, or `submitted` for a phase that is still in the cycle and validated; `None` if none. (Corrected 2026-12-22, review F1 of PR 2a: `amend []` drops the phases left, so "all validated" does not prove the last submission was accepted.) The gate requires all phases validated (RG-208-40), so the latest such entry is the last phase's accepted submission or a later `rebind`.
- Counterexamples: taking the first submission (sheet) as the validated change; taking a `submitted` entry whose phase was reopened after it and not resubmitted (the record is then not all-validated, so the gate refuses first).
- Boundary: no entry with a patch (work item without a copy or without a PR): the gate's change check is `not applicable` and passes only when the work item has no PR (RG-208-40).

**RG-208-37 Hostile Git configuration** (AC-14)
- On a scratch repository with: `diff.renames=false`, `diff.noprefix=true`, `diff.algorithm=patience`, `diff.interHunkContext=4`, `diff.relative=true` in a subdirectory, `diff.external=/bin/false`, `diff.mnemonicPrefix=true`, `diff.context=9`, `GIT_DIFF_OPTS=--unified=9`, a `$HOME/.gitconfig` with `color.diff=always`, `diff.noprefix=true`, and `core.quotepath=true` with a path holding a non-ASCII character: `patch`, `anchors` and the carried anchors are byte-identical to the same operations in a clean repository. A run with the process working directory set to a subdirectory (`--no-relative`) is identical.
- Wrong case: for each pin removed, the case that depends on it fails (a test per pin, listed in the test names). The F-476 recipe is reproduced locally (no dependence on K0.2).

## H. Zone checks and `added_lines`

**RG-208-38 `added_lines`: decision per call site** (AC-17, PD-4, O-2)
Grep (this phase, `crates/agents`, `crates/cli/src`, `crates/core/src`, `crates/ctdd/src`, `crates/diff/src`; the plan repeats it):

| Site | What it needs | Decision |
|---|---|---|
| `agents_chantier.rs:1234` `added_lines`, called once at `:1827` in `check_submit` (feeds `precheck_code`: `file_not_planned`, `ignore_without_reason`, `weak_assertions_only`, `full_zone_in_light` with `full(path)`) | every path changed since the launch base, with its added lines | **keep no rename detection**: build with `Renames::Off` through the RG-208-29 function (pins added: today it lacks `diff.noprefix`, `diff.mnemonicPrefix`, `diff.relative`, `diff.external` pins, so a hostile configuration already breaks its `b/` prefix strip). A rename is a deletion plus a creation: the new path appears with all its lines, so a Gen to Full rename is seen by the zone check and a renamed test file's moved `#[ignore]` lines are scanned as today. |
| `crates/diff/src/repo.rs:203`, `bin/diff-eval.rs:268` (`--name-only --no-renames -z`) | paths only | B's, out of scope |
| `agents_chantier.rs:1105` `code_violations` (`anvil_diff::repo::changed_between`) | paths | out of scope (same function as above) |
| patch, anchors, base-move diff (new) | renames on | `CANON` (`Renames::On`) |

- The existing test `the_diff_reader_skips_a_deleted_file_and_keeps_a_plus_plus_line_as_content` (`agents_chantier_tests.rs:1786`) passes unchanged: a deleted file is not in `changed`; a content line beginning `++` stays content.
- Boundary: the parser still reads `+++ b/<path>` after the pinned prefixes; the hostile-config test of RG-208-37 also runs `added_lines`.
- Alternative if the pilot prefers one command (O-2): `Renames::On` with RG-208-39's guard; then the old behaviour of scanning all lines of a renamed file is dropped on purpose and recorded in the PR body.

**RG-208-39 No file disappears from the zone checks** (AC-16, PD-3)
- Given a commit that `git mv`s a `Gen` file to a `Full` path with similarity 100% (no hunk, no `---`/`+++` line) between `base` and `head` / when the code submit runs `precheck_code` / then `changed` contains the new path and `full_zone_in_light` is reported for it in a Light cycle, exactly as before this story: same finding id `full_zone_in_light`, file = new path, line 0. Also for: a rename with edits (similarity < 100%), an empty or binary Gen file renamed to Full, and a mode-only change: all become visible through the path list of `changed_between` (amended after DA O-1: they emit no `+++` line, so a `+++`-only reader loses them; behaviour change, may raise new `file_not_planned` findings, the pilot confirms).
- Red against a plain swap of the command for `CANON`: with renames on, the pure-rename path has no `+++` line and the finding vanishes; this is the test that proves the swap is wrong.
- If the plan keeps two commands, both paths run the same test; if it moves to one, the zone reader must take the path from `rename to`/`diff --git` for a section with no `+++` and the test still passes.
- Counterexample: a zone check that only reads `+++` lines.

## I. Cycle gate and `rebind`

**RG-208-40 Cycle-gate function** (AC-19, RA-T7, RA-B5, scenario 14)
- One pure function in `crates/agents` (no I/O, no clock): inputs: the record, `Option<PrChange>` for the PR (`patch`, `anchors`, `carried: Vec<Carried>` aligned with the validated anchors, computed by the wiring from RG-208-34, plus a flag `unreadable`), the check facts (RG-208-44). Output: `Ok(())` or `Vec<Refusal>` in this order:
  1. `phase_not_validated` (field `chantier`, as `gate()` today) when not all phases are validated, nothing else is evaluated;
  2. `chantier_ended` is not its business (callers check `live`);
  3. `pr_patch_changed` (detail `patch` | `anchors` | `unreadable`) when the work item has a PR (`review` locator set) and `validated_change` is absent, or `patch`/anchors differ or the PR facts are unreadable (fail closed); action hint `rebind`;
  4. the check refusals when required (RG-208-44).
- Boundary: a work item with no `review` locator and no PR facts: step 3 does not apply (no PR), `Ok` with no head, which never permits merging a PR; PR facts given without a locator are compared like any other (corrected 2026-12-22, review F2 of PR 2a); a work item whose `review` is set but whose change facts are missing: `pr_patch_changed` detail `unreadable`, never `Ok`.
- Pure table test over (validated or not, patch same/different, anchors same/shifted/unmapped, PR set or not, unreadable). Property: adding a refusal source never turns a refused case into `Ok`.

**RG-208-41 Wiring of the gate** (AC-19)
- `merge_gate_in` (`agents_pilot.rs:320`, `agents_exec.rs:228`) and `close_merged` call the function for each tied work item; `merge_gate_in` maps the first refusal to the action error. `prs.merge` and `serve/gate.rs` are unchanged (Q-B1 with B.3). `Chantier::gate` (today's phase check) is kept and called first by the function; its test stays.
- Wiring: a commit pushed after the hand-over (head differs, patch differs): gesture merge refused `pr_patch_changed`; main edited three lines from the PR's change then merged into the branch: accepted; the next copy starts at the stored submission head (`machine::tip`, unchanged).
- **Amended 2026-12-22 (N-a, signed, `docs/contract/ST-208.md` "PR 2b").** A merge gesture carries no command. The go is bound to the pull request, its head and its target branch, read again at the go and at the run; Anvil then starts one fixed GitHub call at that head. It holds for every merge gesture, tied to a work item or not. The match on the command's text is deleted.

**RG-208-42 `rebind`** (AC-18, RA-T7)
- New pilot event `agents.chantier.rebind {chantier, rev, head}` (action `agents.chantier.rebind`, pilot only). Preconditions: every phase validated; `rev` current; the PR's current change differs from the validated change (RG-208-34). Effect: appends `rebound` with `head`, `merge_base`, `patch`, `anchors` (RG-208-30/33 at `head`) and `event "<rev>:rebind"`; no phase changes, no attempt, no session, no launch, no push.
- Refusals: `rev_stale` (RG-208-7); `patch_unchanged` (new id) when patch and carried anchors equal the validated change; `phase_transition_refused` when not all validated; `head` must equal the PR's current head, else `phase_changed` (the pilot rebinds what it saw).
- Wiring: conflict resolved in code (patch differs): the gate gives `pr_patch_changed`, then `rebind` accepts and the gate passes. After `rebind` the validated change is the `rebound` entry (RG-208-36). A second `rebind` with the same key is a replay (RG-208-9); one at the same patch is `patch_unchanged`.

**RG-208-43 What the pilot sees before `rebind`** (AC-18, 03 §3)
- `agents.chantier.show` (and the `rebind` precondition view) gives, when a `pr_patch_changed` condition holds: `diff`: the lines added, removed or changed between the validated change and the current one (from the two normalised texts, no context: only `+`/`-` lines of each side not present in the other, as a list `{path, side: removed|added, text}` capped at 200 entries with a `truncated` flag); and `commits`: the commits `validated head..current head`, each `{sha, merge: bool, session: <id|"">, fenced: bool}`; `session` is the session whose branch tip history owns the commit (the author session if any), `fenced: true` when that session's attempt is not current.
- Test: a merge commit marked `merge: true`; a commit from a fenced session `fenced: true`; an ordinary commit with no session `session ""`.

**RG-208-44 Check facts** (AC-19, O-4)
- The gate takes `Checks {tests, law, test_lock}` each `Passed | Failed(id) | NotRequiredYet`; until S-A5 PR 2 the wiring passes `NotRequiredYet` for all (a `ponytail:` comment names S-A5 PR 2 as the flip), the output carries no gate named `gates`. `Failed(id)` yields `tests_failed`, `law_blocking`, `test_changed` respectively as refusals (the ids are S-A5's; here the function only forwards them).
- Pure test: `Failed(tests_failed)` with patch ok gives `[tests_failed]`; `NotRequiredYet` never refuses.

## J. Citations

**RG-208-45 `cites` shape and validation** (AC-21, RA-T8, XR-05)
- `resume`, `back-<q>`, `reopen-<q>` take `cites: [..]`, at most 20 items, each either `{pr, decision, review_revision}` or `{pr, head, path, side: "base"|"head", lines: {start, end}}`. Checks in order: shape (else `input_invalid`); `pr` equals the work item's PR locator (`review`), else `cite_invalid` field `cites[i].pr` (a work item with no PR rejects any cite); a line range with `start < 1` or `end < start` is `cite_invalid` field `cites[i].lines`; `path` empty, absolute, or containing `..` is `cite_invalid` field `cites[i].path`; `side` not `base`/`head` is `cite_invalid`.
- `cites` is required on `decide` and `reopen` from the pilot (pilot decision 2026-12-21): absent, not a list or a non-string item is `input_invalid` (field `cites`, `cites[i]` for an item); `[]` is valid.
- Valid cites are stored in `cites` of the `resumed`/`reopened` entry. A decision cite is checked for the PR only here; an unknown decision id is `cite_invalid` from S-A6, and the `review_revision` half of `cite_stale` is B's, from S-A6.
- Wiring: `back-code` citing another PR: `cite_invalid`, no entry. Boundary: `lines {start: 40, end: 40}` valid; `{40, 39}` and `{0, 3}` invalid; 21 cites invalid (`input_invalid` for the count).

**RG-208-46 `cite_stale`** (AC-21)
- A line cite whose `head` differs from the PR's current head is refused `cite_stale` with `data {head: <current head>, review_revision: ""}` (the `review_revision` is empty until B's state function exists, S-A6), after RG-208-45's checks and before any effect. No entry. Given the PR at head `H2` and a cite at `H1` / then `cite_stale {head: H2}`; given a cite at `H2` / then accepted.
- Order against `rev_stale`: `rev_stale` first (RG-208-6, option-specific rules come last).

**RG-208-47 Launch message lists the citations** (AC-21)
- The launch message of the attempt started by a `resumed`/`reopened` entry with `cites` lists each cite after the note (and after the "Review:" line), one block per cite:
  `Cited: <path>:<start>-<end> (<side>) at <head7>` then one line per cited line `<n>| <text>`, text as it reads in the file at the head the session starts on (side `head`) or at the merge-base (side `base`); a line beyond the end of that file reads `<n>| (no such line)`. A decision cite lists `Cited: decision <id> at review revision <rev>` and nothing more in S-A1.
- Wiring: `resume` citing lines 40-44 of `src/x.rs` gives five lines `40| ..` to `44| ..` with their text; the message built by the pure `next_launch`, the lines read by the wiring and passed in as data (no I/O in `crates/agents`).

## K. Compatibility, outputs, UI, law, contract

**RG-208-48 Old records** (AC-22, DA-A31)
- A history entry written before this story decodes with `attempt`, `actor`, `event`, `head`, `patch`, `anchors`, `merge_base`, `digest`, `cites` absent: defaults are `actor` from `by` (`pilot`, `system`, else `session`), the rest empty; `attempt(c)` is derived from positions, so it is right for old histories. A session record with no `attempt` is `None` (RG-208-18). A submission with a `head` and no `patch` gets its patch computed from `head` and its `merge_base` the first time the gate or `rebind` needs it (lazy, in memory, written by the next `rebound` only). An old `submitted` entry with no `digest` gets its expected digest the same lazy way (validate on F-STORE `s1` works).
- Launch: a live, non-released session record of the item with no `attempt` refuses `launch` (`launch_exists`: the session predates the upgrade, end it first); released or with an attempt, it does not (pilot decision 2026-12-21).
- Wiring: planted old-shape records (F-STORE profile `s1`, `s2`): `show` works, `validate` with the right `rev` and digest works, a launch is not duplicated. The PR body states the deployment step: no live session at deploy (O-5).
- Counterexample: decoding failing with `Malformed` on an old entry.

**RG-208-49 `show` output** (AC-2, AC-23)
- `agents.chantier.show` gains `rev` (int), `attempt` (int), and for a `to_validate` phase `digest`; `list` gains `rev`. Add-only. The values are what the pilot sends back.

**RG-208-50 Pilot inputs and UI** (AC-23)
- Inputs: `rev` (int, required on the pilot route) on `decide`, `reopen`, `amend`, `rebind`, `end`, `abandon`; `digest` on `validate`; `cites` on `resume`/`back`/`reopen`. A session caller sending `rev` is not an error; it is ignored.
- `Story.tsx` and `progress.ts` send `rev` (and `digest` on `validate`) on every pilot write; on `rev_stale` and `gesture_changed` they display the returned current state and add no other behaviour. `npm test` in `crates/web/ui`: a stale `validate` is refused and the current state shown (literal: server returns `rev_stale` with `rev 6`, the UI text contains "6").

**RG-208-51 `laws/cycle.law`** `@Invariant` (AC-24, INV-A1, A2, A5)
- `\domain cycle`, `\rigor Full`, with: INV-A1 (at most one session record holds `(work item, attempt)`), INV-A2 (a pilot-gated phase becomes `validated` only through a pilot event whose `rev` is the record's), INV-A5 (no session exit, death or silence changes W) and the W table of RG-208-11 as `\transition` rules with `\initial` (the exact `\transition` syntax is the architecture phase's, checked against the compiler). Each is tagged by the pure tests above (RG-208-5, 10, 11, 17, 19). `anvil law compile --check` is clean; the file states that it is `Vacuous` until S-A5 PR 1 (header comment, one line). `law verify` for `cycle` exits 0 only after S-A5 PR 1 (not tested here).

**RG-208-52 Contract and docs** (AC-25, O-6, O-7)
- `docs/contract/ST-208.md` holds the add-only list below; the glossary gets `attempt`, `rev`, `validated change`, `anchor`, `rebind`; the `AGENTS.md` line "Phases are closed in `state.json` in the PR that merges the story" is removed and replaced by one line pointing to the store (O-6). The pilot signs the contract change with the first PR that wires it (O-7).
- AC-26 (merge order, no test file changed by the fresh coder, boy-scout) is process, checked by `git diff --name-only <start>..HEAD` in the PR; no rule.

---

## Add-only contract changes (for `docs/contract/ST-208.md`)

| Kind | Addition |
|---|---|
| error ids | `rev_stale {rev, state}`, `session_fenced`, `phase_changed`, `phase_waiting`, `pr_patch_changed {detail}`, `patch_unchanged`, `cite_invalid`, `cite_stale {head, review_revision}`, `not_pilot_action`; `gesture_changed` gains field `digest` (id unchanged) |
| warning | `close_not_ready` (already text on `Closed::NotReady`, now contractual), `closing_push_failed`, entry warning `patch_unreadable` |
| inputs | `rev` on `agents.chantier.{decide, reopen, amend, rebind, end, abandon}`; `digest` (required) on `decide` with `validate`, for every phase; `cites` on `decide` (resume, back) and `reopen`; new action `agents.chantier.rebind {chantier, rev, head}` |
| outputs | `already: true` and `rev` on a replay and on every accepted pilot event; `show`: `rev`, `attempt`, `digest`, and with `pr_patch_changed` the `diff` and `commits` of RG-208-43; `list`: `rev` |
| history entry | add `actor`, `event`, `attempt`, `head`, `merge_base`, `patch`, `anchors [{path, kind: range\|after, start, end \| line}]`, `digest`, `cites`; kinds add `rebound`; existing kinds unchanged. (`merge_base` is not in AC-25's list: added here, O-14.) |
| session record | field `attempt` (text int, absent = none) |
| end states | `outside_cycle` is now also reached by a merged PR at another patch (id existing; alert `cycle_bypassed` existing) |
| zones | none |

## Data shape changes

- `Entry` (history item in the `history` JSON field of the `CH` record): new fields above, all optional in JSON, omitted when empty (as `note`, `base`, `warnings` today); decode defaults in RG-208-48. `Entry.attempt` is a written copy of the derived value.
- `Chantier`: no new stored field; `rev()` and `attempt()` are methods. `Phase.round` stays.
- `Decision`/`Step` unchanged; `Step` gains no field; the effects (closing push, launch with attempt) are returned by the wiring from the new entries.
- New pure types in `crates/agents`: `Change {merge_base, patch, anchors}`, `AnchorRec {path, kind}`, `PrChange`, `Checks`; new refusal consts for the ids above.
- `Rec.attempt: Option<u32>`; `Gate` (the `launch_gate` result) gains `attempt`.

## CANON usage per call site

| Use | Command | Notes |
|---|---|---|
| patch identity (RG-208-30) | `CANON M head`, `Renames::On` | `rename from/to` kept in the normalised text |
| anchors (RG-208-33) | the same output, same call | one invocation yields both patch and anchors |
| base-move diff (RG-208-34) | `CANON M0 M1`, `Renames::On`, parsed by `LineMap::parse` | only when `M0 != M1` |
| `added_lines` zone and precheck input (RG-208-38) | same builder, `Renames::Off` | keeps today's per-path reading; PD-3 proven on both modes |
| B's `repo.rs`, `diff-eval.rs` | not touched | out of scope |

## Open items

| Id | Question | Recommendation | Rules |
|---|---|---|---|
| O-1 | Patch identity with `CANON` (renames on)? | yes, one command; keep `rename` lines, drop `similarity index`; alternative `--no-renames` for the hash only gives the same gate result with two commands | 29, 30, 35 |
| O-2 | `added_lines` keeps no rename detection? | yes, via the same builder with `Renames::Off`; both modes run the PD-3 test | 29, 38, 39 |
| O-3 | One PR or two? | two: core and law first (no merge stop), wiring/patch/gate/UI/contract second (pilot stop) | all |
| O-4 | Check facts before S-A5 | input to the function, `NotRequiredYet`, `ponytail:` comment | 44 |
| O-5 | Deployment with no live session | documented step in the PR body plus defaults; no code guard | 48 |
| O-6 | `AGENTS.md` line | remove it here, add one pointer line | 52 |
| O-7 | Contract signature | signed with the first PR that wires the ids | 52 |
| O-8 | `canon-2` has `--full-index` but no `--binary`: the patch text alone does not carry the binary content | a binary change MUST change the patch hash: full blob ids of binary paths stay in the normalised text (`index` line or `rev-parse` blob line, T-13) | 32 |
| O-9 | Digest content for non-sheet phases before S-A4 | `sha256(head ++ "\n" ++ docs)`, `docs` = sheet digest for `sheet`, empty otherwise; S-A4 supplies document digests | 8 |
| O-10 | Refusal id for any event on a final record | keep `chantier_ended` (pilot) and `session_fenced` (session) rather than `phase_transition_refused` | 11, 16 |
| O-11 | Patch of a merged PR (merge-base is the head itself after merge) | base = the target tip before the merge (first parent or snapshot base sha), head = snapshot head; if unknown, `outside_cycle` | 27 |
| O-12 | A driver with an out-of-date expected attempt | refusal `phase_changed` that drivers treat as "nothing to do" | 19, 20 |
| O-13 | Patch unreadable at submit | refuse `precheck_failed` (fail closed) | 22 |
| O-14 | `merge_base` stored on entries (needed to carry M0 to M1; absent from AC-25's field list) | add it | 22, 34 |
| O-15 | `resume` on `in_progress` before S-A2 | today's "some session of the current attempt ran and none is live", re-keyed by attempt | 13 |
| O-16 | Shape of the replay output | `{chantier, current, rev, already: true}`, `rev` = position of the keyed entry | 9 |
| O-17 | Is `agents.chantier.review` fenced by attempt? | no, keeps its once-only rule; fence stays on submit, task, answer | 17 |

## Traceability

| Rule | RA / INV / scenario | AC | Test kind |
|---|---|---|---|
| RG-208-1, 2 | RA-T1, INV-A9 | AC-1 | pure |
| RG-208-3 | 04 §2 attempt, scenario 17 | AC-1, AC-11 | pure + property |
| RG-208-4 | RA-T3 | AC-3 | pure |
| RG-208-5 | INV-A9 | AC-1 | property |
| RG-208-6 | RA-T2, RA-W1 | AC-2, AC-7 | pure |
| RG-208-7 | RA-T2, INV-A2, scenario 5 | AC-2 | pure + wiring (S4-V12, S1-V14 rev) |
| RG-208-8 | RA-T2 | AC-2 | pure + wiring |
| RG-208-9 | RA-T3, scenario 4 | AC-3 | wiring |
| RG-208-10 | INV-A2 | AC-2 | pure, law |
| RG-208-11, 12 | RA-W1 | AC-7 | pure (generated) |
| RG-208-13 | 03 §3 table | AC-7, AC-9 | pure + wiring |
| RG-208-14 | scenario 17, DA-A01 | AC-11 | pure + wiring |
| RG-208-15 | RA-W3 | AC-8 | pure |
| RG-208-16, 17 | RA-T4, RA-S4, INV-A4, scenarios 6, 13 | AC-4 | pure + wiring |
| RG-208-18, 19, 20 | RA-E2, RA-E4, INV-A8, INV-A1 | AC-9 | wiring |
| RG-208-21 | RA-T5 | AC-5 | wiring |
| RG-208-22 | RA-T7 | AC-1, AC-12, AC-13 | wiring |
| RG-208-23 | RA-S6 | AC-6 | wiring |
| RG-208-24 | AR-A4 | AC-1 | pure |
| RG-208-25, 26 | 03 §3 `end`, `abandon` | AC-10 | pure + wiring |
| RG-208-27 | RA-W7, scenario 15, AB-14 | AC-20 | wiring |
| RG-208-28 | RA-T7 | AC-19 | wiring |
| RG-208-29 | PD-1 | AC-14 | wiring (hostile config) |
| RG-208-30, 31, 32 | RA-T7 patch identity, AB-02, S1-V8 | AC-12 | pure + wiring (scratch) |
| RG-208-33, 34 | DA-AB01, AB-04 | AC-13 | pure + wiring (F-ATLAS #33) |
| RG-208-35 | PD-2 | AC-15 | pure + wiring |
| RG-208-36 | RA-T7 | AC-18, AC-19 | pure |
| RG-208-37 | PD-1 | AC-14 | wiring (hostile config) |
| RG-208-38, 39 | PD-3, PD-4 | AC-16, AC-17 | pure + wiring |
| RG-208-40, 41, 44 | RA-T7, RA-B5, scenario 14 | AC-19 | pure + wiring |
| RG-208-42, 43 | RA-T7 `rebind` | AC-18 | pure + wiring |
| RG-208-45, 46, 47 | RA-T8, XR-05, CX-05 | AC-21 | pure + wiring |
| RG-208-48 | DA-A20, DA-A31 | AC-22 | wiring (F-STORE) |
| RG-208-49, 50 | RA-T2 | AC-2, AC-23 | wiring + `npm test` |
| RG-208-51 | INV-A1, A2, A5 | AC-24 | `law compile --check` |
| RG-208-52 | RA-T6 note, contract rule | AC-25, AC-26 | review |

Every AC of `01_story.md` is covered: AC-1 (1, 2, 3, 5, 22, 24), AC-2 (6, 7, 8, 49, 50), AC-3 (4, 9), AC-4 (16, 17), AC-5 (21), AC-6 (23), AC-7 (6, 11), AC-8 (15), AC-9 (13, 18, 19), AC-10 (25, 26), AC-11 (3, 14), AC-12 (22, 30, 31, 32), AC-13 (22, 33, 34), AC-14 (29, 37), AC-15 (32, 35), AC-16 (39), AC-17 (38), AC-18 (36, 42, 43), AC-19 (28, 36, 40, 41, 44), AC-20 (27), AC-21 (45, 46, 47), AC-22 (48), AC-23 (49, 50), AC-24 (51), AC-25 and AC-26 (52).

## Amended after DA (`05_da_review.md`, all 16 accepted)

- RG-208-4/9: the event key is `<rev>:<option>:<full sha256 payload>` (8 hex for display only); same rev and option with another payload is `rev_stale` (O-4). Contract amendment, the pilot signs.
- RG-208-8/48: an empty stored digest is computed lazily, not refused (O-5).
- RG-208-29/37: `CANON` is amended in ST-199's contract (`-O/dev/null`, env scrub of `GIT_DIFF_OPTS`, `GIT_CONFIG_COUNT/KEY/VALUE`, `GIT_CONFIG_PARAMETERS`, `GIT_DIR` family): mandatory stop 1; hostile cases add `orderFile` and `GIT_CONFIG_COUNT` (O-2).
- RG-208-30: patch identity is over bytes (no lossy UTF-8, no `lines()`); mode, empty-file, no-newline, CRLF and non-UTF-8 cases (O-3).
- RG-208-39: file list from `changed_between`; mode-only, binary and empty files become visible (O-1).
- RG-208-27/40: a gate failure after a real merge: open arbitration 1; gesture merges pinned to the validated head or the gap stated: open arbitration 2 (O-6, O-7).


## Amended for canon-2 (ST-199 amendment A1, signed 2026-12-20, merged)

- RG-208-29: the builder wraps the shared `CANON_ARGS` (owned by ST-206 B.1); no token of `CANON` is written in A's code (duty 6). `Renames::Off` is derived from the list by three token edits. Replaces the "one function builds the Git invocation `CANON`" wording and the DA-amended scrub list above (RG-208-29/37 bullet of "Amended after DA": superseded, no scrub list, no `-O` row in S-A1).
- RG-208-29/37 new refusals, same spelling as the contract, carried by the S-A1 ids: `unsafe_attributes` (non-empty or unverifiable `info/attributes` of the common git directory), `git_unsupported` (git below 2.45.0 or unparseable; the diagnostic names binary and version), `canon_failed` (non-zero exit, e.g. a missing object under `--no-lazy-fetch`; no implicit fetch). At submit they are `precheck_failed`; at the gate, `close_merged` and `end_run`, `patch_unreadable`. Never "unchanged".
- RG-208-37 hostile cases: one test per hole of the amendment (submodule variants, `core.bigFileThreshold`, worktree/index attributes, `core.attributesFile`/XDG, `info/attributes` refusal, `diff.orderFile`, `diff.renameLimit` with 3 inexact renames, partial clone, replace refs, `core.abbrev`, `GIT_DIFF_OPTS`), on the base-move diff and byte for byte against a clean repository; hole 6 by hand. Needs git >= 2.45.0 (open decision 9 of the plan).
- RG-208-39: unchanged in intent; adds a hidden submodule bump to a Full path (under `ignore = all` settings) and the pure Gen to Full rename with no hunk; `added_lines` is still decided per call site, not replaced by `CANON`.
- RG-208-32/33: `--full-index` gives a binary section an `index` line with full blob ids; T-13 keeps those ids in the text (that line, or `rev-parse` blob lines), so a binary change always moves the hash.
- A1 pins `-O/dev/null`, `--full-index`, `--submodule=short`, `--ignore-submodules=none`: the spec's `git diff` text assumptions about `index` lines (dropped from the normalised text of text sections) still hold.
