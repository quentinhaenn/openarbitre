# Anvil MVP — general orchestrator's log

19 December 2026 · Planning baseline `cbe0c9e7` (#484) · **A and B approved, A × B arbitrations validated and applied by both streams ([cross-review-ab.md](cross-review-ab.md)), C in review; launch gate closed**

The pilot wants to compare a usable Anvil MVP with the way they already run multiple agents through the everyday **orchestre** harness. All three workstreams define the treatment. Running the comparison earlier would answer a different question.

The product goal is to delegate execution while retaining the ability to understand, challenge and own the product, including without a software engineering background. The pilot should be able to follow a product intention through a decision, the changed behavior, its evidence and its limits. A study with one experienced pilot cannot establish accessibility for everybody.

## Read this first on resume

1. Read the three briefs linked below, the latest handoff and the current Git and PR state. Check for work in progress before allocating IDs. The planning baseline is a reference, never a request to reset a checkout.
2. **The launch gate is closed.** Only framing, review and revision of these proposals are in scope until the pilot explicitly accepts each breakdown. Record the approved brief revision, date and pilot reference independently. Merging this documentation or approving one brief does not launch anything. Reconfirm affected scope if a shared boundary changes materially.
3. Once A, B and C are approved, start **all three streams together** with separate owners and worktrees. Start A1, B1 and C1 concurrently. Respect the handoffs below within the streams. An approved breakdown authorizes planning and scaffolding under the repository rules. Each implementation story still follows its own C-TDD cycle and applicable gates.
4. Only the general orchestrator updates this log. Each stream reports the work item, PR/head, demonstrated outcome, next action, blocker and decision needed. Reconcile against actual code and checks at each handoff. Keep task-level status in the authoritative story mechanism. Never infer completion from an agent exit or a merged planning PR.
5. After all three exits and the integrated rehearsal pass, freeze the MVP and the revised study conditions. Only then run paired trials. Development tests and rehearsals continue throughout.

## Approval and execution board

| Stream | Breakdown | Approved revision / date / pilot record | Execution | Owner / active work / PR | Next action |
|---|---|---|---|---|---|
| [A · Cycle](cycle.md) | approved | Revision 3.2, 2026-12-19, [pilot validation](cycle/05-breakdown.md#pilot-validation) (#488 `68760df7`) | Not started | Framing session · #488 | Cross-workstream review with C |
| [B · Decision Diff](decision-diff.md) | approved | Revision 2.2, 2026-12-19, [pilot validation](decision-diff/05-breakdown.md#pilot-validation) (#486 `f9129cfa`); 2.3 (`6ed3ae72`) applies A × B | Not started | Framing session · #486 | Cross-workstream review with C |
| [C · Workshop](workshop.md) | to_validate | — | Not started | Framing session · #489 | Pilot review; then cross-review with A and B |

The labels A1–C7 are proposed work packages. They reserve no story numbers. Split only when needed for a reviewable PR. Apply [AGENTS.md](../../../AGENTS.md), [CONTRIBUTING.md](../../../CONTRIBUTING.md) and the [rebuild decision](../../../docs/decisions/engine-first-refonte.md). Do not carry historical per-epic exceptions forward automatically.

## Coordination and parallel work

| Producer | Deliverable | Consumer and when needed |
|---|---|---|
| A2 | Transition table, actor and revision checks, invalidation and recovery examples | B5 for review lifecycle, C5 for actions and blocked states |
| B1 | Versioned report examples, including partial, empty and stale cases | C6 can prototype before extraction works. A2 agrees on review events with B1 |
| A4 | Law source, revision, diagnostics, verification and save semantics | C4 binds the native editor after prototyping with fixtures |
| C2 | Pilot journeys and vocabulary, unanswered interaction questions | A and B validate whether their outputs support each screen |
| B4–B5 | Real reports, decision revisions and review actions | C6 replaces fixtures. A5 exercises clarification and rework |

Agree on sample inputs and outputs first. A owns work and session rules, B owns extraction and review evidence, C owns presentation. Keep cross-module contracts in the foundation where required. Assign one integrator per shared path before concurrent edits to wiring, schemas or the application shell. When blocked, continue independent packages and surface the exact decision needed. No shared mutable checkout or test store.

## Risks for the cross-workstream review

A × B is recorded in [cross-review-ab.md](cross-review-ab.md); the review with C follows. Trace the same change through A, B and C during the joint design review. Record the evidence, remaining uncertainty and owner for each risk. Replay the scenario during the integrated rehearsal before claiming observed behaviour.

- [ ] **A — The state machine diverges from real agent work.** Interrupt a session while clarification is pending, resume elsewhere and deliver a late reply from the old session. Trace the actual entry points and persisted events. Check which task resumes, who may act and why the obsolete reply cannot advance it.
- [ ] **B — A persuasive explanation hides a consequential decision.** Put a lock change and a change to access rights in one hunk. Explain only the lock. Check that the exact omitted authorization change remains discoverable as uncovered evidence and that the report exposes the review consequence.
- [ ] **C — A polished screen gives the pilot false confidence.** Show that partial report, then revise the head after a rejection and withdraw the change. Ask the pilot to locate the uncovered code, explain the product impact, identify which verdict still applies and say what action is safe. Compare the answer with the diff and event history.

## Integrated exit and handoff to the study

- [ ] A, B and C each provide the exit evidence in their brief. Record the tested SHA, owner, checks and unresolved limits.
- [ ] Rehearse one disposable change end to end. An expiring link affects an open session. Find the rule, submit a change, interrupt and resume an agent, inspect excerpts, request clarification, receive a revised head and re-examine the affected decision. Verify the pilot can explain the outcome and the uncovered case. Keep this rehearsal out of the scored dataset.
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
