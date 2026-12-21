# Anvil MVP — general orchestrator's log

20 December 2026 · Planning baseline `cbe0c9e7` (#484) · **Framing frozen at `98774464` (#492, #493, #494); launch gate opened by the pilot on 2026-12-20; waves 0 and 1 validated and running; execution graph and autonomy protocol in [execution.md](execution.md)**

The pilot wants to compare a usable Anvil MVP with the way they already run multiple agents through the everyday **orchestre** harness. All three workstreams define the treatment. Running the comparison earlier would answer a different question.

The product goal is to delegate execution while retaining the ability to understand, challenge and own the product, including without a software engineering background. The pilot should be able to follow a product intention through a decision, the changed behavior, its evidence and its limits. A study with one experienced pilot cannot establish accessibility for everybody.

## Read this first on resume

1. Read [execution.md](execution.md) (graph and autonomy protocol), the latest handoff below and the current Git and PR state. Check for work in progress before allocating story IDs.
2. **The launch gate is open** (pilot, 2026-12-20). Only units of a wave whose plans the pilot validated may write logic ([execution.md §2](execution.md#2-autonomy-protocol)).
3. Once open, units start in the order of [execution.md](execution.md); each implementation story follows its own C-TDD cycle and gates, its plan validated by the pilot with its wave.
4. Only the general orchestrator updates this log. Each stream reports the unit, PR and head, demonstrated outcome, next unit, blocker and decision needed. Reconcile against actual code and checks at each handoff; never infer completion from an agent exit or a merged planning PR.
5. After all three exits and the integrated rehearsal pass, freeze the MVP and the revised study conditions. Only then run paired trials.

## Validation state

| Stream | Breakdown | Pilot record | Final revision on `main` | Pending |
|---|---|---|---|---|
| [A · Cycle](cycle.md) | approved | revision 3.2, 2026-12-19, [pilot validation](cycle/05-breakdown.md#pilot-validation); `law.save` commits, 2026-12-20 | 3.7 (#493) | — |
| [B · Decision Diff](decision-diff.md) | approved | revision 2.2, 2026-12-19, [pilot validation](decision-diff/05-breakdown.md#pilot-validation); XR-17 owner B, 2026-12-20 | 2.5 (#490, `4cc5dd9f`) | — |
| [C · Workshop](workshop.md) | approved | 2026-12-20, [pilot validation](workshop/07-breakdown.md#pilot-validation): C.1–C.6, runes, palette | #492 (DA-F01, DA-F07, `save_pending` dropped) | — |
| A × B | validated | [cross-review-ab.md](cross-review-ab.md), 2026-12-19 | `d6efa771` | — |
| A × B × C | concluded | [cross-review-abc.md](cross-review-abc.md), [contracts.md](contracts.md), [scenarios](scenarios/README.md); Codex reviews §2b and DA-F01..F06 | #494 (`98774464`) | — |

Execution: started 2026-12-20, wave 0 in planning. Story ids are allocated by the orchestrator only, when a unit starts (ST-198 is held by ST-196's proposal):

| Unit | Stream | Story |
|---|---|---|
| K0.1 `line_map`, `F-AB04` | B | ST-199 |
| K0.2 `F-476` | B | ST-200 |
| K0.3 `F-ATLAS` | A | ST-201 |
| K0.4 `F-STORE` | A | ST-202 |
| C.1 foundations and the G shell | C | ST-203 |
| C.6 Knowledge (T-1 in wave 0) | C | ST-204 |
| C.4 laws (T-0 spike in wave 0) | C | ST-205 |
| B.1 facts and evidence | B | ST-206 |
| B.2 interpretation | B | ST-207 |
| S-A1 bound transitions | A | ST-208 |
| S-A5 PR 1 honest guarantees | A | ST-209 |
| C.2 Needs you | C | ST-210 |
| C.5 Work | C | ST-211 |
| default suite opens no outside connection | C | ST-212 |
| C.4 laws, `law.check` and `law.save` wiring (split from ST-205) | C | ST-213 |
| presence: unknown outcome after a lost response | C | ST-214 |
| `claude_code::run` bounded wait | B | ST-215 |
| S-A2 | A | ST-216 |
| S-A3 | A | ST-217 |
| S-A4 (continues ST-197) | A, planned by C | ST-197 |

**Reservation rule (pilot, 2026-12-21):** only the orchestrator allocates an id, and records it in this table before anyone uses it. Next free id: ST-218.

 Apply [AGENTS.md](../../../AGENTS.md), [CONTRIBUTING.md](../../../CONTRIBUTING.md) and the [rebuild decision](../../../docs/decisions/engine-first-refonte.md).

## MVP scope

**In.** A: the six stories (S-A1..S-A6). B: B.1 facts and evidence, B.2 interpretation, B.3 review and governance, joint task Q-B1. C: direction G (treatment G3 by default), four places **Needs you · Work · Laws · Knowledge**, C.1 foundations and the G shell, C.2 Needs you, C.3 review by decision, C.4 laws reader, editor and Bench, C.5 Work (work item, pull requests, sessions, terminal, thread), C.6 Knowledge and documents on the existing `anvil.kg.*` actions and a repository read (XR-17). Diagrams: sources shown labelled, a committed image beside its source where one exists, no renderer (XR-10, XR-18). C-TDD highlighting identical in reading and editing. Reuse of existing features first.

**Deferred until after the experiment.** Ask Anvil; automatic knowledge enrichment; general behaviour simulation and rule evaluation (A-C7); advanced graph and knowledge map; Agenda and load; specialised business visualisations (optional, never an MVP condition); diagram rendering (XR-10, decided); relation words and node provenance in `kg.read` (K-2); document full-text search (K-4); ST-197 PR 4; notifications outside the browser; one pilot on several devices.

**Frozen at launch:** objectives; responsibilities; contracts ([contracts.md](contracts.md)); authorization rules (who may act, presence, non-overridable gate rows); identities and revisions; the five scenarios; navigation (four places, the work item frame, depth layers); direction G. **Evolving:** detailed composition of decisions; specialised visualisations; materials, textures, animations; ergonomic adjustments. A change to a frozen item reopens the affected contract row and is recorded in the log.

**Freeze (approved by the pilot on 2026-12-20, `98774464`).** Scope: A S-A1..S-A6 (3.4), B B.1..B.3 and Q-B1 (2.4, plus `repo.files`/`repo.file` in B.1, XR-17), C C.1..C.6 (`03ea9aeb`), the contract task. Contracts: [contracts.md](contracts.md) as of this revision, every row *defined* once C's sync lands. Scenarios S1–S5 and their fixtures. Out: the deferred list above and C.7. After approval, a change to scope or to a contract row needs a pilot decision recorded here.

## Scenarios and coverage

[Five common scenarios](scenarios/README.md), development and rehearsal only, excluded from the scored corpus. They carry the fourteen A × B cases and the ten C-X cases as variants.

| Scenario | A | B | C | Rehearsal |
|---|---|---|---|---|
| [S1 Expiry grace](scenarios/S1-expiry-grace.md) | S-A1, S-A5 (PR 1: `law.check`; PR 2: `law.save`) | B.2 (guarantees) | C.2, C.4 | R4 |
| [S2 Unexplained permission](scenarios/S2-unexplained-permission.md) | S-A1, S-A6 | B.1, B.2, B.3, Q-B1 | C.3 | R2 |
| [S3 Conformance trade-off](scenarios/S3-conformance-trade-off.md) | S-A6 (`unrouted`) | B.1, B.2 | C.3, C.5 | R1 |
| [S4 Interrupted orchestration](scenarios/S4-interrupted-orchestration.md) | S-A1, S-A2, S-A3, S-A6 | B.3 | C.2, C.5 | R3 |
| [S5 Product understanding](scenarios/S5-product-understanding.md) | S-A4 (store documents) | `repo.file` (B.1) | C.6 | R5 |

## Corrections still due

None in the framings once #492 and #493 merge. XR-15 (comparable measures) is due in the new protocol, before scoring.

## Dependencies and parallelism

One graph, in [execution.md §1](execution.md#1-execution-graph), with task-level dependencies where a story starts partly early (B.2's adapter tasks, B.3's state functions, C's fixture work). Three stream sessions run in parallel (pilot, 2026-12-20).

## Integrators of shared files

One integrator per path; others hand them a change, never edit in parallel.

| Path | Integrator | Notes |
|---|---|---|
| `crates/core` (`line_map`) | contract task owner | then frozen; changes by contract amendment |
| `crates/cli/src/call.rs` | B | A hands its hook line (A × B) |
| `crates/diff/src/checkout.rs`, the `repo.*` wiring | B | read primitives for `diff.excerpt` and `repo.file` (XR-17) |
| `crates/cli/src/wiring/prs.rs`, the `merge_verdict` file, `serve/gate.rs` | B | Full zones; `full-paths.toml` updated by B |
| `crates/cli/src/wiring/agents_chantier.rs`, `agents_session.rs` | A | merge order S-A1 → S-A2 → S-A3 → S-A4 → S-A5 PR 2 → S-A6 |
| `crates/web/ui/src/App.tsx`, `route.ts`, `pilotWrites.ts` | C | A's S-A1 `Story.tsx`/`progress.ts` change (`rev`) goes through C's integrator |
| `docs/contract/`, `scripts/full-paths.toml`, `Cargo.toml` (graph) | the PR's owner; orchestrator reconciles collisions | each PR states its contract change |

## Exit criteria

- **A:** its epic exit ([A 05](cycle/05-breakdown.md)); S4 on the real launcher; the joint exits with B.
- **B:** its epic exit ([B 05](decision-diff/05-breakdown.md)); S2 and S3 on real engines; the joint exits with A.
- **C:** its epic exit ([C 07](workshop/07-breakdown.md), C.1–C.6), with S1–S5 as the journeys, keyboard only, 390 px, reduced motion, treatment G3 and the two variants.
- **Integrated MVP:** S1–S5 pass on real engines in one build; every Anvil merge path returns the same verdict; no fixture left on a study-critical path; tested SHA, owner, checks and unresolved limits recorded per stream.

## Rehearsals and polish

| Order | Rehearsal | Needs |
|---|---|---|
| R0 | S1–S5 walked on fixtures in the G shell | C.1, fixtures |
| R1 | S3 (#476 in both profiles) | B.1, B.2, C.3 on fixtures then real |
| R2 | S2 (#33) | B.3, S-A6, C.3 wiring |
| R3 | S4 (interruptions) | S-A1..S-A3, S-A6, C.2, C.5 |
| R4 | S1 (expiry grace) | S-A5 PR 2 (`law.save`), C.4 |
| R5 | S5 (product understanding) | C.6, `repo.file` (B.1); S-A4 for store documents |
| R6 | Integrated: S1 → S2 → S4 on one disposable change, then S5 | all, S-A5 PR 2 included |

Polish (materials, textures, motion, ergonomics) runs on the integrated journeys after R6, never before a journey passes. Each rehearsal is recorded and stays out of the scored dataset.

## Risks

Recorded with evidence in [cross-review-ab.md](cross-review-ab.md) and [cross-review-abc.md §3](cross-review-abc.md#3-risks). Each is replayed in a rehearsal before any claim of observed behaviour.

- [ ] **A — The state machine diverges from real agent work.** S4 on the real launcher (R3).
- [ ] **B — A persuasive explanation hides a consequential decision.** S2 (R2), S3 (R1).
- [ ] **C — A polished screen gives the pilot false confidence.** S2-V1, S1-V9, S5 acceptance 2, C-X cases; diagram inventory corrected (XR-18).
- [ ] **Composition — two subsystems right locally, wrong together.** AB-04, S4-V3, S4 acceptance 1, S5 step 3 (XR-17).

## Conditions to prepare the experiment

- [ ] Freeze the MVP only after the integrated exit and R6.
- [ ] Keep S1–S5, their fixtures and every rehearsal out of the scored briefs and corpus.
- [ ] Write the comparable measures (XR-15): each measure with its source in both arms; treatment-only events stay descriptive.
- [ ] Record one immutable assistance build, clean configuration, store snapshot and product baseline per pair. Resolve the old protocol's install-per-pair wording in favor of one pinned assistance build for the series. Keep product builds separate.
- [ ] Prepare a new comparison protocol before scoring. The [December protocol](../../../docs/experiments/2026-12-anvil-vs-engineer.md) is historical input. Its Engineer setup strips skills and project context. The new control keeps the real orchestration skill, session delegation, task list, action strip, ordinary permissions and the pilot's existing knowledge. Record actual versions and deviations. Never disable orchestre to simulate the control.
- [ ] Capture the control from the pilot's local Orchestration checkout. Inspect harnais/skills/orchestre/SKILL.md, cadre-session.md, kanban.py and bande/ there. Last tracked harnais change observed at planning was `788f6cb`. Verify again at freeze. Keep private operational data out of this repository.
- [ ] Choose fresh comparable briefs after checking what the MVP now solves. Existing E-1 work on Anvil `c7d1f419` and Engineer `14f48506` predates the new comparison. Preserve it separately. Recheck E-2/E-3 suitability. Freeze hidden checks, prompts, budgets and judging rules before either run.
- [ ] Preserve paired starting commits, fresh sessions, equivalent resource budgets, independent contexts and randomized blind review. Measure active pilot time, interruptions, waiting, review time, validity, quality, immediate understanding and defects caught at review. Keep #484's removal of the delayed probe. Preserve prior knowledge, record cross-arm leakage and exclude study overhead. No automatic launch or merge of experimental branches.

## Handoff log

Append a dated row when a decision, ownership, blocker, revision or exit changes. Include a reference to evidence. Keep the board current.

| Date | Scope | Evidence and decision | Next action |
|---|---|---|---|
| 2026-12-19 | All | Pilot requested three MVP workstreams, parallel after individual approval, then comparison against orchestre. No breakdown approved yet. | Collect pilot feedback on each brief. |
| 2026-12-19 | A | Pilot validated A at revision 3.2: AR-A1..AR-A14, epic and S-A1..S-A6 ([record](cycle/05-breakdown.md#pilot-validation)). | Cross-workstream review. |
| 2026-12-19 | B | Pilot validated B at revision 2.2: AR-1..AR-11, B.1/B.2/B.3; `rejected` never overridable ([record](decision-diff/05-breakdown.md#pilot-validation)). | Cross-workstream review. |
| 2026-12-19 | A × B | Devil's advocate review: 3 blocking objections (DA-AB01 reproduced), 4 coordination problems, Q-B1..Q-B6 answered, common merge matrix, 14 scenarios; breakdowns kept ([cross-review-ab.md](cross-review-ab.md)). B side applied in B 2.3 (`6ed3ae72`). | Pilot validates the arbitrations; A corrects its framing; review with C. |
| 2026-12-19 | A × B | Pilot validated Q-B1..Q-B6 and the common merge matrix as written in [cross-review-ab.md](cross-review-ab.md). | A applies its corrections (revision 3.3); review with C. |
| 2026-12-19 | A | A revision 3.3 (`ecb19393`) applies column A of [cross-review-ab.md](cross-review-ab.md); facts rechecked by A, no disagreement. Contract task (`line_map`, common fixtures) to land before S-A1 and B.1. | Review with C. |
| 2026-12-19 | A × B × C | Pilot set the final framing frame: direction G (G3 reference), four places with Knowledge back in the MVP, deferred items listed. Five common scenarios, contracts index and provisional review written; 16 objections (XR-01..XR-16), 3 blocking: `law.check`/`law.save` unowned, no request on an unexplained line, Knowledge without owner. | Transmit correction requests; conclude on C's consolidated revision. |
| 2026-12-19 | A × B × C | Pilot decided XR-01 (A owns `law.check` and `law.save`, S-A5), XR-09 (Knowledge as a read place in C on existing actions), XR-10 (Mermaid as labelled source). Requests sent to A and B. | A and B apply; C after consolidation. |
| 2026-12-19 | B | B 2.4 (`cb9acab5`) applies XR-04, 06, 07, 08; orchestrator check found accept missing on stale and rejected decisions, corrected in the same revision. | A × B × C conclusion. |
| 2026-12-19 | A | A 3.4 (`a14819f2`) applies XR-01 (`law.check` read-only without presence, `law.save` pilot-only, no commit, S-A5 PR 1), XR-02, XR-05; facts rechecked in code. | A × B × C conclusion on C's consolidated revision. |
| 2026-12-19 | A, B | Pilot asked to merge the validated framings: #488 merged (`d903fde7`), #486 merged (`76a66ab5`), merge commits; #487 rebased on `main`. Launch gate stays closed. | C's consolidated revision, then the A × B × C conclusion on this PR. |
| 2026-12-19 | A × B × C | Review concluded favourable on A 3.4, B 2.4, C `f2fb768f` (independent Codex review of C favourable). XR-01..14, 16 resolved; XR-17 opened (no action reads a repository file at a revision; S5 needs it; proposed `repo.files`/`repo.file` on `checkout::tree_files`/`blob_at`, owner B in B.1); XR-18 opened (20 PlantUML sources, 3 PNG; C to correct K-6, RC-K6, C.6 exit). Contracts, scenarios and freeze proposal updated. | Pilot decides XR-17; C's sync checked; pilot approves C. |
| 2026-12-19 | C | C sync `03ea9aeb` checked: contracts on A 3.4 and B 2.4, P-2/P-3 closed, cut line dropped, XR-18 applied, K-2 deferred, S1–S5 as journeys, DA-C22..C26 answered. C raised a seam, recorded as XR-19: a rejected item stays under *Yours* with no action while its correction runs (S4 step 4). | Pilot: XR-17, XR-19, C's approval. |
| 2026-12-20 | A, B, C | Pilot decided: XR-17 owner B in B.1; XR-19 sent to A; C's breakdown approved at `03ea9aeb` with P-1 (runes) and P-5 (palette), P-6 a hypothesis. Requests sent: B 2.5, A 3.5, C to record its validation. | Check B 2.5 and A 3.5; then the freeze and the launch decision. |
| 2026-12-20 | B | B 2.5 (`7f5aca96`, draft #490) applies XR-17: RB-X5 with refusals `invalid_rev`, `path_absent`, `too_large`, `not_declared` and the cap boundary test; RB-X1 a range over it; checked against `checkout.rs` (`tree_files` has no prefix filter, `blob_at` is UTF-8 only, `has_commit`). | Pilot: merge #490. |
| 2026-12-20 | A, C | A 3.5 (`43781002`, #491) applies XR-19, checked. C records the pilot's validation (`876f5941`). | — |
| 2026-12-20 | A × B × C | Independent Codex review folded in ([§2b](cross-review-abc.md#2b-independent-codex-review-2026-12-20)): all ten points confirmed in code or text. Scenarios corrected by the orchestrator (S1 on the real Full cycle, S2 conservative correspondence, S4 step 3, S5 scoped absence, S3 open synthetic PR). Requests sent: B CX-03, A 3.6 CX-04..06, C CX-05, CX-08. S-A5 PR 2 marked on the integrated path; waves adopted. | Check the three revisions, then the freeze. |
| 2026-12-20 | B, C | B 2.5 CX-03 (`0747071c`) and C CX-05, CX-08 (`db3f72b7`: RC-K2 scope, RC-K8 four wordings, citations with head) checked. | A 3.6. |
| 2026-12-20 | A | A 3.6 (`f3d7298a`) applies CX-04, CX-05, CX-06, checked. A showed in code that each phase starts from a fresh copy at a stored commit; pilot decided `law.save` commits the law file alone (author the pilot, `copy_busy`), the commit becomes the next base. S1 updated. | A records the decision; merges and freeze. |
| 2026-12-20 | A | A records the pilot's `law.save` decision (`a22df600`, #491) with its S-A5 PR 1 tests; checked. All framing corrections are in. | Pilot merges #490, #491, #489, #487; freeze; launch decision. |
| 2026-12-20 | All | Pilot merged #491, #490, #489, #487. Final Codex pass on `main`: DA-F01..F06 confirmed. C #492 (DA-F01), A 3.7 #493 (DA-F02, F03: `law.save` bumps `rev`, intent record, `copy_busy` on `lost`, one lock per copy; `law.save` moves to S-A5 PR 2); orchestrator: S2 (code phase not validated before the question, S2-V12, V13), S4 (two hunks, S4-V14), single execution graph and autonomy protocol ([execution.md](execution.md)). Pilot decided: plans validated by wave, three stream sessions. | Pilot merges #493, #492 and this PR, then opens the launch gate. |
| 2026-12-20 | All | Codex review of #492, #493, #494: DA-F07 (C on A 3.7, #492 `ed7a5735`), DA-F08 (A: create-only save intent, one lock per work item shared with the reconciler, #493 `9ef2078e`), DA-F09 (S2: the coder submits `H2` with prechecks; an answer is not a submission; S2-V15), DA-F10 (S4: `d-lock` stays to review after its answer, step 9), DA-F11 (graph with *start after* and *merge after*), DA-F12 (a wave's validation is the go on logic for its units, mandatory stops first, wave 0 included; `AGENTS.md` points to it). | C drops `save_pending` (A settles the pending intent instead); then merge #493, #492, #494. |
| 2026-12-20 | C | C drops `save_pending` and reads `law_save_unbound` (#492, `fe19e68c`); checked: no other `save_pending` or per-path lock left in C. All three PRs ready. | Pilot: merge #493, #492, #494; open the launch gate. |
| 2026-12-20 | All | Pilot merged #492, #493, #494; final independent Codex review: GO on `main` at `98774464`. **Framing frozen** as listed under *MVP scope*; a change to a frozen item needs a pilot decision recorded here. | Open the launch gate. |
| 2026-12-20 | All | **Pilot opened the launch gate.** Started: CodeMirror spike (C.4 T-0, measures only), preparation of the pilot's corpus labelling (B). Stream leads A, B, C launched in separate worktrees to write the wave 0 plans: A K0.3, K0.4; B K0.1, K0.2; C C.1, C.6 T-1. Story ids ST-199..ST-205 allocated. Two review points carried into their cycles, no reopening: S-A5 PR 2 tests resuming two saves made in copies at different bases (an older copy never loses a change already submitted); wave 3 follows the *Start after* / *Merge after* table, B.3 merges before S-A6. | Pilot validates the wave 0 plans in one batch, with the fonts amendment. |
| 2026-12-20 | All | **Pilot validated the wave 0 plans; delegation granted (execution.md §2) for K0.1 (ST-199, #500), K0.2 (ST-200, #499), K0.3 (ST-201, #497), K0.4 (ST-202, #498), C.1a and C.1b (ST-203, #501), C.6 T-1 (ST-204, #502).** Spike report C.4 T-0 validated (ST-205, #496 merged). Accepted: every recommendation of the batch, vendored fonts, navigation as presented, palette subject to its demonstration before merge, S1 corrections (exact `link.grace_ends` span; instrumented verdict and provenance moved to S-A5 PR 1), #476 synthetic SHAs, pin tags `fixture/f476-base`/`fixture/f476-head` (pushed). ST-199 contract amendments accepted in principle; the pilot signs before merge; short Opus re-review before its skeleton. **Q6 amended:** RB-B6 is the canonical command for segmentation and anchor carry, protections against divergent Git configuration kept; a rename invalidates the old path's anchors; a copy keeps the unchanged source's anchors and carries no verdict to the destination; S-A1 shows no file leaves the zone checks (pure rename Gen → Full without hunk) and does not replace `added_lines`' command mechanically. **CodeMirror:** accepted in principle (exact pins, lazy load, 135 kB gzip cap, CSP unchanged); final adoption after the pilot's VoiceOver test, before C.4 T-1; no fallback dropping RC-L11 without a new decision. **Corpus:** labels outside the repository (`~/Perso/anvil-corpus-b/`), eligibility of C-06, C-07, C-08 checked before the evaluation freezes, no label or prediction by agents. Mandatory stops and demonstrations unchanged. | Wave 0 runs; leads prepare wave 1 plans (S-A5 PR 1, S-A1, B.1, B.2 adapter tasks). |
| 2026-12-20 | C | Pilot's VoiceOver test (Safari, Chrome, 5,000 lines): identification, manual navigation, search, narrow display and contrast OK; read-only state and read/edit transition not announced; Safari continuous reading fails past the rendered lines; diagnostics not accessible. **Decision:** CodeMirror amendment validated definitively (135 kB gzip cap, exact pins, lazy load, CSP unchanged); RC-L11 unchanged; advanced accessibility deferred after the MVP, recorded in the backlog (#506), not a C.4 exit criterion; no alternative reading mode. Stop before C.4 T-1 lifted. | C.4 plan with wave 2. |
| 2026-12-20 | C | C.6 T-1 Markdown reader merged (#502); C.1 plan merged (#501). Pilot approved C.1a's palette values with `--rule-under` as a palette key; T-9 stop lifted; check that `--rule-engraved` uses the local colours on a nested G3 leaf; checks and review before merge. | C.1a (#504) to merge, then C.1b. |
| 2026-12-20 | B | **Pilot signed ST-199** (`line_map`, contract `docs/contract/ST-199.md`): public API, anchor carry rules, canonical command (RB-B6), the five consumer duties, and the `@@` amendment (a malformed `@@@` is `BadHunk`). Merged (#500, `a8e9325b`) after syncing with `main`; anvil-core fmt, clippy, 378 tests and doctest green. After the merge, ST-206's devil's advocate (O-1) found holes in the canonical command's neutralisation (submodules hidden or erroring, `core.bigFileThreshold`, checked-out `.gitattributes`, partial clones, exact renames vs `renameLimit`): a contract amendment, mandatory stop, to be put to the pilot. Corpus: C-06 #407 → commit `2c711154`, C-07 #484 → commit `986e0b41`, C-08 #406 kept; dev and evaluation split unchanged; labels outside the repository. | B proposes the CANON amendment; pilot decides. |
| 2026-12-20 | A, B | Wave 0 engine units merged: K0.1 `line_map` (ST-199, #500, signed), CANON amendment A1 signed (#509: canon-2, git ≥ 2.45.0, `unsafe_attributes`, local objects only), AB-04 regenerated (#511), K0.2 F-476 (ST-200, #499), K0.3 F-ATLAS (ST-201, #497), K0.4 F-STORE (ST-202, #498); each synced with `main` and checked by the orchestrator before merge. Helpers live in `crates/*/tests`, data in `fixtures/mvp/`. C.1a merged (#504). | Wave 1 batch. |
| 2026-12-20 | A, B | **Pilot validated the wave 1 plans; delegation granted for ST-206 (B.1, #508), ST-207 T-1..T-10 (B.2, #512), ST-208 (S-A1, #505), ST-209 PR 1 (S-A5, #510).** Amendments: ST-208 a binary change changes the patch hash (full blob ids, RG-208-32 fixed), replay key keeps the full payload hash (8 characters for display only), F-STORE S4 (s-7 active on a2; no-session variant built separately), `outside_cycle`, gesture merges pinned, `prs.merge` gap until B.3. ST-209 code `missing` with the human wording "unresolved name", instrumented `B0'` with provenance, targeted `dirty`, Laws-screen guard now, AC5/AC7 to PR 2, **`\rigor` drift detected in PR 1 (both ways, blocking)**, Full families agreed, separate `graph.py` PR presented for `ci-change`, scoped to the dev dependency if possible. ST-206 recommendations accepted (four PRs, declared repositories on every path, new contracts, temporary git 2.45.0 from a verified official archive, no system install); consumers of v1 `requested_ref` made explicit; the PR that brings `CANON_ARGS` named for ST-208 PR 2. ST-207 Full scope, confinement, model parameters, OAuth only in production: `ANTHROPIC_API_KEY` removed, the auth-refusal probe can never fall back on the pilot's account, raw debug logs stay local, no host allowed automatically (an extra host is a stop), no evaluation-corpus case in live checks, paid calls only on the pilot's explicit go at the check, helper-extraction PR opened and tracked. Contract signatures and merge stops unchanged. | Wave 1 runs; C.1b and the woff2 fix continue; wave 2 plans next. |
| 2026-12-20 | B | **Pilot signed ST-206 PR 1** (`5c37cdd8`): RG-11 (flat `start`/`end` for `diff.excerpt`), RG-12 (declared-repository check at the shared door `call::execute`, nothing in `serve/gate.rs`), `HYPHEN_VALUES`, `diff.excerpt` available with module `diff`; role cards stay closed; any future opening to an agent session needs an end-to-end authorization test (`confined` then `declared()`); effective read scope of `diff.excerpt` documented in `docs/contract/ST-206.md`. Merged (#508, `00d9e187`) after removing a stray `laws/agents.spec` change. ST-207 PR 1a merged (#512, `846f2d39`). Defect found: the cli test suite rewrites `laws/agents.spec` in the repository tree and, since F-ATLAS, adds the fixture's REF-01 checks; A owns the fix (no test writes the tree, no fixture tag reaches `laws/*.spec`); meanwhile sessions stage named paths only. | A's fix PR. |
| 2026-12-20 | B | Corpus labelled by the pilot (outside the repository, no prediction seen before labelling). C-05 and C-06 annotated by Codex after an unsuccessful first human attempt, provenance in the sheets; C-05 stays held out and results are reported with and without it. Dev/evaluation split and contamination protections unchanged. Structural check by the orchestrator with a script printing no content: 8 sheets valid. Annotation-tool traces reserved for a later independent ergonomic analysis, not used. | Pilot: held-out cases without C-05 carry no decision (decision pending). |
| 2026-12-20 | B, C | Codex exploratory UX study and independent extensibility review (`~/Perso/anvil-etude-ux-2026-12-20/partageable/` 02, 03; 04 examined before the experiment; confidential folder not read). **Conclusions:** keep G's four reading levels; the pilot picks the depth, an extra explanation unlocks no merge gate; usefulness judged by whether the pilot can explain what he approves, cite the proof and name an uncertainty before the verdict. B can already represent declared vs inferred grounds, unknown rationale, hypothetical risks and complete-with-zero-decisions, but has no field for novelty or a prior decision's identity, and no standalone explanatory field. C's levels, registers, unknowns, freshness, generic rendering and history-based return give a testable base; Agents and Roadmap in Work do not validate the PR review journey. `diff.excerpt` reads the revision given (`side` is a label): an old proof must use the comparison's resolved base, or a valid range may show other text without error. **Checks added to the planned B and C reviews (fixtures only):** unavailable vs complete-empty-with-residue vs decision with unknown rationale render distinctly, no safety inferred from emptiness; a declared citation never orphaned when its document is absent; an old proof whose lines exist at the head with other content, document round trip twice at 390 and 1440 px with deferred loading (text, revision, decision, level, scroll, focus); head change during reading marks the revision stale and carries no verdict by position. **Future arbitration, not now:** a typed link to a prior decision, and whether an explanation that influences the verdict belongs to the reviewed revision (RB-V6). Translation, technical help and prior-decision qualification stay exploratory; no contract, story or priority change. | Leads B and C fold the checks into their planned reviews. |
| 2026-12-20 | B | Pilot decisions. **B.2 deny-list:** RG-ST207-22 amended with `id_ecdsa`, `id_dsa` and `.env` as a path component (file, directory at any depth, `.env.*`), each with a non-transmission test, in ST-207 PR 1b. The live-network test stays behind an explicit opt-in; the `laws/` contamination fix has priority. **Corpus:** two complementary evaluation cases, C-09 (business) and C-10 (technical/architectural), labelled by the pilot before any prediction; candidates selected outside the repository by a separate agent (not B, so B never learns the held-out set) on criteria fixed in advance (merged before 2026-12-20, 1–8 source files, 20–400 changed source lines, an in-repository document naming the change; business rule vs structural boundary), facts only, no label. Original split and AR-5 thresholds unchanged; C-09/C-10 results reported apart from the original corpus; results with and without C-05; any metric without a denominator reported as not evaluable. Does not block development. | Pilot picks C-09 and C-10 and labels them. |
| 2026-12-20 | all | `laws/` contamination fixed (#518): the conformance run calls `law.compile` with `check`, and the law scan skips `fixtures/`. Pilot decisions: **lever 1**, a lead may run two subagents in parallel on disjoint files (own worktrees and target dirs); **lever 2**, C writes one of A's wave 2 plans once C's current work is done, A keeps ownership and reviews it. **`repo.file` metadata:** agreed in principle, separate PR after ST-206 PR 2, signed before merge, S5 kept: the revision read is kept apart from the last commit that modified the document (id, committer date ISO 8601 UTC, author name without email); unavailable metadata never blocks the read; the git date is never presented as the date a decision was taken. ST-204 A-3 second half (exact symbol location, S5 step 5): B checks what B.1 offers before any S5 amendment. Confirmed: public keys withheld, default suite opens no outside connection (ST-212, C), independent DA per plan, "residue" = changed lines no decision explains. C's four wave 2 plans are validated with the full wave 2 batch. | B: symbol location answer. |
| 2026-12-21 | A, B, C | Pilot decisions. **ST-208 PR 1:** agreement in principle, signature suspended: M-1 reversed (`digest` required on `validate`, RG-208-8), M-3 (session authority re-read under lock, no record nor notification on refusal), `end` on an ended item with absent/stale `rev` (no side effect, replay kept), M-4 (`rev_stale` state consistent with `show` or limit stated), RG-208-48 enforced at launch, consumers migrated, then independent Opus review; contract rows presented again before signature. Found and fixed: absent `rev` was read as 0 and accepted on rev-0 items; `cites` enforced as the contract says. **#520** restricted to the dev edge `anvil-agents → anvil-ctdd` (`ALLOWED_DEV`, tests dev/normal/build); pilot sets `ci-change`. **ST-209** `zones.toml` narrowed to the paths it changes. **ST-207 PR 1b (#521):** contract agreed in principle; F-4 no retry after unreadable output with exit 0; total cap $1 per execution (or gap presented); F-10 reduced probe PATH and positive observation of no authentication at step 0, empty/unreadable/ambiguous output is a stop; no paid call; `ai_live` steps 1, 3, 4 need `ANVIL_LIVE_NETWORK=1` (3 and 4 also `ANVIL_LIVE_PAID`), steps 0 and 2 without outside network. **T-18** dropped (no shared shape, divergence documented, no new dependency); the unbounded wait in `claude_code::run` is investigated separately. **Symbols:** `start`/`end` for Rust symbols in the report agreed in principle; ST-204 A-3 also needs S5 step 5 shown on an unchanged symbol at the current revision with no PR report (B with C). **ST-205** split: PRs 1–4 stay, PRs 5–6 become ST-213; pilot functional review after PR 3. **Presence I-3:** global fix in ST-214 (cancelled before send, explicit refusal, unknown after lost response; no automatic replay; both `store.tsx` paths). **ST-212** (#522): seven arbitrations and revised amendment agreed; final signature after coordination with ST-207's live steps; the proxy alone is never presented as proof that the whole suite is network-isolated. Wave 2 plans of C out as drafts (#523–#526); S-A4 planned by C in ST-197 under A's review (lever 2). | Contract rows of ST-208 and ST-207 to present; S5 symbol walk-through. |
| 2026-12-21 | all | Story ids centralized after three collisions: the table above is the reservation record (ST-206..ST-217). Pilot decisions: **ST-206 P-5 signed** with the `%XX` path encoding (counter on raw bytes; invalid bytes and `%` as `%XX`; valid Unicode kept; tests separating invalid bytes, literal `%XX` and a real U+FFFD) and missing review fields explicitly unavailable until B.3; technical fixes mandatory before merge. **git 2.45.0:** fingerprint `96E07AF25771955980DAD10020D04E5A713660A7` confirmed by the pilot on kernel.org; gnupg installed by the pilot; download, signature check of `.tar.sign`, isolated build, no system git. **ST-207 PR 1b:** no automatic retry by Anvil (loop and remaining budget removed); Claude Code's internal retries documented; soft 1 USD budget per run, no absolute cap guaranteed; F-10 closed list of fields; a skipped step never counts as passed; signature after these and a full green suite on a quiet machine; no paid live check. **ST-215** option 3 (private temp files unlinked after open, bounded read, daemon never killed, no real daemon launch, no new dependency). **ST-212:** double condition (explicit live opt-in in code and `ANVIL_LIVE_NETWORK=1`; ordinary `Mode::Open` stays stubbed), changed lines only for signature. **C.4:** breakdown of ~60 sessions requested before any feature cut; keep Laws↔Knowledge navigation without losing work. **ST-214:** malformed response after a write is unknown; client-synthesized error vs server refusal; a re-read is not proof; no request id nor outcome lookup in the MVP; per-action replay guarantees, transition vs side effects (`review` has no `already`; `end`/`abandon` may clean up on replay); local warning studied; signature with the wave 2 batch. Project registry approved as the repositories source of hand-run stories. C paused for builds (machine load), A may run up to three subagents. | Signatures: ST-207, ST-208, ST-212 changed rows. |
