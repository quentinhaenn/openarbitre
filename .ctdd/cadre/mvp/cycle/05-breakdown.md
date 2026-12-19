# A · Framing 5 — Epic, stories, tasks

[Architecture](04-architecture.md) · Revision 3.3: the breakdown below is unchanged; **arbitrations of the A × B review validated by the pilot on 2026-12-19** (`cross-review-ab.md` at `766f543f`). Revision 3.2 was **validated by the pilot on 2026-12-19** (see below), after three [devil's advocate](06-da-review.md) passes and the independent Codex review (favourable to the six stories; AR-A12 and AR-A14 acceptable in principle). No story id is reserved: labels S-A1–S-A6 are placeholders, except S-A4 which **is** ST-197 continued. They are named S-A* so they do not collide with the brief's steps A1–A5, which B cites: A1 is this framing; A2 is S-A1; A3 is S-A2, S-A3, S-A4; A4 is S-A5; A5 is the epic's exit journeys, with S-A6 for B5. Sizes are relative (S < M < L < XL). Every story touches `Full` paths (`scripts/full-paths.toml`), so each runs the **full cycle**, with the devil's advocate on its plan; tests first, then a fresh coder (`docs/decisions/tests-first-coder.md`).

## Epic A — A cycle the pilot can trust

The pilot delegates a story, sees who owes the next action and why, recovers after any interruption, and sees which guarantees hold for the current revision; an agent's failure or silence never counts as validation.

| Story | Goal | Size | Waits on |
|---|---|---|---|
| **S-A1 Bound transitions** | Every pilot event names the revision it answers; an attempt has a unique identity; stale and fenced actors are refused; duplicates are idempotent; Anvil's merges accept only the change the pilot validated, at the same place (gesture merges and close at merge here; `prs.merge` through B's `merge_verdict`, joint task with B.3) | L | approval |
| **S-A2 Recovery** | Owed launches and sessions cannot vanish; a dead launcher is detected without a timer; restart reconciles; prerequisites hold on every launch | L | S-A1 |
| **S-A3 The blocking view** | Each work item says what blocks it, who owns it and which actions are allowed, served by A | M | S-A2 |
| **S-A4 Work state and documents in the store (ST-197 continued)** | Tasks, plan meta, lock and cycle documents in the store; `state.json` readers gone after a restore drill | XL (2 PRs) | S-A1 |
| **S-A5 Honest guarantees** | Laws exercised and bound to a revision; tests the coder may not change; diagnostics an editor can place | L (2 PRs) | approval (PR 1); S-A3 and S-A4 PR 2 (PR 2) |
| **S-A6 Delivery of B's requests** | B's clarifications reach the right session or wait visibly; B's rejections are shown until B clears them | M | S-A3; B.3 state functions (fixtures first) |

**Order and parallelism, stated honestly.** The joint task with B (Q-B1: the "Cycle" row of B's merge gate calling A's function, and its `prs.merge` test) lands with B.3 once B agrees; S-A1 does not wait for it. S-A1, S-A2, S-A3, S-A4, S-A5 PR 2 and S-A6 all edit `agents_chantier.rs`: they merge in the order of the table, one integrator, each rebasing on the previous. True parallel work: S-A5 PR 1 (`crates/ctdd`, `law.rs`) from day one, beside S-A1; S-A4 PR 1 developed beside S-A2 and merged after it. Critical path: S-A1 → S-A2 → S-A3 → S-A6.

### S-A1 Bound transitions

- **Scope.** The convention of [03 §2](03-requirements.md#2-transition-convention) and W's table of [03 §3](03-requirements.md#3-machine-w--work-item-and-phases): `rev` on every pilot event, the submission digest on `validate`, the `event` key and idempotent replay; the attempt identity on history entries and session records (deployed with no live session); patch identity and change anchors on submissions (using `line_map` from the A × B contract task), `rebind`, `end` giving `outside_cycle` at another patch; `launch_gate` keyed `(work item, attempt)` and taking the expected attempt; fenced sessions; two-step submit; launch only `in_progress`; `end` pilot or system; the cycle-gate function wired in gesture merges and `close_merged`; `laws/cycle.law`; the `AGENTS.md` line "Phases are closed in `state.json` in the PR that merges the story" removed (phase closing is a store transition).
- **Requirements.** RA-T1..T7, RA-W1, RA-W3, RA-E4, RA-S4, RA-S6 (closing push), RA-B5 (function), INV-A2, A4, A9. Scenarios 4, 5, 6 (a second launch of the attempt is the same launch), 13 (the old session is fenced), 14, 15 (`outside_cycle` at another patch), 17.
- **Files.** `crates/agents/src/{chantier.rs, refusal.rs, machine.rs}`, `crates/cli/src/wiring/{agents_chantier.rs (Ask, decide_write, submit_by, transition, launch_gate), agents_session.rs (caller fence, attempt on the record), agents_end.rs (END descriptor, close_merged), agents_exec.rs (merge_gate_in)}`, `crates/web/ui/src/screens/Story.tsx` + `progress.ts` (send `rev`: minimal, C owns the redesign), `laws/cycle.law`, `docs/contract/`, glossary.
- **Tasks (indicative).** T-1 attempt and `rev` in `CH`, pure guards, trace (red tests: stale `rev`, `amend` re-adding a run phase, fenced submit, replay, launch while waiting). T-2 pilot events wired with `rev`, replay output. T-3 two-step submit. T-4 `launch_gate` by attempt with the expected attempt. T-5 patch identity, `rebind`, cycle-gate function, `end` at another patch. T-6 `end` pilot-or-system. T-7 `cycle.law` (tagged; `Vacuous` until S-A5 PR 1, stated). T-8 UI sends `rev`; contract and glossary.
- **Exit.** Pure tests over the generated (state × event) table; wiring tests for scenarios 4, 5, 6 (launch part), 13 (fence part), 14, 15 (`outside_cycle` part), 17; a merge of main without conflict still merges; a merge of main near the PR's lines keeps the patch; AB-04 (edit moved between two identical lines) → `pr_patch_changed`, a line shift from main keeps the validation (AB-02, A part); AB-14; a stale `validate` from the UI refused with the current state shown; `law compile --check` clean.

### S-A2 Recovery

- **Scope.** `owed(record, sessions)`; `agents.reconcile` (CLI, MCP, `serve` start and tick); refusal classes and the `launch_refused` field; `resume` with no session ever run, `extend_cap` on terminal refusals; the launch lease taken before the reserve write; session `lost` (deleted only when the tool refused, adopted when found by name or when it acts); observation unavailable, `declare-lost`, declare ended; prerequisites in `launch_of` with the definition of finished; the decision item report.
- **Requirements.** RA-E1..E3, RA-R1..R3, RA-S1..S3, RA-S5, RA-W4, RA-W6, INV-A1, A5, A8. Scenarios 1, 2, 3, 8, 10, 11, 12, 13 (resume gives a new attempt and the launch), 18.
- **Files.** `crates/agents/src/{reconcile.rs (new), session.rs, machine.rs, lease.rs (reuse)}`, `crates/cli/src/wiring/{agents_reconcile.rs (new), agents_session.rs, agents_end.rs}`, `crates/cli/src/serve/refresh.rs`, `crates/agents/src/adapters/claude_code.rs` (lookup by name).
- **Tasks.** T-1 `owed` and `plan_reconcile` pure, refusal classes (red tests per fact row). T-2 executor and action; fault-injecting sim launcher (crash between apply and launch). T-3 launch lease, `lost`, adoption, launch-error path (sim: exits 0 and lists the session late; exits 1). T-4 observation unavailable, `declare-lost`. T-5 prerequisites in `launch_of`, the three "not finished" cases. T-6 contract, glossary, ignored live test (kill a real session and its launcher, restart `serve`, see the record handled and resume).
- **Exit.** Scenarios 1–3, 8, 10–12, 13 (resume part), 18 green; a terminal refusal resumed with `extend_cap`; the live test run by hand and recorded.

### S-A3 The blocking view

- **Scope.** Pure `view.rs` with **every** condition of 03 RA-W2 at once: conditions whose facts arrive later (delivery, rejection, law change) read an absent fact as "not raised"; each later story adds its fact and one row test, never a condition. `blocking`, `last_transition`, `attempt`, `actions` on `show`/`list`; `merged_outside` from the PR snapshot.
- **Requirements.** RA-C1, RA-C2, RA-W2, RA-W5, RA-W7, INV-A6. Scenario 15.
- **Files.** `crates/agents/src/view.rs` (new), `agents_chantier.rs` (`show`, `list`).
- **Tasks.** T-1 priority table and conditions (red tests per row). T-2 allowed actions and `expects`. T-3 property test RA-C2 (generic: holds for rows added later) and INV-A6 over the whole W table. T-4 outputs and contract.
- **Exit.** One test per row of [04 §6](04-architecture.md#6-contract-with-c-readable-states-and-allowed-actions); INV-A6 and RA-C2 property tests.

### S-A4 Work state and documents in the store (ST-197 continued)

- **Scope.** ST-197 PR 1 (T-1..T-7) and PR 2 (T-8..T-13) as specified (RG-197-1..17), plus: `task.set`, `plan.set`, `doc.submit` follow RA-T4; a submission records the latest document digests (RA-K2); `cycle_doc_revision` refs for B (RA-B4); `AGENTS.md`, `light-cycle.md`, `tests-first-coder.md` rewritten from the machine (AR-A9); launch messages name store documents. PR 4 deferred (AR-A1).
- **Requirements.** RA-K1..K3, RA-B4, ST-197 AC-1..AC-7, AC-11..AC-13. Scenario 6 (only the current attempt's session moves tasks).
- **Files.** As ST-197's plan (`work.rs`, `agents_work.rs`, `agents_progress.rs`, `agents_phase_docs.rs`, `agents_chantier.rs`, `precheck.rs`, `law.rs`, `card.rs`, `machine.rs`, `Story.tsx`, `progress.ts`), `laws/task.law`, `laws/document.law` restored from `3abf5d7a`.
- **Tasks.** PR 1: ST-197 T-1..T-7, with T-2 adding the fence check. PR 2: T-8..T-13, with T-11 binding the submission digest. Before the readers go: a restore drill from the daily backup on a copy of the real store, recorded. ST-197's `01_story.md` gets a "Re-planned for the MVP" section; its DA reviews the delta only.
- **Exit.** No production reader of `state.json` (deletion compiles); scenario 6 (task part); a story created after the merge shows tasks and documents with no file; the restore drill recorded; cycle cards re-accepted by the pilot.

### S-A5 Honest guarantees

- **Scope.** PR 1 (engine, no cycle file): `rt::case(&input)` and `when(id, case, guard)`, distinct-case counting, every `\example` read, `Drift` emitted by `verify`, verdict records with revision and `stale`, `Diagnostic {file, range, source}`, `explored`/`not_explored`, the `agents` laws exercised by their tests. PR 2 (gates): the test lock on the files the change touches, against the code phase's base, and `no_red_tests` (RA-G4); law hashes at sheet validation and `law_changed_since_plan` where `law_locked` does not apply (RA-G5); review submit requires a `review` revision (needs S-A4 PR 2); `gates` on `show`; **measurement** of tests, `verify` and the test lock at code submit; the pilot's threshold decides whether they run at submit or at the cycle gate, both mandatory (RA-G2, AR-A13); the cycle gate runs them when no result exists for the current patch.
- **Requirements.** RA-G1..G9, INV-A10. Scenario 7.
- **Files.** PR 1: `crates/ctdd/src/{rt.rs, verdict.rs, diag.rs, check.rs}`, `crates/cli/src/wiring/law.rs`, `crates/agents/Cargo.toml` (dev-dependency, `make graph`), tests of the card laws, `laws/agents.spec`, `lang.md` §7, §9. PR 2: `agents_chantier.rs` (`check_submit`, `decide_write` sheet), `precheck.rs`.
- **Tasks.** PR 1: T-1 case keys and distinct counting (reuse #482's engine diff after review, AR-A8). T-2 verdict records, `stale`, delete `law-verdicts.json`. T-3 diagnostic contract. T-4 exercise the six `agents` rules. PR 2: T-5 test lock, both cycles (files of the PR's diff at base or head, `test_removed`), and `no_red_tests`. T-6 law hashes and the condition's fact. T-7 review revision. T-8 `gates`. T-9 measure tests, `verify` and the test lock on one real story, recorded.
- **Exit.** PR 1: `anvil law verify` exits 0 on `main` for `agents` (and for `cycle` once S-A1 has merged); ten identical inputs read `1 of 10`; a law edit shows `stale`; every diagnostic kind has a file. PR 2: `verify` exits 0 for `task` and `document` (restored by S-A4); a law edit raises `law_changed_since_plan`; a Light code submit editing a test of the base or adding `#[ignore]` is refused, at submit or at the cycle gate as measured; deleting a test file the sheet added is refused; the measurement recorded.

### S-A6 Delivery of B's requests

- **Scope.** `agents/delivery` records; calling B's `open_requests(pr)` and `outstanding_rejections(pr)` at read time, caching nothing, from the hook B integrates and from `agents.reconcile`; the attachment chain session → attempt → work item → PR → request on answers; delivery of the pilot's answers to a live session; delivery to the current attempt's session, bounded tries, launch message listing open requests with their tasks; `agents.request.answer` forwarding to B; `rejection_outstanding`, `rejection_unknown`, `request_open`, `delivery_failed` facts for the view; the global `unrouted` list; B's read of submissions from W's history.
- **Requirements.** RA-Q1..Q6, RA-B1..B3, INV-A7. Scenarios 9, 16.
- **Files.** `crates/agents/src/delivery.rs` (new), `crates/cli/src/wiring/agents_delivery.rs` (new), the hook line handed to B's `call.rs` integrator, `agents_wake.rs` (delivery cap).
- **Tasks.** T-1 pure delivery planner. T-2 reader against B's fixtures (B.1 examples). T-3 delivery through the push path; launch message. T-4 answer forwarding. T-5 view facts. Integration task with B.3 once its log exists.
- **Exit.** Transport validated on the common fixtures of the cross-review: AB-01, AB-05, AB-07, AB-08, AB-09, AB-10, and scenarios 9, 16; two stories active in the integration test. The real integration with B.3 is a joint exit of both epics, not this story's (DA-AB07).

## Exit of the epic (from the brief)

- [ ] For each condition of [04 §6](04-architecture.md#6-contract-with-c-readable-states-and-allowed-actions), a recorded `chantier.show` output or screen where the pilot identifies the blocking condition, owner, last transition and safe next action without a transcript.
- [ ] Scenarios 1–18 of 03 §9 as executable tests, each PR body naming the wrong case tried.
- [ ] A law edit makes verdicts `stale` and raises `law_changed_since_plan`; a Full rule below its minimum blocks with the reason shown, worded as test breadth (RA-G9); a coder cannot change or delete a locked test in either cycle; a broken implementation is refused before merge, at code submit or at the cycle gate as the measurement decides (RA-G2), never left to convention.
- [ ] Joint exit with B: every Anvil merge path (`prs.merge`, gesture merges) returns the same `merge_verdict` on the common merge matrix (AB-12, AB-13); an unchecked `prs.merge` means the MVP exit is not met (DA-AB07).
- [ ] Joint exit with B: the real integration (a clarification and a rejection on a real PR, through A and B) and scenarios AB-01..AB-14, replayed in the integrated rehearsal with C.
- [ ] One Full and one Light story run to merge on the real machine, with refusal, rework, agent loss, `serve` restart and merge; `gates` shows what was enforced and what stayed convention. Kept out of the study dataset.

## Arbitrations for the pilot

| Id | Question | Recommendation | Alternatives and consequences |
|---|---|---|---|
| AR-A1 | ST-197 PR 4 (`zones.toml`/`mutants_equivalents.toml` from the store, hooks) in the MVP? | **Defer.** CI is off and mutation suspended: the judge reading these files changes nothing now | Keep it: +1 PR (L), hooks on every commit. Drop for good: D-9 revoked |
| AR-A2 | ST-197 PR 2 (documents as store revisions) in the MVP? | **Yes.** B cites `cycle_doc_revision`; C reads documents without a PR; the validate digest becomes store-bound | Defer: B cites git blobs, two sources of documents remain |
| AR-A3 | Light cycle: what stops the coder changing the red tests? | **The sheet session commits the red tests; at code submit, the test symbols of the base in the files the change touches must be unchanged** (`lock::verify`, both cycles, rules cited or not); a sheet without tests shows `no_red_tests` at validation. No sealing step, no cargo run at validation. A test that is wrong goes back to the phase that wrote it (`back-*` from a phase waiting for you, `reopen` otherwise) | Convention only (today, the real default): the rule is shown as a convention in `gates`. A `skeleton` phase in Light: one more pilot validation per small story |
| AR-A4 | May the reconciler drive an owed launch without a new pilot gesture? | **Yes**, only the launch a committed entry owes, keyed by its attempt; transient refusals only. In a custom cycle, this includes the phase after a non-pilot phase validated on its session's submit, as today; every built-in phase is pilot-gated | No: every lost launch waits for the pilot |
| AR-A5 | Stop fenced sessions automatically? | **Fence always; stop at the session's next idle.** Their pushes cannot merge: they change the patch (RA-T7) | Fence only: fenced agents keep spending. Stop at once: may cut a turn mid-write |
| AR-A6 | PR merged outside Anvil | **Detect and show `merged_outside`; the pilot ends** | Auto-end: a state change no pilot saw |
| AR-A7 | Law changed after the plan was validated | **Where `law_locked` does not apply: Full refuses code submit until the sheet is reopened (`back-sheet` from a phase waiting for you, `reopen sheet` otherwise); Light warns.** No new `acknowledge` option | Warning in both: a Full plan validated against another law can merge. An `acknowledge` option: one more W event for a rare case |
| AR-A8 | Reuse E-1 work (#482 engine change, `listed_for` fix)? | **Reuse #482's engine diff, re-reviewed in S-A5; keep both branches untouched** | Reimplement: same result, more work. Merge #482 as is: contaminates the comparison |
| AR-A9 | Cycle texts rewritten from the machine, in S-A4 | **Yes**: the machine is the authority | Change the machine to match the texts: reopens ST-76 and ST-197 D-10 |
| AR-A10 | Allowed actions served by A, UI stops computing them | **Yes**; C keeps words, order and layout | UI keeps computing: buttons and rules keep diverging |
| AR-A11 | `agents.chantier.end` callable by a session | **Pilot or system only** | Keep: an agent can end its own work item |
| AR-A12 | Brief items cut: a per-task "awaiting verification" state and concurrent tasks inside a story | **Cut.** Verification stays the code-submit prechecks plus the pilot's validation of the phase; one session per attempt; work too big for one session is split into stories (the answer ST-139 gave to an oversized pack) | Keep: a task verification step and per-task sessions, an L story of its own, and K becomes a second concurrency surface |
| AR-A13 | When tests, `law verify` and the test lock run | **They are mandatory in both cycles. Measure on one real story (S-A5 T-9); the threshold you set decides only whether they run at code submit or at the cycle gate before merge** | At submit now: a full build per submit, untested cost. Optional: "tests passed" stays the agent's word |
| AR-A14 | What a pilot validation binds, and PRs covering several stories | **A change, not a commit: the patch identity of the PR's whole diff, every changed byte included, positions excluded, no file excluded.** Merging main without conflict keeps it; a conflict resolution needs your `rebind`, which shows the difference. **One work item per PR.** Consequence: a PR grouping several stories maps to one work item (RA-B3); the others see `pr_patch_changed` or end `outside_cycle` with a `cycle_bypassed` alert, so grouping means running the grouped stories as one work item | Bind the head: every merge of main needs a new validation. Exclude `.ctdd/` from the patch: `zones.toml` and `mutants_equivalents.toml` (still hand-edited, AR-A1) could change after validation |

**For the cross-workstream review with B:** Q-B1, a precondition (a "Cycle" dimension in B's merge gate, so `prs.merge` respects phases), Q-B2..Q-B6 in [04 §5.4](04-architecture.md#54-questions-to-b-and-the-answers-of-the-a--b-cross-review-validated-by-the-pilot-on-2026-12-19).

## Pilot validation

2026-12-19, pilot in the framing session, on revision 3.2 (`5158cf8f`): framing A validated. Arbitrations AR-A1 to AR-A14 approved as recommended; epic and breakdown S-A1 to S-A6 approved. Positions carried to the cross-workstream review: Q-B1 mandatory for every PR attached to a work item; Q-B6 keeps both mechanisms (A validates the change, B checks the freshness of context and evidence). Framing A is closed subject to the cross-workstream review with B and C. No implementation is launched.

**Revision 3.3 (2026-12-19), after the A × B cross-review (`.ctdd/cadre/mvp/cross-review-ab.md`, PR #487):** corrections DA-AB01..AB07 applied, breakdown unchanged; the recommended answers Q-B1..Q-B6, the common merge matrix and scenarios AB-01..AB-14 adopted, **the A × B arbitrations (Q-B1..Q-B6 and the common merge matrix) validated by the pilot on 2026-12-19**, as recorded in `cross-review-ab.md` at `766f543f`.

## Side findings (outside A)

- `docs/contract/ST-197.md` says "PR 1 and PR 2 parts: to come": completed by S-A4.
- `crates/web/ui/src/App.tsx:278`: notifications not implemented; pilot absence is invisible. For C.
