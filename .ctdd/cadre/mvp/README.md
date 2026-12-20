# Anvil MVP — general orchestrator's log

19 December 2026 · Planning baseline `cbe0c9e7` (#484) · **A and B approved and on `main`; A × B × C review concluded favourable ([cross-review-abc.md](cross-review-abc.md)); C consolidated and synchronised (`03ea9aeb`); C approved 2026-12-20; Codex review folded in (CX-01..10); B 2.5 (#490), A 3.5→3.6 (#491) and a C revision due before the freeze; launch gate closed**

The pilot wants to compare a usable Anvil MVP with the way they already run multiple agents through the everyday **orchestre** harness. All three workstreams define the treatment. Running the comparison earlier would answer a different question.

The product goal is to delegate execution while retaining the ability to understand, challenge and own the product, including without a software engineering background. The pilot should be able to follow a product intention through a decision, the changed behavior, its evidence and its limits. A study with one experienced pilot cannot establish accessibility for everybody.

## Read this first on resume

1. Read the three briefs linked below, the latest handoff and the current Git and PR state. Check for work in progress before allocating IDs. The planning baseline is a reference, never a request to reset a checkout.
2. **The launch gate is closed.** Only framing, review and revision of these proposals are in scope until the pilot explicitly accepts each breakdown. Record the approved brief revision, date and pilot reference independently. Merging this documentation or approving one brief does not launch anything. Reconfirm affected scope if a shared boundary changes materially.
3. Once A, B and C are approved, start **all three streams together** with separate owners and worktrees. Start the contract task, S-A5 PR 1 and C.1 at once, then S-A1 and B.1 (see Dependencies). An approved breakdown authorizes planning and scaffolding under the repository rules. Each implementation story still follows its own C-TDD cycle and applicable gates.
4. Only the general orchestrator updates this log. Each stream reports the work item, PR/head, demonstrated outcome, next action, blocker and decision needed. Reconcile against actual code and checks at each handoff. Keep task-level status in the authoritative story mechanism. Never infer completion from an agent exit or a merged planning PR.
5. After all three exits and the integrated rehearsal pass, freeze the MVP and the revised study conditions. Only then run paired trials. Development tests and rehearsals continue throughout.

## Validation state

| Stream | Breakdown | Approved revision / date / pilot record | Latest revision (not on `main`) | Open | Next action |
|---|---|---|---|---|---|
| [A · Cycle](cycle.md) | approved | Revision 3.2, 2026-12-19, [pilot validation](cycle/05-breakdown.md#pilot-validation) (`68760df7`) | 3.4 `a14819f2`, **on `main`** (#488 merged `d903fde7`) | — | A × B × C conclusion |
| [B · Decision Diff](decision-diff.md) | approved | Revision 2.2, 2026-12-19, [pilot validation](decision-diff/05-breakdown.md#pilot-validation) (`f9129cfa`) | 2.4 `cb9acab5`, **on `main`** (#486 merged `76a66ab5`) | — | A × B × C conclusion |
| [C · Workshop](workshop.md) | approved | `03ea9aeb`, 2026-12-20, pilot in chat: C.1–C.6, P-1 runes, P-5 palette (direction G chosen 2026-12-19) | `03ea9aeb` (#489): consolidated `f2fb768f` (independent Codex review favourable) + contract sync on A 3.4, B 2.4, DA-C22..C26, XR-18 | — | Merge #489 |
| A × B | validated | [cross-review-ab.md](cross-review-ab.md), arbitrations validated 2026-12-19 (`766f543f`) | — | contract task | — |
| A × B × C | concluded, favourable | [cross-review-abc.md](cross-review-abc.md), [contracts.md](contracts.md), [scenarios](scenarios/README.md) | this PR | XR-15 (before scoring) | Check the revisions; freeze |

Execution: not started for any stream. Story labels (S-A1..S-A6, B.1..B.3, C.1..C.6) reserve no story numbers. Apply [AGENTS.md](../../../AGENTS.md), [CONTRIBUTING.md](../../../CONTRIBUTING.md) and the [rebuild decision](../../../docs/decisions/engine-first-refonte.md).

## MVP scope

**In.** A: the six stories (S-A1..S-A6). B: B.1 facts and evidence, B.2 interpretation, B.3 review and governance, joint task Q-B1. C: direction G (treatment G3 by default), four places **Needs you · Work · Laws · Knowledge**, C.1 foundations and the G shell, C.2 Needs you, C.3 review by decision, C.4 laws reader, editor and Bench, C.5 Work (work item, pull requests, sessions, terminal, thread), C.6 Knowledge and documents on the existing `anvil.kg.*` actions and a repository read (XR-17). Diagrams: sources shown labelled, a committed image beside its source where one exists, no renderer (XR-10, XR-18). C-TDD highlighting identical in reading and editing. Reuse of existing features first.

**Deferred until after the experiment.** Ask Anvil; automatic knowledge enrichment; general behaviour simulation and rule evaluation (A-C7); advanced graph and knowledge map; Agenda and load; specialised business visualisations (optional, never an MVP condition); diagram rendering (XR-10, decided); relation words and node provenance in `kg.read` (K-2); document full-text search (K-4); ST-197 PR 4; notifications outside the browser; one pilot on several devices.

**Frozen at launch:** objectives; responsibilities; contracts ([contracts.md](contracts.md)); authorization rules (who may act, presence, non-overridable gate rows); identities and revisions; the five scenarios; navigation (four places, the work item frame, depth layers); direction G. **Evolving:** detailed composition of decisions; specialised visualisations; materials, textures, animations; ergonomic adjustments. A change to a frozen item reopens the affected contract row and is recorded in the log.

**Freeze proposal (to approve before launch).** Scope: A S-A1..S-A6 (3.4), B B.1..B.3 and Q-B1 (2.4, plus `repo.files`/`repo.file` in B.1, XR-17), C C.1..C.6 (`03ea9aeb`), the contract task. Contracts: [contracts.md](contracts.md) as of this revision, every row *defined* once C's sync lands. Scenarios S1–S5 and their fixtures. Out: the deferred list above and C.7. After approval, a change to scope or to a contract row needs a pilot decision recorded here.

## Scenarios and coverage

[Five common scenarios](scenarios/README.md), development and rehearsal only, excluded from the scored corpus. They carry the fourteen A × B cases and the ten C-X cases as variants.

| Scenario | A | B | C | Rehearsal |
|---|---|---|---|---|
| [S1 Expiry grace](scenarios/S1-expiry-grace.md) | S-A1, S-A5 (PR 1: `law.check`, `law.save`) | B.2 (guarantees) | C.2, C.4 | R4 |
| [S2 Unexplained permission](scenarios/S2-unexplained-permission.md) | S-A1, S-A6 | B.1, B.2, B.3, Q-B1 | C.3 | R2 |
| [S3 Conformance trade-off](scenarios/S3-conformance-trade-off.md) | S-A6 (`unrouted`) | B.1, B.2 | C.3, C.5 | R1 |
| [S4 Interrupted orchestration](scenarios/S4-interrupted-orchestration.md) | S-A1, S-A2, S-A3, S-A6 | B.3 | C.2, C.5 | R3 |
| [S5 Product understanding](scenarios/S5-product-understanding.md) | S-A4 (store documents) | `repo.file` (B.1) | C.6 | R5 |

## Corrections still due

| Stream | Requests ([cross-review-abc.md §4](cross-review-abc.md#4-correction-requests-to-transmit)) |
|---|---|
| A | Done in 3.4 (`a14819f2`): XR-01, XR-02, XR-05. 3.5 and 3.6 (`f3d7298a`, draft #491): XR-19, CX-04, CX-05, CX-06; `law.save` commits (pilot 2026-12-20) |
| B | Done in 2.4 (`cb9acab5`): XR-04, XR-06, XR-07, XR-08. 2.5 (`7f5aca96`, draft #490): XR-17, RB-X5 `repo.files`/`repo.file` in B.1, `diff.excerpt` as a range over it; B.1 size unchanged; cap value set in B.1's specs. CX-03 done (`0747071c`): a request never clears a rejection |
| C | Done in `03ea9aeb`: XR-03, 09, 11–14, 16, 18; contracts on A 3.4 and B 2.4; validation recorded `876f5941`; CX-05, CX-08 done `db3f72b7` |
| Orchestrator | XR-15 comparable measures in the new protocol; contract task scope |
| Pilot | Decided 2026-12-20: XR-17 owner B (B.1), XR-19 sent to A, C approved with P-1 and P-5. Decided 2026-12-19: XR-01, XR-09, XR-10 |

## Dependencies and parallelism

```
launch ─┬─ contract task (line_map, fixtures F-*) ─┬─ S-A1 ─┬─ S-A2 ── S-A3 ─┬─ S-A6 ─┐
        │                                          │        └─ S-A4 (2 PRs)  │        │
        │                                          └─ B.1 ── B.2 ── B.3 ◄────┴────────┤ joint Q-B1
        ├─ S-A5 PR 1 (law engine, `law.check`, `law.save`) ─── S-A5 PR 2 (after S-A3, S-A4 PR 2)     │
        ├─ C.1 (G shell) ─┬─ C.2 fixtures ─ wiring after S-A3 + B.3 summary      │
        │                 ├─ C.3 fixtures (B.1) ─ wiring after B.3, S-A6 ◄──────┘
        │                 ├─ C.4 fixtures ─ wiring after S-A5 PR 1 (spike CodeMirror first)
        │                 ├─ C.5 fixtures ─ wiring after S-A2, S-A3
        │                 └─ C.6 on kg.* ─ documents and diagrams after B.1 repo.file, store documents after S-A4
        └─ C.6 T-1 Markdown reader (independent of C.1)
```

Truly parallel from day one: the contract task, S-A5 PR 1, C.1, C.6's Markdown task, the CodeMirror spike, B.2's adapter and data-policy tasks. After the contract task: S-A1 and B.1. C's stories run on fixtures until their wiring dependency merges. Critical path: contract task → S-A1 → S-A2 → S-A3 → S-A6 → B.3 joint exit. The integrated exit also needs **S-A5 PR 2** (real mandatory checks wired to the gate, after S-A3 and S-A4 PR 2): B.3 builds its gate on S-A1's function and fixtures, but R6 cannot pass without it.

Waves (Codex §7, adopted): 0 contract task; 1 S-A1, S-A5 PR 1, B.1, C.1; 2 S-A2..S-A4, B.2, C.2, C.4, C.6 on fixtures; 3 S-A5 PR 2, S-A6, B.3, C.3, C.5 and wiring; 4 rehearsals R0–R6; 5 polish. A's shared-file order holds inside each wave.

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
| R4 | S1 (expiry grace) | S-A5 PR 1, C.4 |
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
