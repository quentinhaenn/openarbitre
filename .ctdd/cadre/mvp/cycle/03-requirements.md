# A · Framing 3 — State machines and requirements

[Gaps](02-gaps.md) · Revision 2, after the [devil's advocate](06-da-review.md). Every requirement names its test. "Pure test" = a test of `crates/agents` rules with no store; "wiring test" = `crates/cli` with `SimStore`, the sim launcher and a pinned clock; "live" = ignored test run by hand with a reason and a story id.

## 1. Entities: what the code supports

The brief's list is a hypothesis. Read against the code, it reduces to **four machines, one owner rule and two derived views**:

| Brief's entity | Decision | Why |
|---|---|---|
| Story / work item | **Machine W** (the existing `Chantier`: live → ended, outside cycle, abandoned) | Exists, pure, tested (`CH`) |
| C-TDD phase | **Inside W** (closed, in progress, to validate, validated) | Phases change only with the work item's history; a separate machine would duplicate `CH` |
| Attempt | **Not a machine: an identity.** The `rev` of the history entry that put the current phase in progress (§2) | The only key that is unique across `amend` and never reused (DA-A01) |
| Task | **Machine K** (ST-197 table, approved D-19) plus the owner rule | Approved design, never built |
| Agent session | **Machine S** (reserved → running → ended, lost → released); the observed words stay a cache under `running` | `State` today mixes observation and lifecycle |
| Human decision on a phase | **Inside W**: the open decision is the `to_validate` phase; the pilot's event expects `rev` | One staleness scheme (DA-A12) |
| Production, submission, revision | **Not a machine**: a submission is an immutable `submitted` entry (phase, attempt, session, head, document digest); a revision of a production is a later attempt | Nothing in a submission changes after it is made |
| Clarification, rework | **B's** (RB-L3, L4, L6 at `f9129cfa`). A owns **delivery** only: a record per request, and a derived condition for an outstanding rejection | One owner per record (DA-A03) |
| Owed launch | **Derived**: the current phase is in progress and no session record holds the current attempt | Hand and machine launches share the key |
| Blocking condition | **Derived view** per work item: condition, owner, since, last transition, allowed actions | What C shows; computed, never stored |

## 2. Transition convention

Every transition of W and K, and the lifecycle part of S, is a pure function `step(record, event, now) -> Result<Outcome, Refusal>` in `crates/agents`, applied by the wiring under the existing global lock (`AS:600`) in **one** `ModuleStore::apply`.

| Element | Rule |
|---|---|
| Current state | Read under the lock. W's revision is `rev = history.len()`: history is append-only, so `rev` only grows; a transition appends at least one entry (`finish(OutsideCycle)` appends two) |
| Event | A named input: `submit`, `validate`, `resume`, `back-<p>`, `reopen`, `amend`, `end`, `abandon`, `task.set`… |
| Actor and authority | `pilot` (pilot route, presence), `session <id>` (verified token), `system` (reconciler, close at merge). Each event lists the actors it accepts |
| Expected revision | Pilot events on W: `rev` (the W analogue of `seen.version`, `serve/gate.rs:205-208`), plus the submission digest for `validate`. Session events: the session's own attempt, from its record. System events: the attempt they drive |
| Preconditions | Pure guards over the record and the facts the wiring passes (sessions, prechecks, prerequisites) |
| New state | Returned by `step`; never written field by field by the wiring |
| Refusal | A stable error id and a message; returned, not stored |
| Effects | Returned as data, executed after the apply, idempotent by key, never undo the transition |
| Trace | W history entries `{at, kind, phase, by, actor, event, attempt, base?, digest?, warnings?}`; `event` = `<expected rev>:<option>` for pilot events. K writes its own records, never W's history (so tasks never move `rev`). Fields that are not W transitions (`alert`, `review`, `launch_refused`) change without an entry and are never guarded by `rev` |
| Idempotency | A pilot event whose `event` key is already in history returns the recorded outcome with `already: true` and no new entry; any other stale `rev` is refused `rev_stale` with the current state |

**Attempt.** The attempt of the current phase is the `rev` (index) of the latest entry of kind `created`, `validated`, `resumed`, `reopened` or `amended` that left that phase `in_progress`. It is unique for the record's life, including after `amend` (which appends), and is never reused: a later such entry supersedes it. Session records carry `attempt` (new field; `round` stays for display).

**Atomicity.** `ModuleStore::apply` has no compare-and-set (`crates/core/src/module.rs:140-154`); the global file lock is the atomicity, for one machine and one store writer per project (RA-T6). Long checks (prechecks, tests) run outside the lock against `rev`, then the transition re-checks `rev` under the lock (RA-T5).

**Not chosen:** a generic state-machine library, full event sourcing, an outbox table, a timer-based expiry.

## 3. Machine W — work item and phases

```mermaid
stateDiagram-v2
    [*] --> InProgress: first launch creates the record (phase 1, attempt = rev of "created")
    state "phase p" as P {
        InProgress --> ToValidate: submit (session of the current attempt, prechecks pass, rev unchanged) [pilot phase]
        InProgress --> InProgressNext: submit [non-pilot phase] / p validated, next attempt
        ToValidate --> Validated: validate(rev, submission digest) / next phase, new attempt
        ToValidate --> InProgress: resume(rev, note) / new attempt
        InProgress --> InProgress: resume(rev) when the attempt's sessions are all ended or lost / new attempt
    }
    ToValidate --> Earlier: back-q(rev, note) / q in progress, later closed, new attempt
    Validated --> Earlier: reopen(q, rev) / same
    P --> P: amend(rev) / replaced phases, new attempt
    P --> Ended: end [all validated; merged or no PR]
    P --> OutsideCycle: end [PR merged, not all validated] / alert cycle_bypassed
    P --> Abandoned: abandon(rev)
```

Changes against `CH` today are in **bold**. "New attempt" = the entry appended becomes the attempt.

| From | Event | Actor | Expected | Preconditions | To | Refusal | Effects |
|---|---|---|---|---|---|---|---|
| p `in_progress` | `submit` | session | **its attempt is current; not released** | role of p; prechecks pass at head h; **`rev` unchanged since the prechecks** | p `to_validate`, or next `in_progress` if p is not pilot-gated | **`session_fenced`**, **`phase_changed`**, `precheck_failed`, `phase_transition_refused` | **entry carries attempt, h, documents digest**; the session is told it handed over (RA-S6) |
| p `to_validate` | `validate` | pilot | **`rev`; submission digest shown** | sheet: cycle choice, size (today) | p `validated`, next `in_progress` | **`rev_stale`**, `gesture_changed` (digest) | launch owed (new attempt) |
| p `to_validate` | `resume` (note) | pilot | **`rev`** | — | p `in_progress` | `rev_stale` | launch owed |
| p `in_progress` | `resume` (note) | pilot | **`rev`** | every session record of the attempt `ended` or `lost` (today: none live) | p `in_progress` | `phase_transition_refused`, `rev_stale` | launch owed |
| p `to_validate` | `back-q` (note) | pilot | **`rev`** | q before p | q `in_progress`, later `closed` | `rev_stale` | launch owed; sessions of other attempts fenced |
| any live | `reopen q` | pilot | **`rev`** | q reached | as `back-q` | `rev_stale` | as `back-q` |
| any live | `amend` | pilot | **`rev`** | today's rules | today | `rev_stale` | **launch owed** for the first replaced phase |
| any live | `end` | **pilot or system** | `rev` (pilot) | `end_for` (today) | ended / outside cycle | `chantier_not_ended`, **`not_pilot_action`** for a session | fence all; cleanup stays `settle` |
| any live | `abandon` | pilot | **`rev`** | — | abandoned | `rev_stale` | fence all |
| any | `close_merged` | system | branch = last submitter's (today) | gate passes (RA-T7) | ended | `close_not_ready` (warning) | — |

| Rule | Requirement | Test |
|---|---|---|
| RA-T1 | Every accepted W transition appends at least one entry with the fields of §2; `rev` = history length; the attempt of the current phase is computed as in §2 | Pure: each event → entries appended, attempt = index of the putting entry, also after `amend` |
| RA-T2 | Every pilot event on W carries `rev`; `validate` also carries the submission digest shown (head + documents digest). A different `rev` → `rev_stale` with the current state; a different digest → `gesture_changed` (today's id) | Pure: pilot answers at rev 4 after a second submit (rev 6) → `rev_stale`; wiring: same through the pilot route |
| RA-T3 | A pilot event whose `event` key is in history returns its outcome with `already: true`, no entry, no effect | Wiring: double `validate` → one entry, one launch |
| RA-T4 | A session acts on its work item (submit, task, request answer) only while its attempt is current and it is not released; otherwise `session_fenced` | Pure + wiring: the attempt-1 session submits after a `resume` → refused |
| RA-T5 | Submit is two-step: prechecks outside the lock record `rev` and head; the transition refuses `phase_changed` if `rev` moved; the submission's head is the checked head | Wiring: a `reopen` lands between precheck and transition → refused |
| RA-T6 | One store writer per project is assumed and written as a `ponytail:` limit | Decision record |
| RA-T7 | **The cycle gate of a work item also requires the PR head to equal the head of its last validated submission** (`pr_head_not_submitted`). Every Anvil merge path consults it: the gesture merges (`merge_gate_in`, today) and **`prs.merge`, which consults no cycle gate today** (through B's merge gate, §11) | Wiring: push after hand-over → merge refused; `prs.merge` of a work item with an unvalidated phase → refused |
| RA-W1 | The table above is the complete transition table of W; any other pair is refused `phase_transition_refused` | Pure: generated pairs (state × event) against the table |
| RA-W3 | A launch for the work item is accepted only when the current phase is `in_progress` | Pure: launch while `to_validate` → `phase_waiting` |

## 4. Owed launch and reconciliation

Owed ⇔ the work item is live, the current phase is `in_progress`, and **no session record holds the current attempt**. The key `(work item, attempt)` replaces `(phase, round + 1)` in `launch_gate` (`AC:1929`). A hand launch and a machine launch of the same attempt are the same launch.

```mermaid
stateDiagram-v2
    [*] --> Owed: an entry puts the phase in progress (new attempt)
    Owed --> Held: a session record is reserved with the attempt
    Owed --> Refused: launch refused (reason stored on the work item)
    Refused --> Owed: transient reason, retry after backoff
    Held --> Owed: the record is deleted (launch error, process proven absent)
    Owed --> Superseded: a later entry makes another attempt current
    Held --> [*]
    Superseded --> [*]
```

| Id | Requirement | Test |
|---|---|---|
| RA-E1 | The wiring drives the owed launch right after a decision (today), and the reconciler drives any owed launch | Wiring: decision written, launch call fails (sim) → next reconcile launches once |
| RA-E2 | The key `(work item, attempt)` makes driving idempotent: two drivers, one session; `launch_exists` from a driver is success, not a refusal | Wiring: drive twice concurrently → one session |
| RA-E3 | Refusal classes: **transient** (`session_cap_reached`, `quota_economy`, `copy_failed`, `launch_failed`, `launcher_cannot_launch`) retry with backoff; **terminal** (`escalation_exhausted`, `cycle_cap_reached`, `story_blocked`, `repo_not_trusted`, `permissions_not_accepted`, `quota_reserved`) wait for the pilot. The last refusal `{id, message, at}` is one field on the work item | Pure: class table; wiring: cap → retried when a slot frees; exhausted → not retried |
| RA-E4 | `launch_gate` takes the expected attempt; a driver whose attempt is no longer current does nothing | Wiring: `resume` then `back-sheet` before the reconciler runs → only the sheet launch |
| RA-R1 | `agents.reconcile` (pilot or system, CLI and MCP) runs owed launches, lost detection (RA-S2) and delivery (§6); `serve` calls it before serving, then each `P_SESSION` tick | Wiring: start with an owed launch and a dead launcher's record → launch driven, record handled |
| RA-R2 | The reconciler is a pure planner `plan_reconcile(facts) -> Vec<Action>` plus a wiring executor (the `plan_poll` pattern) | Pure: table of facts → actions |
| RA-R3 | The reconciler reports (never repairs) a mismatch between the record's `decision` and the active `ph-` items | Wiring: item active, no record decision → warning on `show` |

## 5. Machine S — session lifecycle

```mermaid
stateDiagram-v2
    [*] --> Reserved: reserve (record with attempt, launch lease held)
    Reserved --> Running: tool reference written, lease released
    Reserved --> [*]: launch error, no named entry found (record deleted, key free)
    Reserved --> Lost: lease free and no tool reference (launcher died) / named entry stopped if found
    Running --> Ended: observed stopped or not found / pilot stop
    Running --> Lost: pilot declares lost (observation unavailable)
    Ended --> Running: resume (same attempt only while it is current)
    Lost --> Released
    Ended --> Released: end of work item, retire
    Released --> [*]
```

Under `Running`, the observed words (`active`, `waiting_permission`, `inactive`, `unknown`) stay the poll cache of ST-38a and the `shown` words of ST-70; they never change W.

| Id | Requirement | Test |
|---|---|---|
| RA-S1 | Stored lifecycle: `reserved` (no tool reference), `running`, `ended` (`stopped`, `not_found`), `lost`, `released`. `lost` and `ended` are not live and do not count toward the cap; a `lost` record still holds its attempt | Pure: `live()` table |
| RA-S2 | The launching process holds a lease (`lease::take`, the `agents.exec.recover` pattern, `agents_exec.rs:386-409`) on the session from `reserve` to `started`. A reserved record whose lease is free is `lost`: no timer | Wiring: process dies after reserve → next reconcile marks `lost`; a slow live launch is never marked |
| RA-S3 | A launch error looks the named background session up (`LaunchSpec.name`, `claude_code.rs:394-399`): found → stop it; then, if the lookup could run, delete the record (key free, today's `undo`); if the lookup could not run, mark `lost` (key held, pilot decides) | Wiring: sim starts then errors → stop called, record deleted, owed launch retried; lookup fails → `lost` |
| RA-S4 | A session is **fenced** when its attempt is not current or its work item is final (derived); fenced sessions are refused every work-item action (RA-T4) | Pure: fenced table |
| RA-S5 | When the tool list cannot be read for `D_OBSERVE` (5 min), work items show `observation_unavailable since T`; the pilot may declare a running session `lost` (presence, confirmation) | Wiring: failed reads for 5 min → condition; declare lost → `resume` accepted |
| RA-S6 | An accepted submit queues one closing push to the session ("handed over; stop"); automatic stop of fenced sessions at their next idle is AR-A5 | Wiring: submit → push queued |

## 6. Machine K — tasks; delivery of B's requests

**K** is ST-197's task machine (`todo`, `in_progress`, `done`, `blocked`; `Removed` on replan; approved D-19), kept as written, plus:

| Id | Requirement | Test |
|---|---|---|
| RA-K1 | Tasks and plan meta live in the store (ST-197 RG-197-1, 5, 6, 8, 10, 11); `task.set` from a session follows RA-T4: only the current attempt's session moves tasks | Wiring: two sessions, the fenced one's `task.set` refused |
| RA-K2 | Sheet, DA and review documents are store revisions (ST-197 RG-197-2..4, 9); a submission records the digest of the latest revision of each kind; that digest replaces `sha256(commit, file)` as the `validate` digest | Wiring: revision after submit → `doc_not_open`; validate binds to the digest |
| RA-K3 | No code path reads `state.json` for a work item created after the cutover; in-flight stories keep the old path until they end (ST-197 D-14, DA-13) | Deleting the readers is the check (RG-197-15) |

**Cut from the brief, for the pilot to confirm (AR-A12):** a per-task "awaiting verification" state (verification stays the code-submit prechecks plus the pilot's validation of the phase), and concurrent tasks inside one story (one session per attempt; the same answer ST-139 gave to an oversized pack: "solved by shorter stories, never by a machine change", `ST-139/01_story.md:20`). Stories run concurrently, tasks inside a story do not.

**Delivery.** B owns clarification requests, answers and rejections (RB-L3, L4, L6 at `f9129cfa`). A delivers them to the right session and shows them.

| Id | Requirement | Test |
|---|---|---|
| RA-Q1 | `agents/delivery/<request id>` `{work item, delivered_to, attempt, tries, last_error, at}`: the only A record about a request; created when A reads an open request of B for a PR of the work item | Schema; same B request twice → one record |
| RA-Q2 | A request whose PR maps to no work item is shown `unrouted` | Wiring: PR with no `review` locator |
| RA-Q3 | Delivery: to the current attempt's live session through the existing push path, up to 5 tries, then `delivery_failed` shown; no live session → it waits, owner pilot, actions "answer yourself" (B's UI) and "resume the work item"; a new session of the work item gets every open request in its launch message, with the tasks whose files intersect the decision's fragments | Wiring: session lost → request still shown; resume → launch message lists it and the task |
| RA-Q4 | `agents.request.answer {request, event, text \| head}`: A checks the caller is the current attempt's session (RA-T4), then forwards to B's answer action as that session; B enforces idempotency and late answers (RB-L3) | Wiring: fenced session → `session_fenced`; forwarded call recorded by B's fixture |
| RA-Q5 | `rejection_outstanding` is derived from B's rejection state of the work item's PR (RB-L6): shown while B says outstanding, cleared only when B says cleared. An agent's new attempt never clears it. `back-<phase>` may cite the decision in its note | Wiring with B's state function on fixtures: rejected → stale → withdrawn → still shown |
| RA-Q6 | Delivery records survive restarts and are never deleted | Wiring: restart → same records |

## 7. Work item view and allowed actions (contract with C)

| Id | Requirement | Test |
|---|---|---|
| RA-C1 | `agents.chantier.show` and `.list` return per work item `blocking: {condition, owner, since, detail}`, `last_transition: {rev, kind, phase, by, at}`, `attempt`, `actions: [{action, label, expects: {rev, digest?}}]`, from one pure function over the record, sessions, delivery records, B's rejection state and prerequisites | Pure: one test per condition row of [04 §6](04-architecture.md#6-contract-with-c-readable-states-and-allowed-actions) |
| RA-C2 | For the facts the view read, a listed W action sent with its `expects` is accepted unless a named external fact changed since (presence, cap, quota, limit time, liveness), and then it is refused with that fact's id; an unlisted W action is refused. Hand launch, attach and send are outside the view | Wiring: property over generated records; one test per named external fact |
| RA-W2 | Conditions in priority order: `ended`, `waiting_pilot`, `rejection_outstanding`, `launch_refused`, `launch_pending`, `no_live_session`, `observation_unavailable`, `limit_until`, `request_open`, `prerequisite_open`, `prerequisite_abandoned`, `prerequisite_not_started`, `law_changed_since_plan`, `merged_outside`, `working` | Pure: priority table |
| RA-W4 | Prerequisites are checked in `launch_of` (hand and machine launches). Finished = work item `ended` or `outside_cycle`; `abandoned` → `prerequisite_abandoned`; no record → `prerequisite_not_started`; a reopened prerequisite → `prerequisite_open`. Each refuses the next launch of its dependents (`story_blocked`) | Wiring: one test per case |
| RA-W5 | `no_live_session` (records of the attempt exist, none live), `limit_until <t>`, `launch_refused <id>` are pilot-owned with `resume` among the actions | Wiring: session lost → condition, `resume` listed and accepted |
| RA-W6 | Nothing owned by the pilot advances without a pilot event: no timeout validates, resumes, ends or declares lost | Pure: no system event accepts these |
| RA-W7 | A PR whose snapshot reads merged while its work item is live gives `merged_outside`; the action is `end` (ST-197 DA-14 kept) | Wiring: snapshot merged → condition |

## 8. Invariants (true whatever the order of events)

| Id | Invariant | Checked by |
|---|---|---|
| INV-A1 | At most one session record holds a given `(work item, attempt)` | RA-E2; law `cycle.law` |
| INV-A2 | A pilot-gated phase becomes `validated` only through a pilot event whose `rev` is the record's | RA-T2; law |
| INV-A4 | Only a non-fenced session changes a phase, task or delivery of its work item | RA-T4, RA-K1 |
| INV-A5 | No session exit, death or silence changes W or K | Pure: S events have no W effect; law |
| INV-A6 | For a live work item whose current phase is `in_progress`, exactly one holds: no record holds the attempt (owed launch, or `launch_refused`), a record holds it and is live (working), or records hold it and none is live (`no_live_session`). Each case has a condition; none is "nothing" | Property test over the whole W table, including `amend`, non-pilot phases and `launch_exists` |
| INV-A7 | A delivery record never disappears | RA-Q6 |
| INV-A8 | An effect runs only while its attempt is current; running it twice changes nothing | RA-E2, RA-E4 |
| INV-A9 | `rev` only grows; history entries are never rewritten | RA-T1 |
| INV-A10 | A shown guarantee carries the revision it was computed on; a different current revision shows it `stale` | RA-G3 |

The record's `decision` field naming the only active `ph-` item is a reported check (RA-R3), not an invariant. INV-A1, A2, A5 and the W table are written as `laws/cycle.law` (`\rigor Full`, `\transition` rules with `\initial`, so the bounded model check explores it) and tagged by the pure tests.

## 9. Required scenarios

| # | Case | Expected | Test |
|---|---|---|---|
| 1 | Session dies during a task | Session `ended`/`lost`; phase and task unchanged; `no_live_session` with `resume` | Wiring: sim poll returns absent |
| 2 | Session ends without a usable return | Same as 1 plus the ST-194 alert | Wiring |
| 3 | Server restarts during a validation | Decision committed or not (one apply); at start `agents.reconcile` drives the owed launch once | Wiring: fault injection between apply and launch |
| 4 | Event received twice | `already: true`, one entry, one effect (RA-T3, RA-E2, RA-Q1) | Wiring |
| 5 | Event received late | `rev_stale`, `session_fenced`, or history only on B's side | Pure + wiring |
| 6 | Two sessions claim the same task | Only the current attempt's session moves tasks; a second launch of the attempt is the same launch | Wiring |
| 7 | Rule changed after the plan was validated | Full: `law_locked` at code submit after the skeleton (today); before it, and in Light: `law_changed_since_plan` (RA-G5) | Wiring |
| 8 | Prerequisite reopened or abandoned | `prerequisite_open` / `prerequisite_abandoned`; next launch refused | Wiring |
| 9 | Production refused (pilot `back`/`resume`, or B rejection) | New attempt; note delivered; old attempt fenced; B's rejection still shown until a human clears it | Wiring |
| 10 | Pilot absent | Nothing pilot-owned advances; conditions list what waits | Pure (RA-W6) |
| 11 | Resource exhausted | Transient refusal retried; terminal waits for the pilot | Wiring |
| 12 | Provider unavailable | `observation_unavailable` after 5 min; transient launch refusals | Wiring |
| 13 | Interruption and resume | `resume` → new attempt, old session fenced, open requests in the launch message | Wiring |
| 14 | HEAD changes after a decision | Next copy starts at the stored submission head; a push after the hand-over cannot merge (RA-T7); a stale `validate` refused | Wiring |
| 15 | PR merged outside Anvil | `merged_outside`, action `end` | Wiring with a sim PR snapshot |
| 16 | Clarification whose session disappeared | Delivery waits, request shown with owner pilot; delivered to the next session | Wiring |
| 17 | `amend` re-adds a phase already run | New attempt, launch owed, old sessions fenced (DA-A01) | Pure + wiring |
| 18 | Launcher process dies between reserve and start | Lease free → `lost`; named entry stopped if found | Wiring |

## 10. C-TDD guarantees

| Id | Requirement | Test |
|---|---|---|
| RA-G1 | Activations count **distinct case keys**, each computed by `rt::case(&input)` (a hash of the input's debug form), never a free string; every `\example` of the `.spec` must be read. The calls live in tests (dev-dependency `anvil-ctdd/rt`). The `agents`, `task`, `document`, `cycle` laws reach their minimum | Engine: 10 identical inputs → `1 of 10`; `law verify` on `main` passes for these domains |
| RA-G2 | **Measured first:** the cost of running the cited tagged tests and `law verify` for their domains at code submit is measured on one real story. Under the threshold the pilot sets, both refuse (`tests_failed`, `law_blocking`); above it, they stay a listed pre-PR check, shown `convention` in `gates` | The measurement recorded in the story; then a wiring test of the chosen form |
| RA-G3 | Verdicts are store records keyed `(repo, head, clean tree, law hash, spec hash)`; `law status` and `chantier.show` compute `stale` against the current revision; `law-verdicts.json` goes | Wiring: verify, edit the law → `stale` |
| RA-G4 | At code submit (outside the lock, with the other prechecks), every Rust test item present at the base of the code phase must be unchanged (sealed by codegraph `body_hash` at the base and checked by `anvil_ctdd::lock::verify`, `lock.rs:125-142`: "a test added since is free"), in both cycles, cited rules or not; `test_changed` refuses. The skeleton lock (Full, cited rules) stays and moves to the store (ST-197 RG-197-11) | Wiring: Light code submit editing an existing test → refused; adding one → accepted |
| RA-G5 | Where `law_locked` does not apply (Light; Full before the skeleton seal), the sheet validation records the hashes of the cited domains' `.law`/`.spec`; a difference shows `law_changed_since_plan`: Full refuses code submit until `back-sheet`; Light warns | Wiring |
| RA-G6 | `chantier.show` returns `gates: [{phase, check, kind: enforced \| warning \| convention, result, revision}]`; conventions listed: DA content, review quality, `ponytail-review`, "wrong case tried", mutation (suspended), and RA-G2's form until decided | Pure: the table equals the checks wired in `check_submit` |
| RA-G7 | Diagnostics: `{file, range: {start: {line, col}, end?}, code, severity, source: parse \| sort \| model \| resolve \| trace \| verdict \| precheck \| lock, message}`; whole-file findings have `range: null` | Pure: every kind carries a file |
| RA-G8 | Per domain, `explored: {states}` or `not_explored: reason` | Pure |
| RA-G9 | Four words, never merged: **test passed** (run, revision), **rule exercised** ("N distinct cases reported by tests, minimum M": test breadth as declared, not domain coverage), **model checked** (bounded, states, bound), **proof** (none in the MVP). B's law `Guarantee` maps one to one; `verify` emits `Drift` instead of refusing before running | Pure: mapping; `verify` on a drifted law → `Drift` |

## 11. Contract with B (requirements on A)

| Id | Requirement | Test |
|---|---|---|
| RA-B1 | A reads B's records (open requests, rejection state, `report.published`) through B's state functions, from the hook B integrates in `call.rs` and on each reconcile; no call between `anvil-diff` and `anvil-agents` | Wiring: same B record twice → one delivery; restart → no loss |
| RA-B2 | A writes `agents/submitted/<work item>.<attempt>` `{phase, head, pr, at}` on each submit | Wiring |
| RA-B3 | PR → work item uses the `review` locator first, then the last submitter's branch (ST-197 D-16) | Wiring |
| RA-B4 | A exposes `cycle_doc_revision` refs `(story, kind, n, digest)` (RB-E1) | Schema |
| RA-B5 | A provides the pure cycle-gate function for a PR (RA-T7: phases validated, head = last validated submission); B's merge gate calls it as a "Cycle" dimension, refusal without override | B's gate test with A's function on fixtures |

## Out of the MVP

Automatic resume of dead sessions; pilot notifications (C); several writing devices; ST-197 PR 4 (AR-A1); concurrent tasks inside a story and per-task verification (AR-A12); model checking of Rust code; proofs; a general workflow engine.
