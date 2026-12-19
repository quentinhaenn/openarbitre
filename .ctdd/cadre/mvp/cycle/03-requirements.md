# A · Framing 3 — State machines and requirements

[Gaps](02-gaps.md) · Revision 1. Every requirement names its test. "Pure test" = a test of `crates/agents` rules with no store; "wiring test" = `crates/cli` with `SimStore`, the sim launcher and a pinned clock; "live" = ignored test run by hand with a reason and a story id.

## 1. Entities: what the code supports

The brief's list is a hypothesis. Read against the code, it reduces to **five machines and one derived view**:

| Brief's entity | Decision | Why |
|---|---|---|
| Story / work item | **Machine W** (the existing `Chantier`: live → ended, outside cycle, abandoned) | Exists, pure, tested (`CH`) |
| C-TDD phase | **Inside W** (closed, in progress, to validate, validated; `round`) | Phases only change together with the work item's history; a separate machine would duplicate `CH` |
| Task | **Machine K** (ST-197 table, approved D-19) plus an owner rule | Approved design, never built |
| Agent session | **Machine S** (reserved → running → ended → released); the observed words stay a cache under `running` | `State` today mixes observation and lifecycle (01 §3.2) |
| Human decision | **Machine D** (the existing `ph-` decision: open → answered, superseded) | Exists as a decision item; only the binding is missing |
| Production, submission, revision | **Not a machine**: a submission is an immutable `submitted` entry of W (phase, attempt, session, head, document digest, lock); a revision of a production is the next attempt | Nothing in a submission ever changes after it is made |
| Clarification, rework request | **Machine Q** (request: open → answered, superseded, withdrawn) | B needs it; nothing exists |
| (new) Owed effect | **Derived**, not a machine: a launch is owed when the pure `next_launch(W)` says so and no session holds its key | Avoids an outbox table; `next_launch` and the `launch_exists` key exist |
| (new) Blocking condition | **Derived view** per work item: condition, owner, since, last transition, allowed actions | What C shows; computed, never stored |

Decisions **on B's extracted decisions** (accepted, rejected…) are B's review log (RB-L1). A consumes them (§7) and never stores a verdict of its own about them.

## 2. Transition convention

Every transition of W, K, Q (and the lifecycle part of S) is a pure function `step(record, event, now) -> Result<Outcome, Refusal>` in `crates/agents`, applied by the wiring under the existing global lock (`AS:600`) in **one** `ModuleStore::apply`.

| Element | Rule |
|---|---|
| Current state | Read under the lock; the record's revision is `rev = history.len()` (append-only history, so strictly increasing; no new field) |
| Event | A named input: `submit`, `validate`, `resume`, `back-<p>`, `reopen`, `amend`, `end`, `abandon`, `task.set`, `request.open`, `request.answer`… |
| Actor and authority | `pilot` (pilot route, presence), `session <id>` (verified token), `system` (reconciler, close at merge). Each event lists the actors it accepts |
| Expected revision | Pilot events: the **decision id** they answer, or `rev` for events not tied to a decision (`reopen`, `amend`, `abandon`, idle `resume`). Session events: the session's own `(phase, attempt)`, implicit from its record. System events: the obligation key |
| Preconditions | Pure guards over the record and the facts the wiring passes (sessions, prechecks, prerequisites) |
| New state | Returned by `step`; never written by the wiring field by field |
| Refusal | A stable error id and a message; refusals are returned, not stored |
| Effects | Returned as data (`Outcome.effects`); executed after the apply, each idempotent by key; never undo the transition |
| Trace | One history entry per accepted transition: `{rev, at, kind, phase, attempt, by, actor, event, base?, digest?, warnings?}` |
| Recovery and idempotency | The same event key twice → the recorded outcome with `already: true`, no new entry. A late event (its expected revision is gone) → refused with the current state in the message |

**Atomicity.** `ModuleStore::apply` has no compare-and-set (`crates/core/src/module.rs:140-154`); the global file lock is the atomicity, valid for one machine and one store writer per project (RA-T6). A long check (prechecks, tests) runs outside the lock against `(rev, head)`, then the transition re-checks `rev` under the lock (RA-T5).

**Not chosen:** a generic state-machine library (four small machines, all pure enums today), full event sourcing (history is already an append-only log per record; projections stay the records), an outbox table (owed launches are derivable).

## 3. Machine W — work item and phases

```mermaid
stateDiagram-v2
    [*] --> InProgress: first launch creates the record (phase 1)
    state "phase p" as P {
        InProgress --> ToValidate: submit (session of current attempt, prechecks pass) [pilot phase]
        InProgress --> InProgressNext: submit [non-pilot phase] / validate p
        ToValidate --> Validated: validate(decision id, submission digest) / owe launch(p+1)
        ToValidate --> InProgress: resume(decision id, note) / attempt+1, owe launch(p)
        InProgress --> InProgress: resume(rev) when no live session of attempt / attempt+1, owe launch(p)
    }
    ToValidate --> Earlier: back-q(decision id, note) / q in progress, later closed, owe launch(q)
    Validated --> Earlier: reopen(q, rev) / same
    P --> Ended: end [all validated; merged or no PR]
    P --> OutsideCycle: end [PR merged, not all validated] / alert cycle_bypassed
    P --> Abandoned: abandon(rev)
```

Changes against `CH` today are in **bold**.

| From | Event | Actor | Expected | Preconditions | To | Refusal | Effects |
|---|---|---|---|---|---|---|---|
| p `in_progress` | `submit` | session | **its `(p, attempt)` is current, not released** | role of p; prechecks pass at head h; **`rev` unchanged since the prechecks** | p `to_validate` (round+1), or next `in_progress` if p is not pilot-gated | `session_fenced`, `phase_changed`, `precheck_failed`, `phase_transition_refused` | open decision D(p, round, seq); **lock, documents digest and h on the entry**; ask the session to end (RA-S6) |
| p `to_validate` | `validate` | pilot | **D = record.decision; submission digest = the one shown** | sheet: cycle choice, size (today) | p `validated`, next `in_progress` | **`decision_stale`**, `gesture_changed` (sheet, today) | close D; owe launch(next, attempt 1) |
| p `to_validate` | `resume` (note) | pilot | **D** | — | p `in_progress` | `decision_stale` | close D; owe launch(p, attempt+1); note to Q (§6) |
| p `in_progress` | `resume` (note) | pilot | **`rev`** | no live session of p (`idle`, today) | p `in_progress`, attempt+1 | `phase_transition_refused`, **`rev_stale`** | owe launch(p, attempt+1) |
| p `to_validate` | `back-q` (note) | pilot | **D** | q before p | q `in_progress`, later phases `closed` | `decision_stale` | close D; **fence sessions of closed phases**; owe launch(q) |
| any live | `reopen q` | pilot | **`rev`** | q reached | as `back-q` | `rev_stale` | as `back-q` |
| any live | `amend` | pilot | **`rev`** | today's rules | today | `rev_stale` | **fence** sessions of replaced phases |
| any live | `end` | **pilot or system** | `rev` (pilot) | `end_for` (today) | ended / outside cycle | `chantier_not_ended`, **`not_pilot_action`** for a session | fence all; cleanup stays `settle` |
| any live | `abandon` | pilot | **`rev`** | — | abandoned | `rev_stale` | fence all |
| any | `close_merged` | system | branch = last submitter's (today) | gate passes | ended | `close_not_ready` (warning) | — |

`attempt` = `round + 1` while the phase is in progress (the number a launch uses today, `AC:1921`). A session's `(phase, round)` record fields hold its attempt.

| Rule | Requirement | Test |
|---|---|---|
| RA-T1 | Every accepted transition of W appends one trace entry with the fields of §2; the record's `rev` is its history length | Pure: each event → exactly one entry, `rev` +1 |
| RA-T2 | `validate`, `resume` and `back-q` on a waiting phase require the open decision id; `validate` also requires the submission digest shown (head + documents digest). Mismatch → `decision_stale` with the current decision | Pure: pilot answers D(round 1) after a second submit (round 2) → `decision_stale`; wiring: same through the pilot route |
| RA-T3 | The same `(decision id, option)` twice returns the first outcome with `already: true` and no effect; another option on an answered decision → `decision_closed` | Wiring: double `validate` → one entry, one launch; `validate` then `resume` → refused |
| RA-T4 | A session acts on its work item (submit, task, document, request answer) only while its `(phase, attempt)` is the current one and it is not released; otherwise `session_fenced` | Pure + wiring: session of attempt 1 submits after a `resume` → refused |
| RA-T5 | Submit is two-step: prechecks outside the lock record `(rev, head)`; the transition refuses `phase_changed` if `rev` moved. The submission's head is the checked head; later commits of the copy are not part of it | Wiring: a `reopen` lands between precheck and transition → refused; head on the entry = checked head |
| RA-T6 | One store writer per project is assumed and written as a `ponytail:` limit; two devices are out of the MVP | Doc check in the decision record |
| RA-W1 | The table above is the complete transition table of W; any other pair is refused `phase_transition_refused` | Pure: generated pairs (state × event) against the table |
| RA-W3 | A launch for the work item is accepted only when the current phase is `in_progress` (today: role only) | Pure: launch while `to_validate` → `phase_waiting` |

## 4. Owed launch and reconciliation (effects)

An owed launch is `next_launch(W)` (today's pure function) for which **no session record has the key `(work item, phase, attempt)`** (today's `launch_exists` key, `AC:1929`).

```mermaid
stateDiagram-v2
    [*] --> Owed: pilot decision committed
    Owed --> Held: launch reserved (session record with the key)
    Owed --> Refused: launch refused
    Refused --> Owed: transient reason, retry after backoff
    Refused --> Owed: pilot decision (new attempt)
    Owed --> Superseded: a later transition changes (phase, attempt)
    Held --> [*]
    Superseded --> [*]
```

| Id | Requirement | Test |
|---|---|---|
| RA-E1 | After a decision, the wiring drives the owed launch at once (today) **and** the reconciler drives any owed launch at `serve` start and on each refresh tick | Wiring: decision written, launch call fails (sim) → next tick launches once |
| RA-E2 | The key `(work item, phase, attempt)` makes driving idempotent: two drivers, one session | Wiring: drive twice concurrently → one session, one `launch_exists` |
| RA-E3 | Refusal classes: **transient** (`session_cap_reached`, `quota_economy`, `copy_failed`, `launch_failed`, `launcher_cannot_launch`) retry with backoff; **terminal** (`escalation_exhausted`, `cycle_cap_reached`, `story_blocked`, `repo_not_trusted`, `permissions_not_accepted`, `quota_reserved`) wait for the pilot. The last refusal (id, message, time) is stored on the record as one field and shown | Pure: class table; wiring: cap reached → retried when a slot frees; exhausted → not retried |
| RA-E4 | An effect whose key is no longer current (later transition) is never executed; an effect never undoes a committed transition | Wiring: `resume` then `back-sheet` before the reconciler runs → only the sheet launch happens |
| RA-R1 | The reconciler runs at `serve` start before serving, then on each `P_SESSION` tick: owed launches (RA-E1), reserved deadlines (RA-S2), request delivery (RA-Q4) | Wiring: `serve` start with an owed launch and a reserved record past deadline → launch driven, record `lost` |
| RA-R2 | The reconciler is a pure planner (`plan_reconcile(facts) -> Vec<Action>`) plus a wiring executor, like `plan_poll` | Pure: table of facts → actions |
| RA-R3 | The reconciler reports, never repairs silently, a mismatch between the record's `decision` and the open `ph-` items | Wiring: item active with no record decision → reported in `chantier.show` warnings |

## 5. Machine S — session lifecycle

```mermaid
stateDiagram-v2
    [*] --> Reserved: reserve (record, key, no tool reference)
    Reserved --> Running: tool reference written
    Reserved --> Lost: deadline passed / launch error and process not found
    Running --> Ended: observed stopped or not found / pilot stop
    Running --> Lost: pilot declares lost (observation unavailable past deadline)
    Ended --> Running: resume (tool reference may change)
    Lost --> Released
    Ended --> Released: end of work item, retire
    Released --> [*]
```

Under `Running`, the observed words (`active`, `waiting_permission`, `inactive`, `unknown`) stay the poll cache of ST-38a and the `shown` words of ST-70; they never change W.

| Id | Requirement | Test |
|---|---|---|
| RA-S1 | Lifecycle states `reserved`, `running`, `ended`, `lost`, `released` are stored; `lost` and `ended` are not live and do not count toward the cap | Pure: `live()` table |
| RA-S2 | A `reserved` session without a tool reference after `D_RESERVE` (120 s, the `RESUMING_MS` precedent) becomes `lost` | Pure: deadline boundary at 120 000 and 120 001 ms; wiring: phantom no longer blocks `resume` |
| RA-S3 | A launch error never deletes a record whose process may exist: the background session is already named after the Anvil session (`LaunchSpec.name`, looked up by name in `claude_code.rs:394-399`); the error path looks that name up again, stops the entry if found, and marks the session `lost` either way (a timeout is the case to cover: `LAUNCH_TIMEOUT` returns before the name is read) | Wiring: sim launcher starts then errors → stop called, record `lost`, copy kept |
| RA-S4 | A session is **fenced** when its `(phase, attempt)` is not the current one of its work item, or the work item is final (derived); fenced sessions are refused every work-item action (RA-T4) | Pure: fenced table |
| RA-S5 | When the tool list cannot be read for `D_OBSERVE` (5 min), the work items show `observation_unavailable since T`; the pilot may declare a running session lost (presence, confirmation) | Wiring: failed reads for 5 min → condition; declare lost → `idle` true |
| RA-S6 | An accepted submit sends the session one closing line ("handed over; stop"); stopping fenced sessions automatically at their next idle is AR-A5 | Wiring: submit → push queued to the session |

## 6. Machine K — tasks, and Machine Q — requests

**K** is ST-197's task machine (`todo`, `in_progress`, `done`, `blocked`; `Removed` on replan; approved D-19), kept as written, plus:

| Id | Requirement | Test |
|---|---|---|
| RA-K1 | Tasks and plan meta live in the store (ST-197 RG-197-1, 5, 6, 8, 10, 11), and `task.set` from a session follows RA-T4. Two sessions cannot both move tasks: only the current attempt's session can | Wiring: two sessions, the fenced one's `task.set` refused |
| RA-K2 | Sheet, DA and review documents are store revisions (ST-197 RG-197-2..4, 9); a submission records the digest of the latest revision of each kind; the `sheet` digest replaces `sha256(commit, file)` in `sheet_digest` | Wiring: revision after submit → `doc_not_open`; validate binds to the digest |
| RA-K3 | No code path reads `state.json` for a work item created after the cutover; in-flight stories keep the old path until they end (ST-197 D-14, DA-13) | Deleting the readers is the check (RG-197-15) |

**Q** — a request from the pilot (or from B on the pilot's behalf) to the agents of a work item.

```mermaid
stateDiagram-v2
    [*] --> Open: request.open (B event or pilot)
    Open --> Answered: answer (session of current attempt, or pilot / human author)
    Open --> Superseded: the review revision it targets is no longer current (B)
    Open --> Withdrawn: pilot withdraws
    Answered --> [*]
    Superseded --> [*]
    Withdrawn --> [*]
```

Delivery is not a state: `delivered_to`, `tries`, `last_error` are fields; who should receive it is derived (the current attempt's live session).

| Id | Requirement | Test |
|---|---|---|
| RA-Q1 | Record `agents/request/<id>`: `kind` (`clarification`, `rework`), work item, `source` (`pr`, `decision`, `review_revision`, `event`), question, state, answers, `delivered_to`, `tries` | Schema test |
| RA-Q2 | Ids: a clarification uses B's request id; a rework uses `rw-<decision>-<review revision>`. Opening twice with the same id is a no-op | Wiring: the same B event twice → one request |
| RA-Q3 | A request with no work item for its PR stays `open` and is shown `unrouted` to the pilot | Wiring: PR with no `review` locator |
| RA-Q4 | Delivery: to the current attempt's live session through the existing push path; up to 5 tries, then `delivery_failed` on the request (shown); no live session → the request waits, shown with owner pilot and actions "answer yourself", "resume the work item". A new session of the work item gets the open requests in its launch message | Wiring: session lost → request kept; resume → launch message lists it |
| RA-Q5 | `agents.request.answer {request, event, text \| head}`: the current attempt's session or the pilot; idempotent on `event`; a second answer to an answered request is kept as history and returns `already_answered`; an answer to a superseded request is history only | Wiring: duplicate answer; late answer after supersede |
| RA-Q6 | A `rejected` review (B) opens a rework request and a pilot-owned condition; A never reopens a phase by itself; the pilot's `back-<phase>` may cite the request, which marks it answered | Wiring: rejected → condition; back-code with request → answered |
| RA-Q7 | Requests survive restarts (store records) and are never deleted | Wiring: restart → same requests |

## 7. Work item view and allowed actions (contract with C)

| Id | Requirement | Test |
|---|---|---|
| RA-C1 | `agents.chantier.show` and `.list` return per work item `blocking: {condition, owner, since, detail}`, `last_transition: {rev, kind, phase, by, at}`, `actions: [{action, label, expects: {decision?, rev?, digest?}}]`, computed by one pure function from the record, sessions, requests and prerequisites | Pure: one test per condition row of [04 §6](04-architecture.md#6-contract-with-c-readable-states-and-allowed-actions) |
| RA-C2 | Every action listed is accepted by the server if sent with the listed `expects`, and every action not listed is refused | Wiring: property over generated records |
| RA-W2 | Conditions in priority order: `ended`, `waiting_pilot`, `launch_refused`, `launch_pending`, `no_live_session`, `observation_unavailable`, `limit_until`, `request_open`, `prerequisite_open`, `law_changed_since_plan`, `merged_outside`, `working` | Pure: priority table |
| RA-W4 | Prerequisites are checked in the common launch path (`launch_of`) for hand and machine launches; "finished" = work item ended `ended`; a reopened prerequisite gives `prerequisite_open` and refuses the next launch of its dependents (`story_blocked`) | Wiring: machine launch with an open prerequisite → refused, condition shown |
| RA-W5 | `no_live_session` (phase in progress, owed launch held, no live session of the attempt), `limit_until <t>` (limit hit on the attempt's session), `launch_refused <id>` are pilot-owned conditions with `resume` among the actions | Wiring: session lost → condition, `resume` listed and accepted |
| RA-W6 | Nothing owned by the pilot advances without a pilot event: no timeout validates, resumes or ends | Pure: no system event accepts `validate`, `resume`, `back`, `reopen` |
| RA-W7 | A PR whose snapshot reads merged while its work item is live gives `merged_outside`; the action is `end` (ST-197 DA-14 kept: the pilot ends it) | Wiring: snapshot merged → condition |

## 8. Invariants (true whatever the order of events)

| Id | Invariant | Checked by |
|---|---|---|
| INV-A1 | At most one session record per `(work item, phase, attempt)` | RA-E2 test; law `cycle.law` |
| INV-A2 | A pilot-gated phase becomes `validated` only through a pilot event naming the open decision | RA-T2 test; law |
| INV-A3 | The record's `decision` names the only active `ph-` item of the work item, or none | RA-R3 |
| INV-A4 | Only a non-fenced session changes a phase, task, document or request of its work item | RA-T4, RA-K1 |
| INV-A5 | No session exit, death or silence changes W, K or Q | Pure: S events have no W effect; law refusal |
| INV-A6 | Every live work item whose current phase is `in_progress` has a live session of the attempt, or an owed launch, or a pilot-owned blocking condition (never "nothing") | Property test over generated facts |
| INV-A7 | A request never disappears and is answered at most once | RA-Q5, RA-Q7 |
| INV-A8 | An effect is executed only while its key is current; executing it twice changes nothing | RA-E2, RA-E4 |
| INV-A9 | `rev` strictly increases; history entries are never rewritten | RA-T1 |
| INV-A10 | A shown guarantee carries the revision it was computed on; a different current revision shows it `stale` | RA-G3 |

INV-A1, A2, A5 and the W transition table are written as `laws/cycle.law` (`\rigor Full`, with `\transition` rules and `\initial`, so the bounded model check explores it) and exercised by the pure tests through `rt::when` with distinct cases (RA-G1): the cycle tests the language on itself.

## 9. Required scenarios

| # | Case | Expected | Test |
|---|---|---|---|
| 1 | Session dies during a task | Session `ended`/`lost`; phase unchanged; task keeps its status; `no_live_session` with `resume` | Wiring: sim poll returns absent |
| 2 | Session ends without a usable return | Same as 1 plus the ST-194 alert; no phase change | Wiring |
| 3 | Server restarts during a validation | Decision committed or not (one apply); at start the reconciler drives the owed launch once | Wiring: crash between apply and launch (fault injection in sim launcher) |
| 4 | Event received twice | `already: true`, one entry, one effect (RA-T3, RA-E2, RA-Q2, RA-Q5) | Wiring |
| 5 | Event received late | `decision_stale`, `session_fenced`, `rev_stale`, or history only (answers) | Pure + wiring |
| 6 | Two sessions claim the same task | Only the current attempt's session moves tasks; a second launch for the attempt is `launch_exists` | Wiring |
| 7 | Rule changed after the plan was validated | `law_changed_since_plan` shown; code submit refused in Full (RA-G5) | Wiring: edit the `.law` at the copy head |
| 8 | Prerequisite reopened | `prerequisite_open` on dependents; their next launch refused | Wiring |
| 9 | Production refused (pilot `back` or `resume`, or B `rejected`) | New attempt; note or rework request delivered; old attempt fenced | Wiring |
| 10 | Pilot absent | Nothing pilot-owned advances; conditions list the waiting items | Pure (RA-W6) |
| 11 | Resource exhausted (cap, quota) | Owed launch `launch_refused` transient → retried; terminal → waits for the pilot | Wiring |
| 12 | Provider unavailable | `observation_unavailable` after 5 min; launches refused transient; pilot may declare lost | Wiring |
| 13 | Interruption and resume | `resume` → attempt+1, previous session fenced, open requests in the launch message | Wiring |
| 14 | HEAD changes after a decision | The next copy starts at the stored submission head (today's `tip`); commits after the checked head are not part of the submission; a stale `validate` is refused by the digest | Wiring |
| 15 | PR merged outside Anvil | `merged_outside`, action `end`; no automatic close | Wiring with a sim PR snapshot |
| 16 | Clarification whose session disappeared | Request kept, `open`, owner pilot; answered by the pilot or delivered to the next session | Wiring |

## 10. C-TDD guarantees

| Id | Requirement | Test |
|---|---|---|
| RA-G1 | Activations count **distinct cases** (`hit<TAB>id<TAB>case`), never raw lines; the case key comes from the production input. The `agents`, `task`, `document` and `cycle` laws reach their minimum with production code paths | Engine test: 10 identical hits = `1 of 10`; `law verify` on `main` passes for these domains |
| RA-G2 | Code submit runs the tests tagged by the cited rules and `law verify` for their domains; a failing test or a blocking verdict refuses (`tests_failed`, `law_blocking`) | Wiring: a red cited test at code submit → refused |
| RA-G3 | Verdicts are store records keyed `(repo, head, clean tree, law hash, spec hash)`; `law status` and `chantier.show` compute `stale` against the current revision; the `law-verdicts.json` file goes | Wiring: verify, edit the law → `stale` |
| RA-G4 | The skeleton lock is a store record written in the `submitted` apply (ST-197 RG-197-11). In Light, the lock is sealed at sheet validation over the red tests committed by the sheet session (AR-A3) | Wiring: Light code submit that edits a sealed test → `sealed_changed` |
| RA-G5 | Sheet validation records the law and spec hashes of the domains it cites; a later difference shows `law_changed_since_plan` and refuses code submit in Full until the pilot acknowledges (AR-A7) | Wiring |
| RA-G6 | `chantier.show` returns `gates: [{phase, check, kind: enforced \| warning \| convention, result, revision}]`. Conventions listed: DA content, review quality, `ponytail-review` run, "wrong case tried", mutation (suspended) | Pure: the table equals the checks wired in `check_submit` |
| RA-G7 | Diagnostics: `{file, range: {start: {line, col}, end?}, code, severity, source: parse \| sort \| model \| resolve \| trace \| verdict \| precheck \| lock, message}`; a finding about a whole file has `range: null` and says so | Pure: every diagnostic kind carries a file; ranges 1-based |
| RA-G8 | Per domain, `explored: {states}` or `not_explored: reason`; never a bare "model checked" | Pure |
| RA-G9 | Four guarantee words, never merged: test passed (run, revision), rule exercised (distinct cases of minimum), model checked (bounded, states, bound), proof (none in the MVP). B's `Guarantee` (law `pass`…`drift`) maps one to one; `verify` emits `Drift` itself instead of refusing before running | Pure: mapping table; `verify` on a drifted law → `Drift` verdicts |

## 11. Contract with B (requirements on A)

| Id | Requirement | Test |
|---|---|---|
| RA-B1 | A consumes B's review records (`decision.reviewed`, `.clarification_requested`, `.clarified`, `report.published`) from the store by a consumer in CLI wiring, idempotent on event id, at each refresh tick and on demand; no direct call between `anvil-diff` and `anvil-agents` | Wiring: the same event twice → one effect; restart → no loss |
| RA-B2 | A writes `work.submitted {work item, phase, attempt, head, pr}` on each submit so B can relate a "new head" answer and refresh | Wiring |
| RA-B3 | PR → work item uses the `review` locator first, then the last submitter's branch (ST-197 D-16) | Wiring |
| RA-B4 | A exposes cycle documents as `cycle_doc_revision` refs `(story, kind, n, digest)` for B's evidence (RB-E1) | Schema |

## Out of the MVP

Automatic resume of dead sessions; pilot notifications (C); several writing devices; ST-197 PR 4 (generated `zones.toml`, hooks; AR-A1); model checking of Rust code; proofs; a general workflow engine.
