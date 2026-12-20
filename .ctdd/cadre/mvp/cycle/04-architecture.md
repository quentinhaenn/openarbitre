# A · Framing 4 — Architecture and shared contracts

[Requirements](03-requirements.md) · Revision 3.7 (DA-F02, DA-F03), revision 3.6 (CX-04..06; `law.save` commits, decided by the pilot on 2026-12-20, as relayed by the general orchestrator), revision 3.5 (XR-19), after three [devil's advocate](06-da-review.md) passes, the independent Codex review, the A × B cross-review (`.ctdd/cadre/mvp/cross-review-ab.md`, PR #487) and the A × B × C review (`.ctdd/cadre/mvp/cross-review-abc.md`, PR #487 at `5ce23353`); **arbitrations of the A × B review validated by the pilot on 2026-12-19** (`cross-review-ab.md` at `766f543f`); B read at its validated revision (`f9129cfa`), then at revision 2.3 (`6ed3ae72`) for the A × B corrections. Scope: one pilot, one device writing a project's store (pilot's decision, 2026-12-19). Smallest change that meets 03 on the existing code. Rules: `CADRAGE.md` (modules depend on the foundation only), `AGENTS.md`, the rebuild decision (contract thawed: each change states itself in its PR, nothing to migrate before users).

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
| S-A1 | Error ids `rev_stale`, `session_fenced`, `phase_changed`, `phase_waiting`, `pr_patch_changed`, `patch_unchanged`; output `already`; input `rev` on every pilot event; pilot event `rebind` and entry kind `rebound`; history entry fields `attempt`, `event`, `head`, `patch`, `anchors`, `digest`, `cites`; input `cites` on `resume`, `back-*`, `reopen`, error ids `cite_invalid`, `cite_stale` (RA-T8); session record field `attempt` | `agents.chantier.end` refuses a session caller (`not_pilot_action`); `sheet_digest` folds into `digest`; `launch_exists` keyed by attempt | — |
| S-A2 | Session word `lost`, condition `session_lost`; pilot action `agents.session.declare-ended` (a `lost` session); `resume` accepted with no session ever run; record field `launch_refused` (`{id, message, at}`) on `agents/chantier`; action `agents.reconcile`; pilot action `agents.session.declare-lost` | `story_blocked` also on machine launches | — |
| S-A3 | Outputs `blocking`, `last_transition`, `attempt`, `actions` on `chantier.show` and `.list` | — | — |
| S-A4 | ST-197 PR 1 and PR 2 contract (actions `agents.story.*`, records `story_doc`, `story_task`, `story_plan`, `story_lock`) | — | `repo` inputs, `disagree[]`, `source: repo`, `CodeInput.state_json` |
| S-A5 | Actions `law.check` (read-only) and `law.save` (pilot-only, presence), error ids `domain_unknown`, `worktree_unknown`, `save_to_main`, `path_invalid`, `conflict`, `copy_busy {session, state}` (RA-G11, RA-G12); `law.save` result `{hash, commit, next_base: moved | unchanged, rev}`; history entry kind `law_saved`, record `agents/law_save/<work item>` (create-only intent, settled under one lock per work item shared by `law.save` and the reconciler, RA-G13); fact `law_save_unbound {commit}`; `law.save` commits and moves the work item's next base (CX-06, decided by the pilot on 2026-12-20, as relayed by the general orchestrator); `law.status` per domain `law_hash`, `spec_hash`, per rule `rules` (RA-G10); records `law/verdict/<repo hash>/<domain>` (`head`, `clean`, `law_hash`, `spec_hash`, rows); output `stale`; error ids `test_changed`, `law_changed_since_plan`; warning `no_red_tests`; output `gates`; hit record `hit<TAB>id<TAB>case` | `Diagnostic` shape; `law status` JSON adds `file`, `range`, `source` | `law-verdicts.json` |
| S-A6 | Records `agents/delivery/<request id>`; action `agents.request.answer`, error id `request_other_story`; conditions `request_open`, `delivery_failed`, `rejection_outstanding`, `rejection_unknown`; global list `unrouted` on `chantier.list` | — | — |

**Migration.** None: records written before a change are read with defaults. A session record without `attempt` holds no attempt; S-A1 is deployed with no live session, work in flight finishing by hand (DA-A31). Missing `launch_refused` = none; missing `patch` on a submission = computed from its `head` when first needed. Stories in flight on `state.json` (ST-190, ST-196) finish by hand (ST-197 D-14).

## 5. Contract with B

### 5.1 Ownership

B owns every request, answer and rejection, and their state (RB-L1..L6). A owns delivery to sessions and the blocking view. A never writes into B's log; A never computes a rejection's state.

### 5.2 Transport

**Store records and B's functions read at read time, not calls between module crates.** A's wiring (`crates/cli`) calls B's `open_requests(pr)`, `outstanding_rejections(pr)` and `merge_verdict(pr, head)` (B 04 at `6ed3ae72`) whenever it builds a view, delivers or merges, and caches none of their results (DA-AB06). Delivery is driven from a post-action hook after B's review actions (the `with_close` pattern, `agents_end.rs:806-840`; B integrates `call.rs`, A hands it the hook line) and from `agents.reconcile` (catches a crash between B's write and the hook).

| B event | A does | Idempotency | Late or duplicate |
|---|---|---|---|
| `decision.reviewed` `rejected` | Nothing to store. The view shows `rejection_outstanding` while `outstanding_rejections(pr)` lists it (below the session's condition while a correction citing it runs, RA-W2, XR-19), `rejection_unknown` when it answers `unknown` (RB-L6, RB-L7). It offers the matching rework (resume, `back-code` or `reopen code`, per the phase); the pilot chooses; nothing relaunches an agent (Q-B5) | Derived | Derived: nothing to apply twice |
| `decision.clarification_requested` | Creates `agents/delivery/<B's request id>` for a request of the work item's PR, delivers to the current attempt's live session (RA-Q3) | Request id | Same id twice → one record |
| `decision.clarified` | Written **by B**. A's `agents.request.answer` takes the responder from the caller's verified token, checks the chain session → current attempt → work item → PR → request (DA-AB05) and calls B's `answer(request, pr, responder, answer)` inside the wiring; no public action takes a responder; B decides idempotency and whether the answer still applies (RB-L3). The pilot can answer from B's UI at any time, a live session included; A delivers that answer to the session (Q-B3) | B's event id | B's rule |
| `report.published` | No consumer: A's next view and the next merge verdict call B's functions at read time, so a new report (stale decision, split rejection, changed evidence, obsolete question) is seen then; A caches nothing (DA-AB06) | — | — |

B reads submissions (phase, attempt, head, patch) from W's history through A's wiring, so an answer "new head" names its attempt; and exposes cycle documents as `cycle_doc_revision` refs `(story, kind, n, digest)` once S-A4 lands.

### 5.3 Assumptions on B (to confirm, not redefined here)

1. B serves, from the CLI wiring and computed at each read: `open_requests(pr)`, `outstanding_rejections(pr) -> known([..]) | unknown(reason)` (from the log and the stored lineage, so an `unavailable` report loses no rejection) and `merge_verdict(pr, head)` (B 04 at `6ed3ae72`, RB-L7, RB-L8). A consumes them directly and folds nothing.
2. B's `answer(request, pr, responder, answer)` is callable from the wiring with a responder and a PR the wiring has verified, and refuses a request of another PR; B's public answer action takes the responder from the caller's principal (RB-L3).
3. The freshness of B's context (RB-R9) includes A's `cycle_doc_revision`; a new sheet revision makes the relevant decisions stale through B's rules.
4. B's law guarantee uses A's verdict records (RA-G3) with their revision.

### 5.4 Questions to B and the answers of the A × B cross-review (validated by the pilot on 2026-12-19)

- **Q-B1. Validated:** mandatory for every PR attached to a work item; the same checks on every Anvil merge path. B's `merge_verdict(pr, head)` composes A's cycle-gate function with B's dimensions, `prs.merge` computes it itself and `merge_gate_in` calls it when the gesture's PR is tracked (DA-AB04). Delivered by the joint task with B.3, using S-A1's function. Without it, `prs.merge` merges a work item whose phases are not validated (`prs.rs:540-575`). The common merge matrix of the cross-review extends B's AR-2: the strictest applicable obligation wins, and an override on a B reason never lifts an A obligation.
- **Q-B2. Validated:** A authenticates the session and checks its attachment (session → current attempt → work item → PR); B records and judges applicability.
- **Q-B3. Validated:** the pilot can answer at any time, even with a live session, which never takes that away; other authorised human authors as B planned. A delivers the pilot's answer to the live session.
- **Q-B4. Validated:** one reference per domain run, results identifiable per rule.
- **Q-B6. Validated:** keep both mechanisms, plus the execution revision. A validates the change (patch and anchors; a merge of main that keeps it needs no new validation); B checks the freshness of the context and evidence (head and context revision; a merge of main asks for a report refresh, the deterministic part only); every execution result is tied to its head (DA-AB03).
- **Q-B5. Validated:** B owns the rejection; A shows it and offers the matching rework; the pilot chooses the phase to return to; a rejection never relaunches an agent by itself. B's event table follows (B 2.3).

## 6. Contract with C: readable states and allowed actions

Served by `agents.chantier.show` / `.list` (RA-C1). C chooses words and layout. The W actions below are what W's `step` accepts in the usual case; the served list is computed by a dry run of `step`, so it never differs from the guards (DA-A41). A guarantees (RA-C2): for the facts the view read, a listed W action sent with its `expects` is accepted unless a named external fact changed (presence, cap, quota, limit time, liveness), and then it is refused with that fact's id; an unlisted W action is refused.

| Situation | `blocking.condition` | Owner | Readable state (suggested) | Allowed actions |
|---|---|---|---|---|
| Agent working on the code phase | `working` | `session s-7` | "Code, attempt 2: the coder is working (last sign 3 min ago)" | stop session; open transcript |
| Agent correcting a rejection the pilot cited (RA-T8, XR-19) | `working`; `rejection_outstanding` in `detail` | `session s-11` | "Code, attempt 3: the coder is correcting 1 rejected decision; merge blocked until you re-review it" | stop session; open transcript; other: B's re-review |
| Sheet handed over | `waiting_pilot` | pilot | "Plan ready for your decision (submitted 10:42)" | validate (`rev`, `digest`, cycle, size), resume (note), abandon; `back-<q>` only for a phase before the current one (none for the sheet) |
| B's rejection state unreadable | `rejection_unknown` | system | "Cannot read the rejections of this PR: merge blocked" | none (merge refused until readable) |
| B reports a rejection not under correction (RA-W2) | `rejection_outstanding` | pilot | "1 decision rejected: send back?"; after a correction, "rejected earlier, changed since: re-review" | code `to_validate`: resume (`cites`), validate; code `in_progress`, live session: stop session, then resume (`cites`); code `in_progress`, session lost or none live: declare ended, resume (`cites`); review `to_validate`: back-code (`cites`); all validated: reopen code (`cites`); other: B's re-review |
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

**Diagnostics for C4 (native law editor)** (RA-G7): `{file, range: {start: {line, col}, end?}, code, severity: error | warning | note, source, message}`, 1-based, on the raw file; `range: null` means the whole file. Verification results come with `{head, clean, law_hash, spec_hash, stale}`. **Checking and saving a law are A's actions (XR-01, pilot's decision 2026-12-19, S-A5 PR 1).** Revision 3.3 said saving went through existing file writes: none exists; the only law actions are `law.status`, `law.compile` and `law.verify` (`card.rs:96-197`, `law.rs:285-286` at `225e5c23`). `law.check` (RA-G11) diagnoses a draft and writes nothing; `law.save` (RA-G12) writes to a named worktree, never `main`, refuses a changed base with `conflict {theirs}`, and commits (the pilot as author; decided by the pilot on 2026-12-20, as relayed by the general orchestrator) so the next phase's copy starts with the law; RA-G5 compares the law at the head with the hashes recorded at sheet validation at every code submit and at the cycle gate (CX-06). `law.status` gives the `.spec` facts per rule (RA-G10) for the Bench's `generated` rows and go-to-definition.

**Three moves, three engines (XR-05).** A question is B's request: no phase changes. A correction request is A's `resume`, `back-<q>` or `reopen` with `cites` (RA-T8): a new attempt, the citations in the launch message. A rejection is B's verdict, shown as `rejection_outstanding` (RA-Q5). C labels each by its effect.

## 7. Effects on work in progress

| Item | Effect |
|---|---|
| ST-197 | PR 3 stays. PR 1 and PR 2 become story S-A4 (plan rewritten for the fence rule and S-A1's convention); PR 4 deferred (AR-A1). Its `state.json` is closed by hand at the end (D-14) |
| ST-196, ST-190 | Finish on `state.json` by hand |
| ST-192 cards | S-A4 changes card arrays: the pilot re-accepts cycle cards (RG-197-16) |
| E-1 #482, #483 | Not merged by A. S-A5 reuses #482's engine change after its own review, only with the pilot's go (AR-A8); the branches stay untouched for the study |
| B | B.3 needs S-A1 (convention, cycle-gate function) and S-A6 (delivery); `line_map` and fixture AB-04 come first, from the A × B contract task, before S-A1 and B.1 |
| C | C5 needs S-A3's view; C4 needs S-A5 PR 1 (diagnostics, verdict records, `law.check`, the `.spec` facts) and, to save, S-A5 PR 2 (`law.save`); C's correction labels need RA-T8 (S-A1, delivery in S-A6) |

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
