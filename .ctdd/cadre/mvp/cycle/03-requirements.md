# A · Framing 3 — State machines and requirements

[Gaps](02-gaps.md) · Revision 3.6 (CX-04, CX-05, CX-06 of the independent Codex review of A × B × C; `law.save` commits, decided by the pilot on 2026-12-20, as relayed by the general orchestrator), revision 3.5 (XR-19: a rejection under correction does not lead), after three [devil's advocate](06-da-review.md) passes, the independent Codex review, the A × B cross-review (`.ctdd/cadre/mvp/cross-review-ab.md`, PR #487) and the A × B × C review (`.ctdd/cadre/mvp/cross-review-abc.md`, PR #487 at `5ce23353`). **Arbitrations of the A × B review validated by the pilot on 2026-12-19** (`cross-review-ab.md` at `766f543f`). Scope: Anvil is a personal tool in the MVP, **one pilot and one device writing a project's store** (pilot's decision, 2026-12-19); one pilot on several devices (phone and computer sync) and several pilots come later. Every requirement names its test. "Pure test" = a test of `crates/agents` rules with no store; "wiring test" = `crates/cli` with `SimStore`, the sim launcher and a pinned clock; "live" = ignored test run by hand with a reason and a story id.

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
| Current state | Read under the lock. W's revision is `rev = history.len()`: history is append-only, so `rev` only grows; a transition appends at least one entry (`finish(OutsideCycle)` appends two; the last one, `ended`, carries the `event` key) |
| Event | A named input: `submit`, `validate`, `resume`, `back-<p>`, `reopen`, `amend`, `rebind`, `end`, `abandon`, `task.set`… |
| Actor and authority | `pilot` (pilot route, presence), `session <id>` (verified token), `system` (reconciler, close at merge). Each event lists the actors it accepts |
| Expected revision | Pilot events on W: `rev` (the W analogue of `seen.version`, `serve/gate.rs:205-208`), plus the submission digest for `validate`. Session events: the session's own attempt, from its record. System events: the attempt they drive |
| Preconditions | Pure guards over the record and the facts the wiring passes (sessions, prechecks, prerequisites) |
| New state | Returned by `step`; never written field by field by the wiring |
| Refusal | A stable error id and a message; returned, not stored |
| Effects | Returned as data, executed after the apply, idempotent by key, never undo the transition |
| Trace | W history entries `{at, kind, phase, by, actor, event, attempt, head?, patch?, digest?, warnings?}`; `event` = `<expected rev>:<option>` for pilot events. K writes its own records, never W's history (so tasks never move `rev`). Fields that are not W transitions (`alert`, `review`, `launch_refused`) change without an entry and are never guarded by `rev` |
| Idempotency | A pilot event whose `event` key is already in history returns the recorded outcome with `already: true` and no new entry; any other stale `rev` is refused `rev_stale` with the current state |

**Attempt.** The attempt of the current phase is the value `rev` took when the latest entry was appended (its 1-based position in history) among the entries of kind `created`, `validated`, `resumed`, `reopened` or `amended` that left that phase `in_progress`. It is unique for the record's life, including after `amend` (which appends), and is never reused: a later such entry supersedes it. In a custom cycle, a non-pilot phase validated on its submit (`submitted` then `validated`) starts the next phase's attempt, so the next launch is owed with no pilot gesture, as today; every phase of the built-in cycles is pilot-gated (`CH:89-102`) (AR-A4). A record decoded with an empty history (`CH:735`) has attempt 0, which no session holds, so its launch is owed. Session records carry `attempt` (new field; `round` stays for display). A session record written before this field holds no attempt; S-A1 is deployed with no live session (work in flight finishes by hand, ST-197 D-14), so no live work is launched twice (DA-A20, DA-A31).

**Patch identity.** A submission records `head` and `patch` = the sha256 of the normalised diff `git diff -U0 --no-ext-diff --no-textconv --no-renames --no-color --binary --full-index <base> <head>`, with `index` lines removed and every hunk header reduced to `@@` (numbers and function context dropped), where `<base>` = `git merge-base <remote target> <head>` and `<remote target>` is the fetched remote ref of the PR's base branch (the work item's target before a PR exists). Every added or removed line is hashed byte for byte, whitespace included; only absolute positions, context lines and blob ids are dropped. `git patch-id` is not used: it ignores whitespace (`a b` and `ab` give the same id, DA-A39). One `git diff`, never `git log -p`. An empty diff has the patch `empty`. The patch is kept when main is merged into the branch without touching the PR's own lines, when lines shift, and on a rebase that keeps them; it moves when a commit changes a byte of a line the PR brings, or on a conflict resolution in those lines. Checked on a scratch repository (2026-12-19): `a b` vs `ab` → `574e6d6d` twice with `patch-id`, `43466999` vs `99349cff` normalised; a main edit elsewhere and a two-line insertion at the top, both merged, kept `43466999`. Phase closing produces no commit: it is a store transition (ST-197).

**Change anchors (DA-AB01).** The patch says *what* changed, not *where*: an edit moved between two identical lines (`agents_setup_tests.rs` l.794 and l.804 at `225e5c23`) keeps it. So a submission also records the base-side **anchor** of each hunk: `(base path, base line range of its old side)`, or `(base path, base line it follows)` for a pure addition, read from the same `-U0` diff. At the cycle gate, the anchors are carried to the current merge-base by `line_map`, one pure function over the `-U0` diff of the two bases (identity when the base did not move, shifted by a merge of main, **unmapped** when that diff touches the anchored lines, renames or rewrites the file). The validated change holds only when the patch is the same **and** every anchor is carried exactly onto the current anchors; otherwise `pr_patch_changed`. A line shift after merging main stays valid. `line_map` is shared with B (B's RB-V5) and lives in `anvil-core`, the only crate both `anvil-agents` and `anvil-diff` may depend on; its file and the shared fixture AB-04 are fixed by the A × B contract task.

**Three identities (DA-AB03).** The *validated change* (A: patch and anchors) answers "is it the change the pilot validated?"; the *execution revision* (head, and for laws the law and spec hashes) answers "was the check run on the code being merged?"; the *review revision* (B) answers "does what the pilot was shown still justify B's verdict?". They are never substituted for one another.

**Atomicity.** `ModuleStore::apply` has no compare-and-set (`crates/core/src/module.rs:140-154`); the global file lock is the atomicity, which matches the MVP's scope of one writing device per project (RA-T6). Long checks (prechecks, tests) run outside the lock against `rev`, then the transition re-checks `rev` under the lock (RA-T5).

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
        InProgress --> InProgress: resume(rev, extend_cap?) when no live record holds the attempt / new attempt
    }
    ToValidate --> Earlier: back-q(rev, note) / q in progress, later closed, new attempt
    Validated --> Earlier: reopen(q, rev) / same
    P --> P: amend(rev) / replaced phases, new attempt
    P --> P: rebind(rev, head) [all validated, patch changed] / validated patch moved
    P --> Ended: end [all validated; merged at the validated patch, or no PR]
    P --> OutsideCycle: end [PR merged, not all validated or at another patch] / alert cycle_bypassed
    P --> Abandoned: abandon(rev)
```

Changes against `CH` today are in **bold**. "New attempt" = the entry appended becomes the attempt.

| From | Event | Actor | Expected | Preconditions | To | Refusal | Effects |
|---|---|---|---|---|---|---|---|
| p `in_progress` | `submit` | session | **its attempt is current; not released** | role of p; prechecks pass at head h; **`rev` unchanged since the prechecks** | p `to_validate`, or next `in_progress` if p is not pilot-gated | **`session_fenced`**, **`phase_changed`**, `precheck_failed`, `phase_transition_refused` | **entry carries attempt, h, documents digest**; the session is told it handed over (RA-S6) |
| p `to_validate` | `validate` | pilot | **`rev`; submission digest shown** | sheet: cycle choice, size (today) | p `validated`, next `in_progress` | **`rev_stale`**, `gesture_changed` (digest) | launch owed (new attempt) |
| p `to_validate` | `resume` (note, `extend_cap?`) | pilot | **`rev`** | — | p `in_progress` | `rev_stale` | launch owed; `extend_cap` raises the escalation and cycle caps once (today, `AC:1463`) |
| p `in_progress` | `resume` (note, `extend_cap?`) | pilot | **`rev`** | **no live or `lost` record holds the current attempt** (a `lost` one is declared ended first, so no second agent starts; today: some session ran and none is live, `AC:1456-1458`; the `ran` condition goes, so a launch refused before any record is resumable) | p `in_progress` | `phase_transition_refused`, `rev_stale` | launch owed; `extend_cap` as above |
| p `to_validate` | `back-q` (note, `extend_cap?`) | pilot | **`rev`** | q before p | q `in_progress`, later `closed` | `rev_stale` | launch owed; sessions of other attempts fenced |
| any live | `reopen q` | pilot | **`rev`** | q reached | as `back-q` | `rev_stale` | as `back-q` |
| any live | `amend` | pilot | **`rev`** | today's rules | today | `rev_stale` | **launch owed** for the first replaced phase |
| all validated, live | **`rebind`** (head) | pilot | **`rev`**; shown: the difference between the two `-U0` diffs (lines added, removed or changed in what the PR brings, no context), and the commits since the validated head, each marked merge commit or ordinary commit with its author session if any | PR patch ≠ last validated patch | unchanged phases; entry `rebound` with head and patch | `rev_stale`, `patch_unchanged` | — (a conflict resolution in main's merge is the usual cause; a commit from a fenced session is flagged in the condition) |
| any live | `end` | **pilot or system** | `rev` (pilot) | `end_for` (today) | ended, or **outside cycle when the PR merged at a patch other than the last validated one** | `chantier_not_ended`, **`not_pilot_action`** for a session | fence all; `lost` records: stop by name if found, then `ended`; cleanup stays `settle` |
| any live | `abandon` | pilot | **`rev`** | — | abandoned | `rev_stale` | fence all; `lost` records as for `end` |
| any | `close_merged` | system | branch = last submitter's (today) | gate passes (RA-T7) | ended | `close_not_ready` (warning) | — |

| Rule | Requirement | Test |
|---|---|---|
| RA-T1 | Every accepted W transition appends at least one entry with the fields of §2; `rev` = history length; the attempt of the current phase is computed as in §2 | Pure: each event → entries appended, attempt = index of the putting entry, also after `amend` |
| RA-T2 | Every pilot event on W carries `rev`; `validate` also carries the submission digest shown (head + documents digest). A different `rev` → `rev_stale` with the current state; a different digest → `gesture_changed` (today's id) | Pure: pilot answers at rev 4 after a second submit (rev 6) → `rev_stale`; wiring: same through the pilot route |
| RA-T3 | A pilot event whose `event` key is in history returns its outcome with `already: true`, no entry, no effect | Wiring: double `validate` → one entry, one launch |
| RA-T4 | A session acts on its work item (submit, task, request answer) only while its attempt is current and it is not released; otherwise `session_fenced` | Pure + wiring: the attempt-1 session submits after a `resume` → refused |
| RA-T5 | Submit is two-step: prechecks outside the lock record `rev` and head; the transition refuses `phase_changed` if `rev` moved; the submission's head is the checked head | Wiring: a `reopen` lands between precheck and transition → refused |
| RA-T6 | One writing device per project is the MVP's scope; the global lock carries a `ponytail:` naming the upgrade path (one pilot on several devices) | Decision record |
| RA-T7 | **The cycle gate of a work item also requires the PR's patch identity and change anchors (§2) to match those of its last validated submission or `rebind`** (`pr_patch_changed`, action `rebind`). A work item has one PR (AR-A14). The gate also requires the mandatory checks of RA-G2 to have passed **on the current head** (DA-AB03). A provides the pure cycle-gate function (S-A1). Every Anvil merge path ends in one verdict, B's `merge_verdict(pr, head)`, which composes this function with B's dimensions (strictest obligation wins; an override of a B reason never lifts an A obligation): `prs.merge` computes it itself, and `merge_gate_in` (gesture merges, `agents_pilot.rs` l.320, `agents_exec.rs` l.228) calls it when the gesture's PR is tracked (DA-AB04). Today `prs.merge` gets B's verdict only from `serve/gate.rs` l.472 and merges with none from other callers (`crates/prs/src/rules.rs` l.137). Delivered by the joint task Q-B1 with B.3, using S-A1's function; until it lands, `close_merged` and gesture merges use the cycle-gate function alone. Merges on the forge stay outside, detected after the fact (RA-W7) | Wiring: commit pushed after hand-over → refused; main edited three lines from the PR's change, merged → accepted; conflict resolved in code → `pr_patch_changed`, `rebind` → accepted; forge merge at another patch then `end` → `outside_cycle`; a whitespace-only change inside a line the PR brings → `pr_patch_changed`; AB-04: the edit moved from l.794 to the identical l.804 on the same base → `pr_patch_changed`; main inserts lines above the change, merged → anchors carried, accepted |
| RA-T8 | **Correction requests carry citations (XR-05).** `resume`, `back-<q>` and `reopen q` take, beside the free note, `cites: [{pr, decision, review_revision} \| {pr, head, path, side: base \| head, lines: {start, end}}]`: a B decision at the review revision the pilot read, or a line range on one side of the diff at the head the pilot read (C may add B's block occurrence as `block`). The wiring refuses `cite_invalid` when `pr` is not the work item's PR (RA-B3), when a range is empty or reversed, or, from S-A6, when B's `state(d)` does not know the decision; it refuses `cite_stale {head, review_revision}` with the current values when the cited head is not the PR's current head or the cited review revision is not the decision's current one, so C shows what changed and the pilot cites again (the rule of B's verdicts, RB-L5; CX-05). Citations are stored in the history entry and listed in the next launch message after the note, each with B's decision summary or the cited lines as they read at the head the session starts on. Three moves stay distinct: a **question** is B's request (no phase changes), a **correction request** is this pilot event (new attempt), a **rejection** is B's verdict (`rejection_outstanding`, RA-Q5) | Wiring: `back-code` citing a decision of another PR → `cite_invalid`; a line citation at a head the PR has left → `cite_stale` with the current head; a decision citation at an old review revision → `cite_stale`; `resume` citing lines 40–44 of a file → the launch message lists them with their text; a question asked through B moves no phase (S2-V3, S2-V4) |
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
    Held --> Owed: the record is deleted (the tool refused to start it)
    Owed --> Superseded: a later entry makes another attempt current
    Held --> [*]
    Superseded --> [*]
```

| Id | Requirement | Test |
|---|---|---|
| RA-E1 | The wiring drives the owed launch right after a decision (today), and the reconciler drives any owed launch | Wiring: decision written, launch call fails (sim) → next reconcile launches once |
| RA-E2 | The key `(work item, attempt)` makes driving idempotent: two drivers, one session; `launch_exists` from a driver is success, not a refusal | Wiring: drive twice concurrently → one session |
| RA-E3 | Refusal classes: **transient** (`session_cap_reached`, `quota_economy`, `copy_failed`, `launch_failed`, `launcher_cannot_launch`) retry with backoff; **terminal** (`escalation_exhausted`, `cycle_cap_reached`, `story_blocked`, `repo_not_trusted`, `permissions_not_accepted`, `quota_reserved`) wait for the pilot. The last refusal `{id, message, at}` is one field on the work item | Pure: class table; wiring: cap → retried when a slot frees; exhausted → not retried |
| RA-E4 | `launch_gate` takes the expected attempt; a driver whose attempt is no longer current does nothing | Wiring: `resume` then `reopen sheet` before the reconciler runs → only the sheet launch |
| RA-R1 | `agents.reconcile` (pilot or system, CLI and MCP) runs owed launches, lost detection (RA-S2) and delivery (§6); `serve` calls it before serving, then each `P_SESSION` tick | Wiring: start with an owed launch and a dead launcher's record → launch driven, record handled |
| RA-R2 | The reconciler is a pure planner `plan_reconcile(facts) -> Vec<Action>` plus a wiring executor (the `plan_poll` pattern) | Pure: table of facts → actions |
| RA-R3 | The reconciler reports (never repairs) a mismatch between the record's `decision` and the active `ph-` items | Wiring: item active, no record decision → warning on `show` |

## 5. Machine S — session lifecycle

```mermaid
stateDiagram-v2
    [*] --> Reserved: lease taken, then record written with attempt
    Reserved --> Running: tool reference written, then lease released
    Reserved --> [*]: the tool exited non-zero or could not spawn (record deleted, key free)
    Reserved --> Lost: started without a reference, timed out, or lease free with no reference
    Lost --> Running: found by name on a reconcile, or the session acts (adopted)
    Running --> Ended: observed stopped or not found / pilot stop
    Running --> Lost: pilot declares lost (observation unavailable)
    Lost --> Ended: pilot declares it ended (named entry stopped if found)
    Ended --> Running: resume (same attempt only while it is current)
    Ended --> Released: end of work item, retire
    Released --> [*]
```

Under `Running`, the observed words (`active`, `waiting_permission`, `inactive`, `unknown`) stay the poll cache of ST-38a and the `shown` words of ST-70; they never change W.

| Id | Requirement | Test |
|---|---|---|
| RA-S1 | Stored lifecycle: `reserved` (no tool reference), `running`, `ended` (`stopped`, `not_found`), `lost` (may be running, unknown), `released`. Every stored record holds its attempt, `released` included; only a deleted record frees it. `reserved`, `running` and `lost` count toward the cap; `reserved` and `running` are live; `lost` is not live but gives `session_lost` for **any** attempt while it counts toward the cap (pilot-owned, action: declare ended; `resume` only after that) | Pure: `live()` and cap tables |
| RA-S2 | The launching process takes a lease (`lease::take`, a `flock`, the `agents.exec.recover` pattern, `agents_exec.rs:386-409`) **before** writing the reserved record and releases it **after** writing the tool reference. A reserved record whose lease is free is `lost`: no timer. Within one device a free `flock` means its holder exited (MVP scope, RA-T6) | Wiring: process dies after reserve → next reconcile marks `lost`; a slow live launch is never marked; reconcile between lease and reserve sees no record |
| RA-S3 | The record is deleted (key free, today's `undo`) only when the tool proves nothing started: it exited non-zero or could not spawn. A launch that exited 0 without a reference (`claude_code.rs:383-403`) or timed out is `lost`, never deleted. Each reconcile looks a `lost` session up by name (`LaunchSpec.name`): found → `running` with its reference. A `lost` session that acts (submit, task, answer) with a valid token is adopted, since acting proves it runs | Wiring: sim exits 0 then lists the session late → `lost`, then adopted on the next reconcile, one session; sim exits 1 → deleted, owed launch retried |
| RA-S4 | A session is **fenced** when its attempt is not current or its work item is final (derived); fenced sessions are refused every work-item action (RA-T4) | Pure: fenced table |
| RA-S5 | When the tool list cannot be read for `D_OBSERVE` (5 min), work items show `observation_unavailable since T`; the pilot may declare a running session `lost`, and a `lost` one ended (presence, confirmation) | Wiring: failed reads for 5 min → condition; declare lost, then ended → `resume` accepted |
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
| RA-Q2 | A request whose PR maps to no work item is shown in a global `unrouted` list | Wiring: PR with no `review` locator |
| RA-Q3 | Delivery: requests come from B's `open_requests(pr)` for the work item's PR only (session → current attempt → work item → PR, DA-AB05); to the current attempt's live session through the existing push path, up to 5 tries, then `delivery_failed` shown; an answer the pilot gives in B's UI while a session is live is delivered to that session the same way (Q-B3); no live session → it waits, owner pilot, actions "answer yourself" (B's UI) and "resume the work item"; a new session of the work item gets every open request in its launch message, with the tasks whose files intersect the decision's fragments | Wiring: session lost → request still shown; resume → launch message lists it and the task (AB-08); two stories active, each session gets only its own story's requests |
| RA-Q4 | `agents.request.answer {request, event, text \| head}`: the responder is the caller's verified principal (session token), never an input. A checks the whole chain (DA-AB05): the session is the current attempt's (RA-T4, else `session_fenced`), the attempt's work item maps to a PR (RA-B3), and the request belongs to that PR, open or not (CX-04): A calls B's `answer(request, pr, responder, answer)` **inside the wiring** with the verified PR (no public action takes a responder), and maps B's refusal of a request of another PR to `request_other_story`. B, not A, decides whether the request is open, answered or historical, and keeps an answer to a request whose target is no longer applicable as history (RB-L3); a replay of the same answer after a restart is idempotent through its event id | Wiring: an old attempt answers → `session_fenced` (AB-09); two stories active, a session of one answers the other's request → `request_other_story` (AB-10); the current attempt answers a request that became historical (its lines no longer changed at `H2`) → reaches B, recorded as history; the same answer replayed after a restart → one record; a `responder` field in the input → `input_invalid`; the answer recorded by B's fixture with the session as responder |
| RA-Q5 | The view consumes B's `outstanding_rejections(pr) -> known([..]) \| unknown(reason)` (RB-L7) at read time, never a fold over the current report (an `unavailable` report has no decision list, DA-AB02). `known` non-empty → `rejection_outstanding`; `unknown` → `rejection_unknown`, shown with its reason, and the merge refuses. An agent's new attempt never clears a rejection. A rejection never relaunches an agent: the view offers the matching rework (resume, `back-code` or `reopen code`, per the phase) and the pilot chooses (Q-B5) | Wiring with B's fixtures: rejected → stale → withdrawn → still shown (AB-05); rejected, then report `unavailable` → still shown (AB-07); lineage unreadable → `rejection_unknown` |
| RA-Q6 | Delivery records survive restarts and are never deleted | Wiring: restart → same records |

## 7. Work item view and allowed actions (contract with C)

| Id | Requirement | Test |
|---|---|---|
| RA-C1 | `agents.chantier.show` and `.list` return per work item `blocking: {condition, owner, since, detail}`, `last_transition: {rev, kind, phase, by, at}`, `attempt`, `actions: [{action, label, expects: {rev, digest?}}]`, from one pure function over the record, sessions, delivery records, B's rejection state and prerequisites. **W actions are not listed by hand**: they are the events for which W's pure `step` accepts on the view's facts (a dry run of the same guards). Actions outside W (stop session, declare lost, declare ended, reconcile now, answer in B's UI) carry their own guard and are listed in `other_actions` | Pure: one test per condition row of [04 §6](04-architecture.md#6-contract-with-c-readable-states-and-allowed-actions); the listed W actions equal the dry-run set |
| RA-C2 | For the facts the view read, a listed W action sent with its `expects` is accepted unless a named external fact changed since (presence, cap, quota, limit time, liveness), and then it is refused with that fact's id; an unlisted W action is refused. Hand launch, attach and send are outside the view | Pure: property over generated records, listed W actions = events `step` accepts; wiring: one test per named external fact |
| RA-W2 | Conditions of a work item in priority order: `ended` (with `outside_cycle` and `abandoned` as its variants), `merged_outside`, `rejection_outstanding`, `rejection_unknown`, `pr_patch_changed`, `waiting_pilot`, `session_lost`, `launch_refused`, `launch_pending`, `no_live_session`, `observation_unavailable`, `limit_until`, `request_open`, `delivery_failed`, `prerequisite_open`, `prerequisite_abandoned`, `prerequisite_not_started`, `law_changed_since_plan`, `working`. Every built-in phase is pilot-gated, so conditions the pilot must see while deciding come before `waiting_pilot`; a lower condition is listed in `detail` when a higher one wins. `unrouted` requests are a global list, not a work item condition. **A rejection under correction does not lead (XR-19).** An outstanding rejection whose decision is cited (RA-T8) by the pilot event that opened the current attempt is *under correction* while that phase is `in_progress` and the attempt has a live session or an owed launch: it is skipped in the ranking, so the next condition leads (usually `working`, owned by the session), and it stays in `detail` as a fact of the item; the merge gate still refuses on it (RA-T7, RB-L8). It leads again, owned by the pilot, when the phase returns to `to_validate`, when the attempt has no live session (`session_lost`, `no_live_session`) or when the item ends. A rejection the current attempt does not cite keeps its rank. The match is on the rejected decision id as `outstanding_rejections(pr)` reports it, so a decision gone `stale` or split by the new head stays matched. Nothing changes for B | Pure: priority table; a handed-over code phase with a B rejection shows `rejection_outstanding`; S4 step 4 (resume citing the rejection → `working`, the rejection in `detail`, merge refused); S4 step 7 (`H2` pushed while a3 runs → still `working`; a3 submits → `rejection_outstanding`); a3's session lost → `rejection_outstanding`; a second rejection not cited → leads |
| RA-W4 | Prerequisites are checked in `launch_of` (hand and machine launches). Finished = work item `ended` or `outside_cycle`; `abandoned` → `prerequisite_abandoned`; no record → `prerequisite_not_started`; a reopened prerequisite → `prerequisite_open`. Each refuses the next launch of its dependents (`story_blocked`) | Wiring: one test per case |
| RA-W5 | `no_live_session` (records of the attempt exist, none live), `limit_until <t>`, `launch_refused <id>` are pilot-owned with `resume` among the actions, and `resume` with `extend_cap` when the refusal is `escalation_exhausted` or `cycle_cap_reached` | Wiring: session lost → condition, `resume` listed and accepted |
| RA-W6 | Nothing owned by the pilot advances without a pilot event: no timeout validates, resumes, ends or declares lost | Pure: no system event accepts these |
| RA-W7 | A PR whose snapshot reads merged while its work item is live gives `merged_outside`; the action is `end` (ST-197 DA-14 kept) | Wiring: snapshot merged → condition |

## 8. Invariants (true whatever the order of events)

| Id | Invariant | Checked by |
|---|---|---|
| INV-A1 | At most one session record holds a given `(work item, attempt)` | RA-E2; law `cycle.law` |
| INV-A2 | A pilot-gated phase becomes `validated` only through a pilot event whose `rev` is the record's | RA-T2; law |
| INV-A4 | Only a non-fenced session changes a phase, task or delivery of its work item | RA-T4, RA-K1 |
| INV-A5 | No session exit, death or silence changes W or K | Pure: S events have no W effect; law |
| INV-A6 | For a live work item whose current phase is `in_progress`, exactly one holds: no record holds the attempt (owed launch, or `launch_refused`), a record holds it and is live (working), a `lost` record holds it (`session_lost`), or records hold it and none is live or lost (`no_live_session`). Each case has a condition; none is "nothing" | Property test over the whole W table, including `amend`, non-pilot phases and `launch_exists` |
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
| 14 | HEAD changes after a decision | Next copy starts at the stored submission head; a commit pushed after the hand-over cannot merge (RA-T7); main merged without conflict still merges; a stale `validate` refused | Wiring |
| 15 | PR merged outside Anvil | `merged_outside`, action `end`; at another patch than the validated one, `end` gives `outside_cycle` (AB-14) | Wiring with a sim PR snapshot |
| 16 | Clarification whose session disappeared | Delivery waits, request shown with owner pilot; delivered to the next session | Wiring |
| 17 | `amend` re-adds a phase already run | New attempt, launch owed, old sessions fenced (DA-A01) | Pure + wiring |
| 18 | Launcher process dies between reserve and start, or the tool starts the session but returns no reference | `lost`, never deleted; adopted when found by name; one session only | Wiring |

## 10. C-TDD guarantees

| Id | Requirement | Test |
|---|---|---|
| RA-G1 | Activations count **distinct case keys**, each computed by `rt::case(&input)` (a hash of the input's debug form), never a free string; every `\example` of the `.spec` must be read. The calls live in tests (dev-dependency `anvil-ctdd/rt`). The `agents`, `task`, `document`, `cycle` laws reach their minimum | Engine: 10 identical inputs → `1 of 10`; `law verify` on `main` passes for these domains |
| RA-G2 | **Obligation and timing are separate (DA-A42); results are tied to the head (DA-AB03).** Mandatory for every work item, in both cycles, on the change being merged: the cited tagged tests pass, `law verify` has no blocking verdict for the cited domains, and the test lock (RA-G4) holds. Never a convention. The cost, measured on one real story, decides only **when** each runs: at code submit when under the pilot's threshold, otherwise at the cycle gate before merge (RA-T7), which runs it if no result exists **for the current head**; a missing, failed or other-head run refuses there without override (`tests_failed`, `law_blocking`, `test_changed`). A head change, a merge of main included, makes every execution result tied to the old head out of date: no reuse across heads in the MVP, even when the patch is unchanged (reuse only once demonstrated). `gates` shows each as `enforced` with `at: submit \| merge` | The measurement recorded in the story; wiring: a red cited test refused at the chosen point; main merged with the patch unchanged → earlier results out of date, the gate reruns the checks (AB-02) |
| RA-G3 | Verdicts are store records keyed by their execution revision `(repo, head, clean tree, law hash, spec hash)`; `law status` and `chantier.show` compute `stale` against the current one: a different head, law or spec makes the verdict stale, whatever the patch (DA-AB03); `law-verdicts.json` goes | Wiring: verify, edit the law → `stale`; verify, merge main without touching the change → `stale` |
| RA-G4 | **Test lock at code submit, both cycles.** The base is the head of the submission that opened the code phase's first attempt since the phase before it was last validated (a `back-code` keeps it; a `back-sheet` or `back-skeleton` then a new validation moves it). Locked set: codegraph test functions (`is_test`) present at the base **in the files of the PR's own diff at the base or at the head** (the `-U0` diffs of RA-T7, each from its merge-base, so main's changes merged into the branch never count, and a test file the sheet or skeleton added stays locked even when the coder deletes it and it leaves the final diff, DA-A40); each must keep its `body_hash`, **extended in S-A5 to cover the item's attributes** (today it hashes the body tokens only, `codegraph/src/rust/symbols.rs:65,251`, so `#[ignore]` would pass) (`anvil_ctdd::lock::verify`, `lock.rs:125-142`: "a test added since is free"); `test_changed` or `test_removed` refuses. Not covered, shown as convention in `gates`: TypeScript tests, `proptest!` bodies, helpers outside `cfg(test)`, and `#[cfg(test)]` constants, statics and types (no body hash). Light enforces "tests first" only when the sheet submission brought tests; a sheet submission that adds none shows `no_red_tests` to the pilot at validation. Mandatory; RA-G2's measurement decides whether at submit or at merge; `no_red_tests` stays a warning. The skeleton lock (Full, cited rules) stays and moves to the store (ST-197 RG-197-11) | Wiring: Light code submit editing a test of the base → refused; adding `#[ignore]` to one → refused; the coder deletes a test file the sheet added (absent from the final diff) → `test_removed`; main merged with a test change → no finding; adding one → accepted; a test the coder added in attempt 1 edited in attempt 2 → accepted; sheet without tests → `no_red_tests` |
| RA-G5 | Where `law_locked` does not apply (Light; Full before the skeleton seal), the sheet validation records the hashes of the cited domains' `.law`/`.spec`, **read at the commit the next copy starts from** (the work item's next base, which includes a law the pilot saved, RA-G12; CX-06); a difference shows `law_changed_since_plan`: Full refuses code submit until the sheet is reopened (`back-sheet` from a phase waiting for you, `reopen sheet` otherwise); Light warns. **At every code submit and at the cycle gate, the law and spec at the head are compared with the recorded hashes** (store records, so a restart changes nothing): a difference is `law_changed_since_plan` before the skeleton seal and `law_locked` after it, never a silent pass | Wiring: S1-V11 (restart between save and skeleton, or the saved file changed or lost before the skeleton commits → the difference is raised at the next submit or at the gate) |
| RA-G6 | `chantier.show` returns `gates: [{phase, check, kind: enforced \| warning \| convention, result, revision}]`; conventions listed: DA content, review quality, `ponytail-review`, "wrong case tried", mutation (suspended), and the tests RA-G4 does not cover | Pure: the table equals the checks wired in `check_submit` |
| RA-G7 | Diagnostics: `{file, range: {start: {line, col}, end?}, code, severity, source: parse \| sort \| model \| resolve \| trace \| verdict \| precheck \| lock, message}`; whole-file findings have `range: null` | Pure: every kind carries a file |
| RA-G8 | Per domain, `explored: {states}` or `not_explored: reason` | Pure |
| RA-G10 | **`law.status` gives the `.spec` facts per rule (XR-02)**, from what the compiler already builds (`spec::build`, `SpecRule`): per domain `law_hash` and `spec_hash` beside the source texts and `locked_by` it already returns (the work items whose skeleton lock seals the domain's files); per rule `{id, hash, range, resolves: [{term, ids, status: exact \| ambiguous \| missing}], checks, examples: [{mark: in \| out \| probe, subject, value}]}`, `range` being the rule's position in the `.law` from the parser's spans (as RA-G7 needs), `null` when absent. No new engine logic | Wiring: a domain with one example of each mark → three rows with their mark; an unresolved term → `missing`; a law edit → `law_hash` changes |
| RA-G11 | **`law.check {domain, text, worktree?}` (XR-01)**: read-only, neither pilot-only nor behind presence (the catalog refuses `pilot_only` on an action that does not mutate, `core/tests/catalog.rs:748`; answers C-AR-10). Compiles `text` in memory as the domain's `.law` (parse, sort, resolve against the Rust items of `worktree`, a registered worktree of the repo, default the main checkout) and returns RA-G7 diagnostics and the RA-G10 facts of the draft. Writes nothing: no file, no record. Refusals `domain_unknown`, `worktree_unknown`; a draft with diagnostics is an answer, not a refusal | Wiring: S1-V1 (unresolved `link.grace_ends` → a `resolve` diagnostic on its range); files and store byte-identical after the call |
| RA-G12 | **`law.save {repo, worktree, path, base, text}` (XR-01)**: pilot-only and behind presence (the existing `presence_required` / `presence_secret` refusals, `serve/routes.rs:440`). Checked before any write, in this order: `worktree` is a registered worktree of `repo` that is neither the main checkout nor on the default branch, else `save_to_main`; `path` is a `.law` or `.spec` of the repo's law directory, else `path_invalid`; `base` is the sha256 of the file the draft was opened from (`none` for a new file), and if the current file's hash differs, `conflict {theirs: {hash, text}}`. The check and the write hold one lock per path; the write is atomic (temporary file, rename) and returns the new hash. **Commit (CX-06; decided by the pilot on 2026-12-20, as relayed by the general orchestrator, correcting revision 3.4's "no commit").** Each agent session works in its own copy on its own branch (`agents_session.rs:943-947`) and the next phase's copy starts at a stored commit (the `submitted` entry's `base`, `chantier.rs:425-446`; the sheet's `Confirm.base`, `chantier.rs:254-261`), so an uncommitted file never reaches the next session. So `law.save` commits the file alone in the named copy (the pilot as author), refused `copy_busy` while a live session works in that copy (its index would race); when the copy holds the work item's latest submission, the new commit becomes the work item's next base, so the next phase's session starts with the saved law. A draft with diagnostics may be saved (S1-V1). Effects through existing rules only: the domain's verdicts read `stale` (RA-G3), `law_changed_since_plan` shows where RA-G5 applies, the skeleton lock still refuses its holder's submit (`law_locked`) | Wiring: S1-V2 (two saves from base `L0`: the second → `conflict` carrying the first's text, file unchanged); S1-V3 (worktree on `main` → `save_to_main`, file unchanged); no presence → `presence_required`; an agent token → the pilot-only refusal; save then `law.status` → `stale`; the save makes one commit touching only `path`, authored by the pilot; a save into a copy holding the latest submission → the work item's next base is the new commit and the next launch's copy contains the law (S1 steps 7, 8, 10); a save into another copy → commit there, next base unchanged; RA-G5 reads committed files only; a save while that copy's session is live → `copy_busy` |
| RA-G9 | Four words, never merged: **test passed** (run, revision), **rule exercised** ("N distinct cases reported by tests, minimum M": test breadth as declared, not domain coverage), **model checked** (bounded, states, bound), **proof** (none in the MVP). B's law `Guarantee` maps one to one; `verify` emits `Drift` instead of refusing before running | Pure: mapping; `verify` on a drifted law → `Drift` |

## 11. Contract with B (requirements on A)

| Id | Requirement | Test |
|---|---|---|
| RA-B1 | A's wiring calls B's functions `open_requests(pr)`, `outstanding_rejections(pr)` and `merge_verdict(pr, head)` **at read time** (view, delivery, merge), and caches none of their results; a new report (`report.published`) is seen at the next read (DA-AB06). Delivery records (RA-Q1) are A's own. No call between `anvil-diff` and `anvil-agents`: the calls live in `crates/cli` | Wiring: same B request read twice → one delivery; restart → no loss; a report published between two reads changes the next view |
| RA-B2 | B reads submissions (phase, attempt, head, patch) from W's `submitted` history entries through A's wiring; no separate record | Wiring: B's fixture reads the last submission of a work item |
| RA-B3 | PR → work item uses the `review` locator first, then the last submitter's branch (ST-197 D-16) | Wiring |
| RA-B4 | A exposes `cycle_doc_revision` refs `(story, kind, n, digest)` (RB-E1) | Schema |
| RA-B5 | A provides the pure cycle-gate function for a PR (RA-T7: phases validated, patch and anchors = last validated or rebound, mandatory checks passed on the current head). B's `merge_verdict(pr, head)` composes it, mandatory for every PR attached to a work item, refusing without override (Q-B1, validated by the pilot on 2026-12-19), on every Anvil merge path; delivered by the joint task with B.3 | The common merge matrix of the cross-review, run on each merge path (AB-12, AB-13), in the joint task |

## Out of the MVP

Automatic resume of dead sessions; pilot notifications (C); one pilot on several devices (phone and computer sync, planned next); several pilots (shared server); a PR covering several work items (AR-A14); ST-197 PR 4 (AR-A1); concurrent tasks inside a story and per-task verification (AR-A12); model checking of Rust code; proofs; a general workflow engine.
