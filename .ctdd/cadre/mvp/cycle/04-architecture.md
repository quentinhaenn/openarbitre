# A · Framing 4 — Architecture and shared contracts

[Requirements](03-requirements.md) · Revision 2, after the [devil's advocate](06-da-review.md); B read at its validated revision (`f9129cfa`). Smallest change that meets 03 on the existing code. Rules: `CADRAGE.md` (modules depend on the foundation only), `AGENTS.md`, the rebuild decision (contract thawed: each change states itself in its PR, nothing to migrate before users).

## 1. Shape

```
crates/agents (pure rules, no store, no clock)             crates/cli/src/wiring (store, git, launcher, lock)
  chantier.rs  W: rev guard, attempt, fence               ─► agents_chantier.rs  pilot events expect rev; submit two-step
  machine.rs   owed(record, sessions) + refusal classes   ─► agents_session.rs   launch_gate keyed (work item, attempt);
  session.rs   S: lifecycle words, lost, fenced           ─►                     launch lease; prerequisites in launch_of
  reconcile.rs NEW plan_reconcile(facts) -> actions       ─► agents_reconcile.rs NEW action agents.reconcile (CLI, MCP, serve tick)
  view.rs      NEW blocking(facts) -> {condition, owner,  ─► agents_chantier.rs  show/list
               since, actions}
  work.rs      NEW K + documents (ST-197 design)          ─► agents_work.rs      NEW (ST-197 design)
  delivery.rs  NEW delivery planner of B's requests        ─► agents_delivery.rs  NEW reads B's state functions, forwards answers
crates/ctdd      rt::case(&input) keys, distinct-case verdicts, Drift emitted, Diagnostic{file, range}
crates/cli/src/wiring/law.rs   verdict records in the store, stale at read
laws/cycle.law, task.law, document.law   the cycle's own rules (Full rigor)
```

No new crate, no new dependency. `anvil-agents` gains a **dev**-dependency on `anvil-ctdd` with feature `rt`: the activation calls live in tests only (DA-A05), so production code does not depend on the compiler. A dev-dependency between two foundation crates is still a `Cargo.toml` change: the PR runs `make graph` and states it (rebuild 4, open question 1, assumed this use).

## 2. Responsibilities

| Concern | Owner | Where |
|---|---|---|
| Phase, task and document transitions; session lifecycle; owed launches; reconciliation; blocking view and allowed actions | A | `crates/agents` (pure), `crates/cli/src/wiring/agents_*` |
| Delivery of B's requests to sessions; forwarding a session's answer | A | `agents_delivery.rs` |
| Requests, answers, rejections, their lineage and state | **B** | B's review log and state functions |
| Verdict computation, verdict records, diagnostics, what each gate enforces | A | `crates/ctdd`, `wiring/law.rs`, `check_submit` |
| Decisions, evidence, review log, merge gate | B | `crates/diff`, `wiring/diff.rs`, `serve/gate.rs`, `prs.rs` |
| The cycle-gate function (phases validated, PR head = last validated submission) | A writes it, B's merge gate calls it | `crates/agents` |
| `call.rs` injection and hooks | **B integrates**; A hands its one hook line to B's integrator | `call.rs` |
| Screens, words, ordering of the pilot queue, notifications | C | `crates/web/ui` |
| `agents_chantier.rs`, `agents_session.rs` | One A integrator; A stories touching them merge in order (05) | — |

## 3. Keep, change, delete

| Structure | Decision | Detail |
|---|---|---|
| `Chantier`, `Phase`, `Entry`, `State`, `End`, `Alert`, `Step` (`CH`) | **Keep**, extend | Pilot events take `rev`; `validate` also the submission digest; `submit_with` takes the caller's attempt; entries gain `attempt`, `event`, `head`, `digest`. `Decision {phase, round, seq}` is not required by any input (one scheme, DA-A12) |
| `next_launch` (`machine.rs`) | **Change** | Becomes `owed(record, sessions)`: phase in progress and no session record holds the current attempt (DA-A02); `message` stays |
| `launch_gate` `launch_exists` | **Change** | Key `(work item, attempt)` instead of `(phase, round + 1)`; takes the expected attempt (DA-A14) |
| `launch_allowed` | **Change** | Checks `in_progress` |
| Global `lock(data)` | **Keep** | The atomicity of every transition; `ponytail:` one writer per project |
| `lease::take` (`agents.exec.recover`) | **Reuse** | Launch lease from reserve to start (RA-S2) |
| Session `State` | **Change** | Adds `lost` (not live, holds its attempt); "reserved" = no tool reference |
| `plan_poll`, `state_now`, `shown` (ST-38a, ST-70) | **Keep** | Observation cache; never drives W |
| `launch_of` | **Change** | Hosts the prerequisite check (moved from `session_launch`) |
| Launch error path (`undo`) | **Change** | Looks the named entry up and stops it; deletes the record when the lookup ran, marks `lost` when it could not |
| Gesture records, `agents.reply`, push records | **Keep** | Agent → pilot questions unchanged; delivery reuses the push path |
| `close_merged`, `with_close`, store backup (ST-197 PR 3) | **Keep** | `close_merged` checks the cycle gate (RA-T7) |
| ST-197 PR 1 and PR 2 design (RG-197-1..17) | **Keep**, re-planned as story A.4 | Fence rule added to `task.set` and `doc.submit` |
| ST-197 PR 4 (generated files, hooks) | **Defer** (AR-A1) | — |
| `laws/task.law`, `laws/document.law` | **Restore** from `3abf5d7a` in A.4 | |
| `state.json` readers (`agents_progress`, `agents_phase_docs`, `precheck`, `AC` lock, `law.rs` `locked_by`) | **Delete** in A.4, after a restore drill | ST-197 RG-197-15 |
| `law-verdicts.json` | **Delete** in A.5 | Replaced by store records |
| `rt::when(id, guard)` | **Change** | `when(id, case, guard)` with `rt::case(&input)` (#482's engine change, re-reviewed, AR-A8) |
| `Diagnostic {code, line, col, message}` | **Change** | `{file, range, code, severity, source, message}` |
| Skeleton lock (`lock::verify`) | **Extend** | Also run at every code submit against the tests present at the code phase's base (RA-G4) |
| Client-side `stateOf`, `canReview`, card action lists | **Replaced by C** | A serves the view; C switches |

## 4. Contract changes (thawed contract, stated in each PR)

| Story | Added | Changed | Removed |
|---|---|---|---|
| A.1 | Error ids `rev_stale`, `session_fenced`, `phase_changed`, `phase_waiting`, `pr_head_not_submitted`; output `already`; input `rev` on every pilot event; history entry fields `attempt`, `event`, `head`, `digest`; session record field `attempt` | `agents.chantier.end` refuses a session caller (`not_pilot_action`); `sheet_digest` folds into `digest`; `launch_exists` keyed by attempt | — |
| A.2 | Session word `lost`; record field `launch_refused` (`{id, message, at}`) on `agents/chantier`; action `agents.reconcile`; pilot action `agents.session.declare-lost` | `story_blocked` also on machine launches | — |
| A.3 | Outputs `blocking`, `last_transition`, `attempt`, `actions` on `chantier.show` and `.list` | — | — |
| A.4 | ST-197 PR 1 and PR 2 contract (actions `agents.story.*`, records `story_doc`, `story_task`, `story_plan`, `story_lock`) | — | `repo` inputs, `disagree[]`, `source: repo`, `CodeInput.state_json` |
| A.5 | Records `law/verdict/<repo hash>/<domain>` (`head`, `clean`, `law_hash`, `spec_hash`, rows); output `stale`; error ids `test_changed`, `law_changed_since_plan`; output `gates`; hit record `hit<TAB>id<TAB>case` | `Diagnostic` shape; `law status` JSON adds `file`, `range`, `source` | `law-verdicts.json` |
| A.6 | Records `agents/delivery/<request id>`, `agents/submitted/<work item>.<attempt>`; action `agents.request.answer`; conditions `request_open`, `unrouted`, `delivery_failed`, `rejection_outstanding` | — | — |

**Migration.** None: records written before a change are read with defaults (missing `attempt` on a session → the attempt current when it was reserved is unknown, so the record is treated as holding no attempt and is fenced; missing `launch_refused` = none). Stories in flight on `state.json` (ST-190, ST-196) finish by hand (ST-197 D-14).

## 5. Contract with B

### 5.1 Ownership

B owns every request, answer and rejection, and their state (RB-L1..L6). A owns delivery to sessions and the blocking view. A never writes into B's log; A never computes a rejection's state.

### 5.2 Transport

**Store records and B's pure state functions, not calls between module crates.** The wiring of A calls B's state functions (for a PR: open requests, outstanding rejection, last report) from two places: a post-action hook after B's review actions (the `with_close` pattern, `agents_end.rs:806-840`; B integrates `call.rs`, A hands it the hook line) and `agents.reconcile` (catches a crash between B's write and the hook).

| B event | A does | Idempotency | Late or duplicate |
|---|---|---|---|
| `decision.reviewed` `rejected` | Nothing to store. The view shows `rejection_outstanding` while B's state says outstanding (RB-L6: survives `stale`, `withdrawn`, ambiguous successors; cleared only by a later human verdict on that decision). Action offered: `back-code`, with the reason in the note | Derived | Derived: nothing to apply twice |
| `decision.clarification_requested` | Creates `agents/delivery/<B's request id>`, delivers to the current attempt's live session (RA-Q3) | Request id | Same id twice → one record |
| `decision.clarified` | Written **by B**. A's `agents.request.answer` checks the caller is the current attempt's session (RA-T4) and forwards to B's answer action as that session; B decides idempotency and whether the answer still applies (RB-L3) | B's event id | B's rule |
| `report.published` | Nothing in the MVP; the view does not read it | — | — |

A publishes `agents/submitted/<work item>.<attempt>` `{phase, head, pr, at}` on each submit, so an answer "new head" names its attempt; and exposes cycle documents as `cycle_doc_revision` refs `(story, kind, n, digest)` once A.4 lands.

### 5.3 Assumptions on B (to confirm, not redefined here)

1. B exposes pure state functions per PR: open requests (id, decision, review revision, question), outstanding rejection (decision, reason, at), as its 04 describes them.
2. B's answer action accepts a session responder whose identity A has checked, and records it as the responder.
3. The freshness of B's context (RB-R9) includes A's `cycle_doc_revision`; a new sheet revision makes the relevant decisions stale through B's rules.
4. B's law guarantee uses A's verdict records (RA-G3) with their revision.

### 5.4 Questions to B (for the cross-workstream review)

- **Q-B1.** Merge gate: does B add a "Cycle" dimension that calls A's cycle-gate function (phases validated, PR head = last validated submission), refusal without override? Without it, `prs.merge` merges a work item whose phases are not validated, which no gate refuses today (RA-T7, RA-B5).
- **Q-B2.** Does B accept the answer forwarded by A (A checks the session, B records), or does B want to check the session token itself?
- **Q-B3.** Who answers a clarification from the UI when a session exists: the pilot only, or any human author (RB-L4)?
- **Q-B4.** `law_verdict` refs per rule or per domain run (RB-E1)? A proposes per domain run with rule rows.

## 6. Contract with C: readable states and allowed actions

Served by `agents.chantier.show` / `.list` (RA-C1). C chooses words and layout. A guarantees (RA-C2): for the facts the view read, a listed W action sent with its `expects` is accepted unless a named external fact changed (presence, cap, quota, limit time, liveness), and then it is refused with that fact's id; an unlisted W action is refused.

| Situation | `blocking.condition` | Owner | Readable state (suggested) | Allowed actions |
|---|---|---|---|---|
| Agent working on the code phase | `working` | `session s-7` | "Code, attempt 2: the coder is working (last sign 3 min ago)" | stop session; open transcript |
| Sheet handed over | `waiting_pilot` | pilot | "Plan ready for your decision (submitted 10:42)" | validate (`rev`, `digest`, cycle, size), resume (note), back-* |
| Code handed over, B reports a rejection | `rejection_outstanding` | pilot | "Code ready; 1 decision rejected: send back?" | back-code (`rev`, note), validate, resume |
| Decision committed, launch not yet done | `launch_pending` | system | "Starting the reviewer" | reconcile now |
| Launch refused, quota economy | `launch_refused` (transient) | provider | "Waiting for quota (75 % used); retries automatically" | — |
| Launch refused, escalation exhausted | `launch_refused` (terminal) | pilot | "Coder failed 9 times: decide" | resume (`rev`), back-sheet, abandon |
| Session died or lost | `no_live_session` | pilot | "No agent on the code phase since 11:03" | resume (`rev`), abandon |
| Limit hit | `limit_until` | provider | "Paused by the provider until 14:00" | resume after 14:00 |
| Tool list unreadable | `observation_unavailable` | system | "Cannot see agents since 11:20" | declare lost (after 5 min) |
| Clarification asked, no session | `request_open` | pilot | "Question on decision d-subsets: no agent to answer" | answer yourself (B's UI), resume |
| Delivery failed 5 times | `delivery_failed` | pilot | "Could not reach the coder with a question" | resume |
| Prerequisite reopened / abandoned / not in the store | `prerequisite_open` / `_abandoned` / `_not_started` | `story st-12` / pilot / pilot | "Waits for ST-12 (reopened)" | open ST-12; edit the epic |
| Law edited after plan (Light, or Full before the skeleton) | `law_changed_since_plan` | pilot | "agents.law changed after you validated the plan" | back-sheet (Full refuses code submit until then; Light warns) |
| PR merged on the forge | `merged_outside` | pilot | "Merged outside Anvil, phases not validated" | end |
| Ended | `ended` | — | "Ended (merged 12/19)" | settle |

`gates` (RA-G6) lists per phase what is enforced, warned or conventional, with the last result and its revision, so C can show "enforced by Anvil" against "your convention".

**Diagnostics for C4 (native law editor)** (RA-G7): `{file, range: {start: {line, col}, end?}, code, severity: error | warning | note, source, message}`, 1-based, on the raw file; `range: null` means the whole file. Verification results come with `{head, clean, law_hash, spec_hash, stale}`. Saving a law is C's flow through existing file writes; A's only rule is RA-G5.

## 7. Effects on work in progress

| Item | Effect |
|---|---|
| ST-197 | PR 3 stays. PR 1 and PR 2 become story A.4 (plan rewritten for the fence rule and A.1's convention); PR 4 deferred (AR-A1). Its `state.json` is closed by hand at the end (D-14) |
| ST-196, ST-190 | Finish on `state.json` by hand |
| ST-192 cards | A.4 changes card arrays: the pilot re-accepts cycle cards (RG-197-16) |
| E-1 #482, #483 | Not merged by A. A.5 reuses #482's engine change after its own review, only with the pilot's go (AR-A8); the branches stay untouched for the study |
| B | B.3 needs A.1 (convention, cycle-gate function) and A.6 (delivery); B.1 can use A's `submitted` record shape early |
| C | C5 needs A.3's view; C4 needs A.5's diagnostics and verdict records |

## 8. Risks

| Risk | Mitigation |
|---|---|
| A.1, A.2, A.4, A.5 PR 2 and A.6 all edit `agents_chantier.rs` (2 143 lines, Full) | One integrator; merge order fixed in 05; parallel work is only on files they do not share |
| The reconciler launches where the pilot did not expect it | It drives only a launch owed by a committed entry, with that entry's attempt; terminal refusals never retry |
| A launch marked lost while alive | No timer: `lost` only when the launch lease is free (RA-S2) |
| A fenced session pushes to the PR branch | Merge needs the PR head = last validated submission (RA-T7); a forge merge shows `merged_outside` |
| Running tests and `verify` at submit is slow | Measured first (RA-G2); until then a listed convention |
| Distinct-case counts are breadth declared by tests | Said in the words shown (RA-G9); keys are input hashes, not free strings |
| Decide inputs change under the UI | A keeps `Story.tsx` sending `rev` in the PR that requires it, until C5 switches to served actions |
| One-writer assumption violated by a second device | Stated limit; out of the MVP |

## 9. Integration criteria and rollback

- Each story merges alone with its scoped checks (`cargo fmt --check`, clippy and nextest per touched crate, `npm test` when the UI is touched, `anvil law compile --check`, and from A.5 `anvil law verify` for `agents`, `task`, `document`, `cycle`).
- Integration test per exit: [05](05-breakdown.md) lists the scenario numbers of 03 §9 each story makes pass.
- Rollback: merge commits, so `git revert -m 1` of a story's merge. Records added by a story are ignored by older code (unknown fields ignored by `decode`). Exception: A.4 removes `state.json` readers; its exit includes a restore drill from the daily store backup (ST-197 PR 3) before the readers go; a revert of A.4 restores them for stories still carrying files.
- No feature flag: the rebuild has no users to protect, and a flag would double the paths to test.
