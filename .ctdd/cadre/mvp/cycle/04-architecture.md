# A · Framing 4 — Architecture and shared contracts

[Requirements](03-requirements.md) · Revision 3.2, after three [devil's advocate](06-da-review.md) passes and the independent Codex review; B read at its validated revision (`f9129cfa`). Scope: one pilot, one device writing a project's store (pilot's decision, 2026-12-19). Smallest change that meets 03 on the existing code. Rules: `CADRAGE.md` (modules depend on the foundation only), `AGENTS.md`, the rebuild decision (contract thawed: each change states itself in its PR, nothing to migrate before users).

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
| The cycle-gate function (phases validated, PR patch = last validated or rebound patch) | A writes it and wires it in gesture merges and `close_merged`; its use by B's merge gate is to agree (Q-B1) | `crates/agents` |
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
| Global `lock(data)` | **Keep** | The atomicity of every transition; one writing device is the MVP's scope; `ponytail:` upgrade path = one pilot on several devices |
| `lease::take` (`agents.exec.recover`) | **Reuse** | Launch lease taken before the reserve write, released after the reference is written (RA-S2) |
| Session `State` | **Change** | Adds `lost` (not live, counts toward the cap, holds its attempt, adoptable when found by name); "reserved" = no tool reference |
| `plan_poll`, `state_now`, `shown` (ST-38a, ST-70) | **Keep** | Observation cache; never drives W |
| `launch_of` | **Change** | Hosts the prerequisite check (moved from `session_launch`) |
| Launch error path (`undo`) | **Change** | Deletes the record only when the tool exited non-zero or could not spawn; exit 0 without a reference or a timeout → `lost` (RA-S3) |
| Gesture records, `agents.reply`, push records | **Keep** | Agent → pilot questions unchanged; delivery reuses the push path |
| `close_merged`, `with_close`, store backup (ST-197 PR 3) | **Keep** | `close_merged` checks the cycle gate (RA-T7); `end` after a merge at another patch gives `outside_cycle` |
| ST-197 PR 1 and PR 2 design (RG-197-1..17) | **Keep**, re-planned as story S-A4 | Fence rule added to `task.set` and `doc.submit` |
| ST-197 PR 4 (generated files, hooks) | **Defer** (AR-A1) | — |
| `laws/task.law`, `laws/document.law` | **Restore** from `3abf5d7a` in S-A4 | |
| `state.json` readers (`agents_progress`, `agents_phase_docs`, `precheck`, `AC` lock, `law.rs` `locked_by`) | **Delete** in S-A4, after a restore drill | ST-197 RG-197-15 |
| `law-verdicts.json` | **Delete** in S-A5 | Replaced by store records |
| `rt::when(id, guard)` | **Change** | `when(id, case, guard)` with `rt::case(&input)` (#482's engine change, re-reviewed, AR-A8) |
| `Diagnostic {code, line, col, message}` | **Change** | `{file, range, code, severity, source, message}` |
| Skeleton lock (`lock::verify`) | **Extend** | Also run at code submit on the test symbols of the files the change touches, against the code phase's base (RA-G4) |
| Client-side `stateOf`, `canReview`, card action lists | **Replaced by C** | A serves the view; C switches |

## 4. Contract changes (thawed contract, stated in each PR)

| Story | Added | Changed | Removed |
|---|---|---|---|
| S-A1 | Error ids `rev_stale`, `session_fenced`, `phase_changed`, `phase_waiting`, `pr_patch_changed`, `patch_unchanged`; output `already`; input `rev` on every pilot event; pilot event `rebind` and entry kind `rebound`; history entry fields `attempt`, `event`, `head`, `patch`, `digest`; session record field `attempt` | `agents.chantier.end` refuses a session caller (`not_pilot_action`); `sheet_digest` folds into `digest`; `launch_exists` keyed by attempt | — |
| S-A2 | Session word `lost`, condition `session_lost`; pilot action `agents.session.declare-ended` (a `lost` session); `resume` accepted with no session ever run; record field `launch_refused` (`{id, message, at}`) on `agents/chantier`; action `agents.reconcile`; pilot action `agents.session.declare-lost` | `story_blocked` also on machine launches | — |
| S-A3 | Outputs `blocking`, `last_transition`, `attempt`, `actions` on `chantier.show` and `.list` | — | — |
| S-A4 | ST-197 PR 1 and PR 2 contract (actions `agents.story.*`, records `story_doc`, `story_task`, `story_plan`, `story_lock`) | — | `repo` inputs, `disagree[]`, `source: repo`, `CodeInput.state_json` |
| S-A5 | Records `law/verdict/<repo hash>/<domain>` (`head`, `clean`, `law_hash`, `spec_hash`, rows); output `stale`; error ids `test_changed`, `law_changed_since_plan`; warning `no_red_tests`; output `gates`; hit record `hit<TAB>id<TAB>case` | `Diagnostic` shape; `law status` JSON adds `file`, `range`, `source` | `law-verdicts.json` |
| S-A6 | Records `agents/delivery/<request id>`; action `agents.request.answer`; conditions `request_open`, `delivery_failed`, `rejection_outstanding`; global list `unrouted` on `chantier.list` | — | — |

**Migration.** None: records written before a change are read with defaults. A session record without `attempt` holds no attempt; S-A1 is deployed with no live session, work in flight finishing by hand (DA-A31). Missing `launch_refused` = none; missing `patch` on a submission = computed from its `head` when first needed. Stories in flight on `state.json` (ST-190, ST-196) finish by hand (ST-197 D-14).

## 5. Contract with B

### 5.1 Ownership

B owns every request, answer and rejection, and their state (RB-L1..L6). A owns delivery to sessions and the blocking view. A never writes into B's log; A never computes a rejection's state.

### 5.2 Transport

**Store records and B's pure functions, not calls between module crates.** A's wiring (`crates/cli`) calls B's per-decision functions `state(d)` and `rejection(d)` and folds them over the decisions of the PR's current report, plus B's open requests, from two places: a post-action hook after B's review actions (the `with_close` pattern, `agents_end.rs:806-840`; B integrates `call.rs`, A hands it the hook line) and `agents.reconcile` (catches a crash between B's write and the hook).

| B event | A does | Idempotency | Late or duplicate |
|---|---|---|---|
| `decision.reviewed` `rejected` | Nothing to store. The view shows `rejection_outstanding` while B's state says outstanding (RB-L6: survives `stale`, `withdrawn`, ambiguous successors; cleared only by a later human verdict on that decision). Action offered: `back-code`, with the reason in the note | Derived | Derived: nothing to apply twice |
| `decision.clarification_requested` | Creates `agents/delivery/<B's request id>`, delivers to the current attempt's live session (RA-Q3) | Request id | Same id twice → one record |
| `decision.clarified` | Written **by B**. A's `agents.request.answer` takes the responder from the caller's verified token, checks it is the current attempt's session (RA-T4) and calls B's answer function inside the wiring; no public action takes a responder; B decides idempotency and whether the answer still applies (RB-L3) | B's event id | B's rule |
| `report.published` | Nothing in the MVP; the view does not read it | — | — |

B reads submissions (phase, attempt, head, patch) from W's history through A's wiring, so an answer "new head" names its attempt; and exposes cycle documents as `cycle_doc_revision` refs `(story, kind, n, digest)` once S-A4 lands.

### 5.3 Assumptions on B (to confirm, not redefined here)

1. B's per-decision `state(d)` and `rejection(d)` and its open requests (id, decision, review revision, question) are callable from the wiring; A folds them per PR.
2. B's answer function is callable from the wiring with a responder the wiring has verified; B's public answer action takes the responder from the caller's principal (B 04: actor "from the core principal").
3. The freshness of B's context (RB-R9) includes A's `cycle_doc_revision`; a new sheet revision makes the relevant decisions stale through B's rules.
4. B's law guarantee uses A's verdict records (RA-G3) with their revision.

### 5.4 Questions to B (for the cross-workstream review)

- **Q-B1 (precondition; proposal for the cross-workstream review: mandatory for every PR attached to a work item).** Merge gate: B adds a "Cycle" dimension that calls A's cycle-gate function (phases validated, PR patch = last validated or rebound patch, RA-G2's mandatory checks passed on it), refusal without override. Without it, `prs.merge` merges a work item whose phases are not validated, which no gate refuses today (`prs.rs:540-575`). Delivered as one joint task (A's function, B's row and its row test).
- **Q-B2.** Does B accept the answer function called from the wiring (A checks the session, B records), or does B want to check the session token itself?
- **Q-B3.** Who answers a clarification from the UI when a session exists: the pilot only, or any human author (RB-L4)?
- **Q-B4.** `law_verdict` refs per rule or per domain run (RB-E1)? A proposes per domain run with rule rows.
- **Q-B6 (proposal for the cross-workstream review: keep both mechanisms).** A validates the change (the patch identity; a merge of main that keeps it needs no new validation); B checks the freshness of the context and of the evidence (its head and context revision; a merge of main asks for a report refresh, the deterministic part only, never a reinterpretation). They answer different questions and both stay.
- **Q-B5.** B's event table says "`rejected` → A hands the reason to the work item as rework". A now stores nothing: it shows `rejection_outstanding` and the pilot's `back-code` carries the reason. Can B's wording follow?

## 6. Contract with C: readable states and allowed actions

Served by `agents.chantier.show` / `.list` (RA-C1). C chooses words and layout. The W actions below are what W's `step` accepts in the usual case; the served list is computed by a dry run of `step`, so it never differs from the guards (DA-A41). A guarantees (RA-C2): for the facts the view read, a listed W action sent with its `expects` is accepted unless a named external fact changed (presence, cap, quota, limit time, liveness), and then it is refused with that fact's id; an unlisted W action is refused.

| Situation | `blocking.condition` | Owner | Readable state (suggested) | Allowed actions |
|---|---|---|---|---|
| Agent working on the code phase | `working` | `session s-7` | "Code, attempt 2: the coder is working (last sign 3 min ago)" | stop session; open transcript |
| Sheet handed over | `waiting_pilot` | pilot | "Plan ready for your decision (submitted 10:42)" | validate (`rev`, `digest`, cycle, size), resume (note), abandon; `back-<q>` only for a phase before the current one (none for the sheet) |
| B reports a rejection | `rejection_outstanding` | pilot | "1 decision rejected: send back?" | code `to_validate`: resume (note carries the reason), validate; review `to_validate`: back-code (note); all validated: reopen code |
| Decision committed, launch not yet done | `launch_pending` | system | "Starting the reviewer" | other: reconcile now |
| Launch refused, transient (cap, quota economy, copy or launch failure) | `launch_refused` (transient) | provider / system | "Waiting for quota (75 % used); retries automatically" | no W action (the owed launch is retried); other: reconcile now, stop a session to free the cap |
| Launch refused, escalation exhausted or cycle cap | `launch_refused` (terminal) | pilot | "Coder failed 9 times: decide" | resume with `extend_cap` (`rev`), reopen an earlier phase, abandon |
| Launch refused, other terminal (`story_blocked`, `repo_not_trusted`, `permissions_not_accepted`, `quota_reserved`) | `launch_refused` (terminal) | pilot | "Repository not trusted" | the remedy is outside W (trust, permissions, prerequisite), then other: reconcile now; abandon |
| Session died | `no_live_session` | pilot | "No agent on the code phase since 11:03" | resume (`rev`), abandon |
| Launch started without a reference, or declared lost (any attempt, while it counts toward the cap) | `session_lost` | pilot | "The coder may still be running (not found since 11:03)" | other: declare ended (stops it by name if found); abandon. `resume` is not listed while a `lost` record holds the attempt |
| Limit hit | `limit_until` | provider | "Paused by the provider until 14:00" | none before 14:00; after it, resume when no live or lost record holds the attempt (otherwise the session resumes on its own) |
| Tool list unreadable | `observation_unavailable` | system | "Cannot see agents since 11:20" | other: declare lost (after 5 min) |
| A clarification whose PR maps to no work item | global `unrouted` list | pilot | "1 question on a PR Anvil does not follow" | answer yourself (B's UI) |
| Clarification asked, no session | `request_open` | pilot | "Question on decision d-subsets: no agent to answer" | other: answer yourself (B's UI); resume when no live or lost record holds the attempt |
| Delivery failed 5 times | `delivery_failed` | pilot | "Could not reach the coder with a question" | other: answer yourself (B's UI), stop the session (then `no_live_session` lists resume, and the new session gets the request in its launch message) |
| Prerequisite reopened / abandoned / not in the store | `prerequisite_open` / `_abandoned` / `_not_started` | `story st-12` / pilot / pilot | "Waits for ST-12 (reopened)" | open ST-12; edit the epic |
| Law edited after plan (Light, or Full before the skeleton) | `law_changed_since_plan` | pilot | "agents.law changed after you validated the plan" | reopen sheet (Full refuses code submit until then; Light warns) |
| PR changed after validation (conflict resolution when merging main, or a commit from a fenced session, flagged) | `pr_patch_changed` | pilot | "The PR changed since you validated it: review the difference" | rebind (`rev`, shows the difference without context and the commits since), reopen code |
| PR merged on the forge | `merged_outside` | pilot | "Merged outside Anvil" | end (gives `outside_cycle` when merged at another patch) |
| Ended, outside cycle or abandoned | `ended` (variant) | — | "Ended (merged 12/19)" / "Merged outside the cycle" / "Abandoned" | settle |

`gates` (RA-G6) lists per phase what is enforced, warned or conventional (including `no_red_tests` and the tests RA-G4 does not cover), with the last result and its revision, so C can show "enforced by Anvil" against "your convention".

**Diagnostics for C4 (native law editor)** (RA-G7): `{file, range: {start: {line, col}, end?}, code, severity: error | warning | note, source, message}`, 1-based, on the raw file; `range: null` means the whole file. Verification results come with `{head, clean, law_hash, spec_hash, stale}`. Saving a law is C's flow through existing file writes; A's only rule is RA-G5.

## 7. Effects on work in progress

| Item | Effect |
|---|---|
| ST-197 | PR 3 stays. PR 1 and PR 2 become story S-A4 (plan rewritten for the fence rule and S-A1's convention); PR 4 deferred (AR-A1). Its `state.json` is closed by hand at the end (D-14) |
| ST-196, ST-190 | Finish on `state.json` by hand |
| ST-192 cards | S-A4 changes card arrays: the pilot re-accepts cycle cards (RG-197-16) |
| E-1 #482, #483 | Not merged by A. S-A5 reuses #482's engine change after its own review, only with the pilot's go (AR-A8); the branches stay untouched for the study |
| B | B.3 needs S-A1 (convention, cycle-gate function) and S-A6 (delivery); B.1 can use A's `submitted` record shape early |
| C | C5 needs S-A3's view; C4 needs S-A5's diagnostics and verdict records |

## 8. Risks

| Risk | Mitigation |
|---|---|
| S-A1, S-A2, S-A4, S-A5 PR 2 and S-A6 all edit `agents_chantier.rs` (2 143 lines, Full) | One integrator; merge order fixed in 05; parallel work is only on files they do not share |
| The reconciler launches where the pilot did not expect it | It drives only a launch owed by a committed entry, with that entry's attempt; terminal refusals never retry |
| A launch marked lost while alive | No timer: `lost` only when the launch lease is free (RA-S2) |
| A fenced session pushes to the PR branch | Merge needs the PR patch = last validated patch (RA-T7); a forge merge at another patch ends `outside_cycle` |
| A legitimate change after validation (conflict resolution when merging main) | `rebind`: the pilot sees the patch difference and accepts it, no new session |
| Running tests and `verify` at submit is slow | Measured first (RA-G2); until then a listed convention |
| Distinct-case counts are breadth declared by tests | Said in the words shown (RA-G9); keys are input hashes, not free strings |
| Decide inputs change under the UI | A keeps `Story.tsx` sending `rev` in the PR that requires it, until C5 switches to served actions |
| A second device writing the same store | Out of the MVP's scope; the phone and computer sync is the next level and will replace the global lock |

## 9. Integration criteria and rollback

- Each story merges alone with its scoped checks (`cargo fmt --check`, clippy and nextest per touched crate, `npm test` when the UI is touched, `anvil law compile --check`, and from S-A5 `anvil law verify` for `agents`, `task`, `document`, `cycle`).
- Integration test per exit: [05](05-breakdown.md) lists the scenario numbers of 03 §9 each story makes pass.
- Rollback: merge commits, so `git revert -m 1` of a story's merge. Records added by a story are ignored by older code (unknown fields ignored by `decode`). Exception: S-A4 removes `state.json` readers; its exit includes a restore drill from the daily store backup (ST-197 PR 3) before the readers go; a revert of S-A4 restores them for stories still carrying files.
- No feature flag: the rebuild has no users to protect, and a flag would double the paths to test.
