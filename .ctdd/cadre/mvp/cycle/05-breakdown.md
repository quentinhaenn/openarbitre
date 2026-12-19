# A · Framing 5 — Epic, stories, tasks

[Architecture](04-architecture.md) · Revision 1. No story id is reserved: labels A.1–A.5 are placeholders, except A.3 which **is** ST-197 continued. Sizes are relative (S < M < L < XL). Every story touches `Full` paths (`scripts/full-paths.toml`), so each runs the **full cycle**, with the devil's advocate on its plan; tests first, then a fresh coder (`docs/decisions/tests-first-coder.md`).

## Epic A — A cycle the pilot can trust

The pilot delegates a story, sees who owes the next action and why, recovers after any interruption, and sees which guarantees hold for the current revision; an agent's failure or silence never counts as validation.

| Story | Goal | Size | Waits on | Parallel with |
|---|---|---|---|---|
| **A.1 Bound transitions** | Every pilot decision and session action names what it answers; stale and fenced actors are refused; duplicates are idempotent | L | approval | A.4 PR 1 |
| **A.2 Recovery and the blocking view** | Owed launches and sessions cannot vanish; restart reconciles; each work item says what blocks it, who owns it and which actions are allowed | L | A.1 | A.3, A.4 |
| **A.3 Work state and documents in the store (ST-197 continued)** | Tasks, plan meta, lock and cycle documents in the store; `state.json` readers gone | XL (2 PRs) | A.1 | A.2, A.4 PR 1 |
| **A.4 Honest guarantees** | Laws really exercised; verdicts bound to a revision and never stale-as-current; code submit runs what it claims; diagnostics an editor can place | L (2 PRs) | approval (PR 1); A.3 PR 1 (PR 2) | A.1, A.2 |
| **A.5 Requests between pilot and agents** | Clarifications and rework from B reach the right session or wait visibly; answers are idempotent | M | A.2; B.3 events (fixtures first) | A.4 PR 2 |

Critical path: A.1 → A.2 → A.5 (and A.1 → A.3 → A.4 PR 2). Two owners can run A.1 + A.4 PR 1 from day one; A.2 and A.3 in parallel after A.1, with one integrator of `agents_chantier.rs` and `agents_session.rs`.

### A.1 Bound transitions

- **Scope.** W's table of [03 §3](03-requirements.md#3-machine-w--work-item-and-phases): decision id and digest on `validate`, `resume`, `back-q`; `rev` on `reopen`, `amend`, `abandon`, idle `resume`; idempotent replay; fenced sessions; launch only `in_progress`; `end` not callable by a session; trace fields; `laws/cycle.law`.
- **Requirements.** RA-T1..T6, RA-W1, RA-W3, RA-S4, RA-S6 (closing line), INV-A2, A4, A9. Scenarios 4, 5, 13 (fence part), 14.
- **Files.** `crates/agents/src/chantier.rs`, `refusal.rs`, `machine.rs` (attempt only), `crates/cli/src/wiring/agents_chantier.rs` (`Ask`, `decide_write`, `submit_by`, `transition`, `launch_gate`), `agents_session.rs` (`caller` fence), `agents_end.rs` (`END` descriptor), `crates/web/ui/src/screens/Story.tsx` + `progress.ts` (send `decision`, `rev`: minimal, C owns the redesign), `laws/cycle.law`, `docs/contract/`, glossary.
- **Tasks (indicative).** T-1 pure guards and trace in `CH` (red tests: stale decision, fenced submit, replay, launch while waiting). T-2 wiring of `decide`/`reopen`/`amend`/`abandon` inputs and replay output. T-3 two-step submit with `rev` re-check and fenced caller. T-4 `end` pilot-or-system. T-5 `cycle.law` (transitions, `\initial`) tagged by T-1 tests through `rt::when` with case keys (needs A.4 PR 1's `when(id, case, guard)`; until then tagged, `Vacuous` accepted and stated). T-6 UI sends the expected ids; contract and glossary.
- **Exit.** Pure tests over the generated (state × event) table; wiring tests for scenarios 4, 5, 14; a pilot `validate` from a stale screen refused in the UI with the current decision shown; `law compile --check` clean.
- **Risks.** UI break if the inputs land without T-6; replay output shape agreed with C before the skeleton.

### A.2 Recovery and the blocking view

- **Scope.** Owed launches driven by a reconciler at `serve` start and per tick, refusal classes, `launch_refused` field; session `lost`, reserved deadline, launch-error lookup and stop, observation unavailable, `declare-lost`; prerequisites in `launch_of`, reopened prerequisite; pure `view.rs` and `blocking`/`actions` on `show`/`list`; decision item consistency report.
- **Requirements.** RA-E1..E4, RA-R1..R3, RA-S1..S3, RA-S5, RA-W2, W4, W5, W6, RA-C1, C2, INV-A1, A5, A6, A8. Scenarios 1, 2, 3, 6, 8, 10, 11, 12, 13.
- **Files.** `crates/agents/src/{reconcile.rs (new), view.rs (new), session.rs, machine.rs}`, `crates/cli/src/wiring/{agents_reconcile.rs (new), agents_session.rs, agents_chantier.rs (show/list), agents_end.rs}`, `crates/cli/src/serve/refresh.rs`, `crates/agents/src/adapters/claude_code.rs` (lookup by name after a timeout).
- **Tasks.** T-1 `plan_reconcile` pure with refusal classes (red tests per fact row). T-2 executor at start and per tick; fault-injecting sim launcher (crash between apply and launch). T-3 session `lost`, deadline, launch-error path (sim: starts then errors). T-4 observation unavailable and `declare-lost` (pilot route). T-5 prerequisites in `launch_of`, finished = ended. T-6 `view.rs` conditions and actions; `show`/`list` outputs; property test RA-C2 (listed ⇔ accepted). T-7 contract, glossary, ignored live test (kill a real session, restart `serve`, see the condition and resume).
- **Exit.** Scenarios 1, 2, 3, 6, 8, 10–13 green; INV-A6 property test; the live test run by hand and recorded.
- **Risks.** Reconciler racing a hand launch (covered by the key); deadline values to confirm on a real run (constants with a `ponytail:` upgrade path to a pilot setting, the ST-70 precedent).

### A.3 Work state and documents in the store (ST-197 continued)

- **Scope.** ST-197 PR 1 (T-1..T-7) and PR 2 (T-8..T-13) as specified (RG-197-1..17), plus: `task.set`, `plan.set`, `doc.submit` follow RA-T4 (fenced refused); a submission records the latest document digests (RA-K2); `cycle_doc_revision` refs for B (RA-B4); `AGENTS.md`, `light-cycle.md`, `tests-first-coder.md` rewritten from the machine (G-D1); launch messages name store documents (G-D2). PR 4 deferred (AR-A1).
- **Requirements.** RA-K1..K3, RA-G4 (lock in the `submitted` apply; Light seal per AR-A3), RA-B4, ST-197 AC-1..AC-7, AC-11..AC-13. Scenario 6 (task part).
- **Files.** As ST-197's plan (`work.rs`, `agents_work.rs`, `agents_progress.rs`, `agents_phase_docs.rs`, `agents_chantier.rs`, `precheck.rs`, `law.rs`, `card.rs`, `machine.rs`, `Story.tsx`, `progress.ts`), `laws/task.law`, `laws/document.law` restored from `3abf5d7a`.
- **Tasks.** PR 1: ST-197 T-1..T-7, with T-2 adding the fence check and T-5 sealing the Light lock (AR-A3). PR 2: T-8..T-13, with T-11 binding the submission digest. ST-197's `01_story.md` gets a "Re-planned for the MVP" section; its DA reviews the delta only.
- **Exit.** No production reader of `state.json` (deletion compiles); a story created after the merge shows tasks and documents with no file; Light code submit refusing an edited sealed test; cycle cards re-accepted by the pilot.
- **Risks.** Size (two PRs, each reviewable); in-flight stories (D-14); `agents_chantier.rs` shared with A.1 and A.2.

### A.4 Honest guarantees

- **Scope.** PR 1 (engine, no cycle file): `when(id, case, guard)`, distinct-case counting, `Drift` emitted by `verify`, verdict records in the store with revision and `stale`, `Diagnostic {file, range, source}`, `explored`/`not_explored` per domain, the `agents` laws exercised from production code paths. PR 2 (gates): code submit runs the cited tests and `verify` for their domains; sheet validation records law hashes, `law_changed_since_plan`; review submit requires a `review` revision (needs A.3 PR 2); `gates` table on `show`.
- **Requirements.** RA-G1..G9, INV-A10. Scenario 7.
- **Files.** PR 1: `crates/ctdd/src/{rt.rs, verdict.rs, diag.rs, check.rs}`, `crates/cli/src/wiring/law.rs`, `crates/cli/Cargo.toml` and `crates/agents/Cargo.toml` (dev-dependency `anvil-ctdd/rt`), tests of the card laws, `laws/agents.spec`, `lang.md` §7, §9. PR 2: `agents_chantier.rs` (`check_submit`, `decide_write` sheet), `precheck.rs`.
- **Tasks.** PR 1: T-1 case keys and distinct counting (reuse #482's engine diff after review, AR-A8). T-2 verdict records, `stale`, delete `law-verdicts.json`. T-3 diagnostic contract across parse, sort, model, resolve, trace, verdict. T-4 exercise the six `agents` rules with generated cases from production paths. PR 2: T-5 tests and `verify` at code submit (timeout → `not_run` refuses). T-6 law hashes at sheet validation and the condition. T-7 review submit needs a `review` revision. T-8 `gates` table.
- **Exit.** `anvil law verify` exits 0 on `main` for `agents`, `task`, `document`, `cycle`; ten identical hits read `1 of 10`; a law edit shows `stale` and `law_changed_since_plan`; a code submit with a red cited test is refused; every diagnostic kind has a file.
- **Risks.** Forgeable case keys (review rule); submit latency; E-1 study contamination if #482's files are reused without the pilot's go.

### A.5 Requests between pilot and agents

- **Scope.** Q machine and `agents/request` records; consumer of B's review records (post-action hook + tick); routing to the current attempt's session, bounded delivery, launch message listing open requests; `agents.request.answer`/`.withdraw`/`.list`; rework request from `rejected`; `back-<phase>` citing a request; `submitted` records for B; `merged_outside` from the PR snapshot.
- **Requirements.** RA-Q1..Q7, RA-B1..B3, RA-W7, INV-A7. Scenarios 9, 15, 16.
- **Files.** `crates/agents/src/request.rs` (new), `crates/cli/src/wiring/agents_request.rs` (new), `crates/cli/src/call.rs` (hook), `agents_chantier.rs` (`back` with request, `submitted` record), `agents_wake.rs` (delivery cap), `view.rs` (two conditions).
- **Tasks.** T-1 pure Q machine and ids. T-2 consumer against B's fixture records (B.1 examples), idempotent on event id. T-3 routing and delivery through the push path; launch message. T-4 answer action and `decision.clarified` record. T-5 rework and `back` citing a request. T-6 `merged_outside`. Integration task with B.3 once its log exists.
- **Exit.** Scenarios 9, 15, 16; one clarification round trip with B.3 on a real PR (the brief's rehearsal); duplicate and late answers tested.
- **Risks.** B's event format not frozen (build against B.1 fixtures, one integration task at the end).

## Exit of the epic (from the brief)

- [ ] For each condition of [04 §6](04-architecture.md#6-contract-with-c-readable-states-and-allowed-actions), a recorded screen or `chantier.show` output where the pilot identifies the blocking condition, owner, last transition and safe next action without a transcript.
- [ ] Scenarios 1–16 of 03 §9 as executable tests, each PR body naming the wrong case tried.
- [ ] A law edit makes verdicts `stale` and raises `law_changed_since_plan`; a Full rule below its minimum blocks with the reason shown; a broken implementation is caught by its tests at code submit.
- [ ] One Full and one Light story run to merge on the real machine, with refusal, rework, agent loss, `serve` restart and merge; `gates` shows what was enforced and what stayed convention. Kept out of the study dataset.

## Arbitrations for the pilot

| Id | Question | Recommendation | Alternatives and consequences |
|---|---|---|---|
| AR-A1 | ST-197 PR 4 (`zones.toml`/`mutants_equivalents.toml` generated from the store, pre-commit and pre-push hooks) in the MVP? | **Defer.** The files stay hand-edited in the repository; CI is off and mutation suspended, so the judge reading them changes nothing now | Keep it: +1 PR (L), hooks on every commit, two sources (store and file) reconciled by a check. Drop it for good: D-9 revoked |
| AR-A2 | ST-197 PR 2 (documents as store revisions) in the MVP? | **Yes.** B's evidence cites `cycle_doc_revision`; C reads documents without a PR; the sheet digest becomes store-bound | Defer: B cites git blobs of `.ctdd` files, two sources of documents remain (G-S3), the pilot needs a PR to read a sheet |
| AR-A3 | Light cycle: who writes the red tests, and is the coder bound by a lock? | **The sheet session commits the red tests; the lock is sealed at the pilot's Light confirmation** over the tests the sheet cites (same `seal` as Full, run at sheet validation) | Add a `skeleton` phase to Light: one more pilot validation per small story. Leave as convention: the "fresh coder does not touch tests" rule is not imposed in Light and must be shown so |
| AR-A4 | May the reconciler drive an owed launch without a new pilot gesture? | **Yes**, only for the launch the pilot's committed decision owes, same key, transient refusals only | No: every lost launch waits for the pilot (today's behaviour, G-E1 stays a silent stall unless shown) |
| AR-A5 | Stop sessions automatically once fenced (after hand-over, `back`, `reopen`, `abandon`)? | **Fence always; stop automatically at the session's next idle** | Fence only: fenced agents keep spending until the pilot stops them. Stop at once: may cut a turn mid-write in its own copy (harmless to the record, costly to read) |
| AR-A6 | PR merged outside Anvil | **Detect and show `merged_outside`; the pilot ends** (ST-197 DA-14 kept) | Auto-end: an Anvil state change no pilot saw |
| AR-A7 | Law changed after the plan was validated | **Refuse code submit in Full until the pilot chooses back-sheet or "acknowledge" (new `decide` option on the condition)**; warning in Light | Warning only: a plan validated against a different law can merge. Always back-sheet: one planner round per law typo |
| AR-A8 | Reuse E-1 work (#482 engine change, `listed_for` fix)? | **Reuse #482's engine diff and `listed_for` fix, re-reviewed in A.4; keep both branches untouched as study material** | Reimplement: same result, more work. Merge #482 as is: brings E-1's story records and test file into `main`, contaminates the comparison |
| AR-A9 | Cycle docs (`AGENTS.md`, `light-cycle.md`, `tests-first-coder.md`) rewritten from the machine, in A.3 | **Yes**: the machine is the authority; the texts describe it | Keep the texts and change the machine to 8 phases: reopens ST-76 and ST-197 D-10 |
| AR-A10 | Allowed actions served by A (`chantier.show`), UI stops computing them | **Yes** (RA-C1); C keeps words, order and layout | UI keeps computing: buttons and server rules keep diverging (G-S4) |
| AR-A11 | `agents.chantier.end` callable by a session | **Pilot or system only** | Keep: an agent can end its own work item once the gate passes |

## Side findings (outside A)

- `docs/contract/ST-197.md` says "PR 1 and PR 2 parts: to come": completed by A.3.
- `crates/web/ui/src/App.tsx:278`: notifications not implemented; pilot absence is invisible. For C.
