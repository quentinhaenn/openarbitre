# A · Framing 4 — Architecture and shared contracts

[Requirements](03-requirements.md) · Revision 1. Smallest change that meets 03 on the existing code. Rules: `CADRAGE.md` (modules depend on the foundation only), `AGENTS.md`, the rebuild decision (contract thawed: each change states itself in its PR, nothing to migrate before users).

## 1. Shape

```
crates/agents (pure rules, no store, no clock)             crates/cli/src/wiring (store, git, launcher, lock)
  chantier.rs  W: + decision/rev guards, attempt, fence  ─► agents_chantier.rs  decide/submit/reopen bound, view in show/list
  machine.rs   next_launch (unchanged) + refusal classes ─► agents_reconcile.rs NEW executor: owed launches, deadlines, delivery
  reconcile.rs NEW plan_reconcile(facts) -> actions       ─► (called at serve start and by the refresh tick, like plan_poll)
  view.rs      NEW blocking(facts) -> {condition, owner,  ─► agents_chantier.rs show/list
               since, actions}
  session.rs   S: + Lost, reserved deadline              ─► agents_session.rs  launch error path, prerequisites in launch_of
  request.rs   NEW Q machine                              ─► agents_request.rs  NEW actions + consumer of B's review records
  work.rs      NEW K + documents (ST-197 design)          ─► agents_work.rs     NEW (ST-197 design)
crates/ctdd      rt case keys, distinct-case verdicts, Drift emitted, Diagnostic{file, range}
crates/cli/src/wiring/law.rs   verdict records in the store, stale at read, verify at code submit (called by agents_chantier)
crates/cli/src/call.rs         post-action hooks (existing pattern: with_close, with_triage) for B → A joins
laws/cycle.law, task.law, document.law   the cycle's own rules, exercised (Full rigor)
```

No new crate, no new dependency. `anvil-agents` gains a **dev**-dependency on `anvil-ctdd` with feature `rt` so its pure tests can report activations (`crates/ctdd` is already a foundation-level crate used by `cli` and `diff`; its use by `agents` was assumed by rebuild 4, open question 1).

## 2. Responsibilities

| Concern | Owner | Where |
|---|---|---|
| Phase, task, document, request transitions; session lifecycle; owed effects; reconciliation; blocking view and allowed actions | A | `crates/agents` (pure), `crates/cli/src/wiring/agents_*` |
| Verdict computation, verdict records, diagnostics, what each gate enforces | A | `crates/ctdd`, `wiring/law.rs`, `check_submit` |
| Decisions extracted from a change, their evidence, identity, revisions, review log, merge gate | B | `crates/diff`, `wiring/diff.rs`, `serve/gate.rs` |
| Joining B's review records to A's requests | A (consumer), B (producer) | post-action hook in `call.rs` + reconciler tick |
| Screens, words, ordering of the pilot queue, notifications | C | `crates/web/ui` |
| `agents_chantier.rs`, `agents_session.rs` | A integrator | one owner for concurrent A stories |
| `call.rs` hooks list, `modules.rs` | A integrator for the A hook; B for its own | one line each |

## 3. Keep, change, delete

| Structure | Decision | Detail |
|---|---|---|
| `Chantier`, `Phase`, `Entry`, `State`, `End`, `Alert`, `Decision`, `Step` (`CH`) | **Keep**, extend | `decide_in` takes the expected decision id and digest; `reopen`, `amend`, `abandon`, idle `resume` take `rev`; `submit_with` takes the caller's attempt; entries gain `attempt`, `event`, `digest`. `rev = history.len()` |
| `next_launch` (`machine.rs`) | **Keep** | Becomes the single source of "launch owed"; gains no caller-specific logic |
| `machine.rs` `message` | **Change** in A.3 | Names store documents instead of files (ST-197 RG-197-16) |
| `launch_gate` `launch_exists` key | **Keep** | It is the idempotency key of owed launches |
| `launch_allowed` | **Change** | Checks `in_progress` |
| Global `lock(data)` | **Keep** | The atomicity of every transition; documented as one-writer-per-project |
| Session `State` | **Change** | Adds `lost` (not live); "reserved" is derived (no tool reference, not lost) |
| `plan_poll`, `state_now`, `shown` (ST-38a, ST-70) | **Keep** | Observation cache; never drives W |
| `launch_of` | **Change** | Hosts the prerequisite check (moved from `session_launch`) |
| Launch error path (`undo`) | **Change** | Looks the named entry up, stops it, marks `lost`; never deletes a record whose process may live |
| Gesture records, `agents.reply`, push records | **Keep** | Agent → pilot questions unchanged; Q reuses the push path for delivery |
| `close_merged`, `with_close`, store backup (ST-197 PR 3) | **Keep** | |
| ST-197 PR 1 and PR 2 design (RG-197-1..17) | **Keep**, re-planned as story A.3 | Fence rule added to `task.set` and `doc.submit` |
| ST-197 PR 4 (generated files, hooks) | **Defer** (AR-A1) | `zones.toml`, `mutants_equivalents.toml` stay hand-edited files |
| `laws/task.law`, `laws/document.law` | **Restore** from `3abf5d7a` in A.3 | |
| `state.json` readers (`agents_progress`, `agents_phase_docs`, `precheck`, `AC` lock, `law.rs` `locked_by`) | **Delete** in A.3 | ST-197 RG-197-15 |
| `law-verdicts.json` | **Delete** in A.4 | Replaced by store records |
| `rt::when(id, guard)` | **Change** | `when(id, case, guard)` (#482's engine change, re-reviewed); the old form is removed (no caller outside fixtures) |
| `Diagnostic {code, line, col, message}` | **Change** | `{file, range, code, severity, source, message}` |
| Client-side `stateOf`, `canReview`, card action lists | **Replaced by C** | A serves the view; C switches |

## 4. Contract changes (thawed contract, stated in each PR)

| Story | Added | Changed | Removed |
|---|---|---|---|
| A.1 | Error ids `decision_stale`, `decision_closed`, `rev_stale`, `session_fenced`, `phase_changed`, `phase_waiting`; output `already`; inputs `decision`, `rev` on `decide`, `reopen`, `amend`, `abandon`; history entry fields `attempt`, `event`, `digest` | `agents.chantier.end` refuses a session caller (`not_pilot_action`); `sheet_digest` folds into `digest` | — |
| A.2 | Session state word `lost`; record field `launch_refused` (`{id, message, at}`) on `agents/chantier`; outputs `blocking`, `last_transition`, `actions` on `chantier.show` and `.list`; pilot action `agents.session.declare-lost` | `agents.session.launch` refusal `story_blocked` also on machine launches | — |
| A.3 | ST-197 PR 1 and PR 2 contract (actions `agents.story.*`, records `story_doc`, `story_task`, `story_plan`, `story_lock`) | — | `repo` inputs, `disagree[]`, `source: repo`, `CodeInput.state_json` |
| A.4 | Records `law/verdict/<repo hash>/<domain>` (`head`, `clean`, `law_hash`, `spec_hash`, rows); output `stale`; error ids `tests_failed`, `law_blocking`, `law_changed_since_plan`; output `gates` on `chantier.show`; hit record `hit<TAB>id<TAB>case` | `Diagnostic` shape; `law status` JSON adds `file`, `range`, `source` | `law-verdicts.json` |
| A.5 | Records `agents/request/<id>`, `agents/submitted/<work item>.<phase>.<attempt>`; actions `agents.request.answer`, `.withdraw` (pilot), `.list`; conditions `request_open`, `unrouted`, `merged_outside` | `back-<phase>` accepts `request` | — |

**Migration.** None: records written before a change are read with defaults (`attempt` = `round + 1`, missing `launch_refused` = none, missing `rev` = history length). Stories in flight on `state.json` (ST-190, ST-196) finish by hand (ST-197 D-14).

## 5. Contract with B

### 5.1 Events (B's names, A's handling)

Transport: **store records, not calls.** B writes its append-only review log (`REVIEW/<pr>/<decision>/<hlc>`, B 04) in its namespace. A reads it through a post-action hook in `call.rs` after `diff.review` and the clarification actions (the `with_close` pattern, `agents_end.rs:806-840`), and again on each reconciler tick (catches a crash between B's write and the hook). Each event is applied once: the request record stores the event ids it consumed.

| B event | A does | Idempotency | Late or duplicate |
|---|---|---|---|
| `decision.reviewed` `rejected` | Opens rework request `rw-<decision>-<review revision>` on the work item of the PR; condition `request_open` owned by the pilot, action `back-code` citing it | Request id | Second copy ignored; a `rejected` on a non-current review revision → request `superseded` at once |
| `decision.reviewed` `accepted` / `acknowledged` | Marks any open rework request of that decision `superseded` | Event id | History only |
| `decision.clarification_requested` | Opens clarification request with **B's request id**; routes it (RA-Q4) | Request id | Same id twice → one request |
| `decision.clarified` | A writes it when a session or the pilot answers (`agents.request.answer`); B reads it | Event id | Answer to a superseded request → history only (RB-L3) |
| `report.published` | Refreshes the PR → work item join; no gate in A (merge gate is B's) | Report key | Superseded report ignored (RB-R6) |

A publishes `agents/submitted/<work item>.<phase>.<attempt>` `{head, pr, at}` on each submit, so B relates an answer "new head" and refreshes its report; and exposes cycle documents as `cycle_doc_revision` refs `(story, kind, n, digest)` once A.3 lands.

### 5.2 Assumptions on B (to confirm, not redefined here)

1. An event id is unique and stable; `hlc` order is the order of events per decision.
2. `clarification_requested` carries the PR and the decision's **review revision**; B decides whether an answer still applies (RB-L3, RB-V6); A only stores and routes.
3. "Comparison" (facts for a `(base, head)` pair) and "report" (PR context) stay B's; A never reads a comparison, only review records and `report.published`.
4. The freshness of B's context (RB-R9: PR body, profile, cited source revisions) includes A's `cycle_doc_revision`; a new sheet revision makes the relevant decisions stale through B's rules, not A's.
5. B's `Guarantee` for laws uses A's verdict records (RA-G3) with their revision; B shows `stale` when the verdict's head is not the report's head.

### 5.3 Questions to B

- Q-B1 Which actor may answer a clarification from the UI when a session exists: the pilot only, or any human author (RB-L4 says any human author when no session)?
- Q-B2 Does an answer "new head" need A's `submitted` record, or does B read the PR head itself? A proposes the record so the answer names the attempt.
- Q-B3 Are "acknowledged" withdrawn rejections (RB-L6) events A must route, or pilot-only in the UI?
- Q-B4 Does B want a `law_verdict` ref per rule or per domain run (RB-E1)? A proposes per domain run with rule rows.

## 6. Contract with C: readable states and allowed actions

Served by `agents.chantier.show` / `.list` (RA-C1). C chooses words and layout; A guarantees that every listed action is accepted with its `expects`, and nothing else is.

| Situation | `blocking.condition` | Owner | Readable state (suggested) | Allowed actions |
|---|---|---|---|---|
| Agent working on the code phase | `working` | `session s-7` | "Code, attempt 2: the coder is working (last sign 3 min ago)" | stop session; open transcript |
| Sheet handed over | `waiting_pilot` | pilot | "Plan ready for your decision (attempt 1, submitted 10:42)" | validate (`decision`, `digest`, cycle, size), resume (note), — |
| Code handed over, B report has a rejected decision | `waiting_pilot` + `request_open` | pilot | "Code ready; 1 decision rejected: send back?" | back-code (`decision`, `request`), validate, resume |
| Decision committed, launch not yet done | `launch_pending` | system | "Starting the reviewer" | — |
| Launch refused, quota economy | `launch_refused` (transient) | provider | "Waiting for quota (75 % used); retries automatically" | launch by hand later |
| Launch refused, escalation exhausted | `launch_refused` (terminal) | pilot | "Coder failed 9 times: decide" | resume (`rev`, extend), back-sheet, abandon |
| Session died | `no_live_session` | pilot | "No agent on the code phase since 11:03" | resume (`rev`), declare lost, abandon |
| Limit hit | `limit_until` | provider | "Paused by the provider until 14:00" | resume after 14:00 |
| Tool list unreadable | `observation_unavailable` | system | "Cannot see agents since 11:20" | declare lost (after 5 min) |
| Clarification asked, no session | `request_open` | pilot | "Question on decision d-subsets: no agent to answer" | answer yourself, resume the work item, withdraw |
| Prerequisite reopened | `prerequisite_open` | `story st-12` | "Waits for ST-12 (reopened)" | open ST-12 |
| Law edited after plan | `law_changed_since_plan` | pilot | "agents.law changed after you validated the plan" | back-sheet, acknowledge (AR-A7) |
| PR merged on the forge | `merged_outside` | pilot | "Merged outside Anvil, phases not validated" | end |
| Ended | `ended` | — | "Ended (merged 12/19)" | settle |

`gates` (RA-G6) lists per phase what is enforced, warned or conventional, with the last result and its revision, so C can show "enforced by Anvil" against "your convention".

**Diagnostics for C4 (native law editor)** (RA-G7): `{file, range: {start: {line, col}, end?}, code, severity: error | warning | note, source, message}`, 1-based, on the raw file; `range: null` means the whole file. Verification results come with `{head, clean, law_hash, spec_hash, stale}`; C labels a result whose `stale` is true. Saving a law is C's flow through existing file writes on the intended worktree; A's only rule is that an edit after sheet validation raises `law_changed_since_plan` on cited work items.

## 7. Effects on work in progress

| Item | Effect |
|---|---|
| ST-197 | PR 3 stays. PR 1 and PR 2 become story A.3 (same id, plan rewritten for the fence rule and A.1's convention); PR 4 deferred (AR-A1). Its `state.json` is closed by hand at the end (D-14) |
| ST-196, ST-190 | Finish on `state.json` by hand; no A change reaches them |
| ST-192 cards | A.3 changes card arrays: the pilot re-accepts cycle cards (RG-197-16) |
| E-1 #482, #483 | Not merged by A. A.4 reuses #482's engine change (distinct cases, `listed_for` fix) after its own review, only with the pilot's go (AR-A8); the branches stay untouched for the study |
| B | B.3 needs A.1 (convention) and A.5 (requests); B.1 can use A's `submitted` record shape early |
| C | C5 needs A.2's view; C4 needs A.4's diagnostics and verdict records |

## 8. Risks

| Risk | Mitigation |
|---|---|
| A.1 and A.3 both edit `agents_chantier.rs` (Full, 2 100 lines) | One integrator; A.1 merges first; A.3 rebases |
| The reconciler launches where the pilot did not expect it | It only drives a launch the pilot's committed decision already owes, with the same key; terminal refusals never retry |
| Running tests and `law verify` at code submit is slow | Cited domains and tagged tests only; timeout with `not_run` refusing, never passing |
| Distinct-case keys can be forged by a test | Keys from production inputs is a review rule, stated; the verdict says "distinct cases reported by tests", not "cases of the domain" |
| ST-197 scope is large | PR 1 and PR 2 remain two PRs; PR 4 deferred |
| Decide inputs change under the UI | A keeps `Story.tsx` sending `decision` and `rev` in the PR that requires them (integrator rule), until C5 switches to the served actions |
| One-writer assumption violated by a second device | Stated limit; out of the MVP |

## 9. Integration criteria and rollback

- Each story merges alone with its scoped checks (`cargo fmt --check`, clippy and nextest per touched crate, `npm test` when the UI is touched, `anvil law compile --check`, and from A.4 `anvil law verify` for `agents`, `task`, `document`, `cycle`).
- Integration test per exit: [05](05-breakdown.md) lists the scenario numbers of 03 §9 each story makes pass.
- Rollback: merge commits, so `git revert -m 1` of a story's merge. Records added by a story are ignored by older code (field-projected records, unknown fields ignored by `decode`). Exception: A.3 removes `state.json` readers; a work item created after A.3 has no file to fall back to. Daily store backups (ST-197 PR 3) cover that window; a revert of A.3 restores the readers for stories still carrying files.
- No feature flag: the rebuild has no users to protect, and a flag would double the paths to test.
