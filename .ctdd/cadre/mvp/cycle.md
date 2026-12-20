# A — A reliable C-TDD cycle

[General orchestrator](README.md) · Proposed breakdown for pilot review · Baseline `cbe0c9e7`

**Framing (revision 3.7 after DA-F02 and DA-F03; revision 3.6 after the A × B × C review, its XR-19 and the Codex review CX-04..06 (`law.save` commits, decided by the pilot on 2026-12-20); revision 3.3's A × B arbitrations validated by the pilot on 2026-12-19; revision 3.2 validated by the pilot on 2026-12-19, on `225e5c23`, B read at `f9129cfa`):** [audit](cycle/01-audit.md) · [gaps](cycle/02-gaps.md) · [requirements and state machines](cycle/03-requirements.md) · [architecture and contracts with B and C](cycle/04-architecture.md) · [epic, stories and arbitrations](cycle/05-breakdown.md) · [devil's advocate and responses](cycle/06-da-review.md).

**Outcome.** The pilot can delegate a story, see who owes the next action and why, recover after interruption and verify which guarantees hold for the current revision. Failure or silence by an agent must never count as validation.

## Starting point

- [Rebuild 4](../refonte-4-epics.md) covers the compiler, governance, router and context pack. [ST-70](../../../docs/decisions/ST-70-session-states.md) describes observed session states. [ST-192](../../stories/ST-192/01_story.md) covers role cards. Keep pilot presence, role restrictions and separation of test author and coder.
- In [chantier.rs](../../../crates/agents/src/chantier.rs), State, builtin_full, builtin_light, submit, decide_in, reopen and gate already implement phase rules. Full has sheet, da, skeleton, code and review. Light has sheet, code and review. [machine.rs](../../../crates/agents/src/machine.rs) computes the launch owed after a decision. [session.rs](../../../crates/agents/src/session.rs) maps observations. [precheck.rs](../../../crates/agents/src/precheck.rs) checks submissions.
- Reconcile [ST-197 decisions](../../stories/ST-197/01_story.md), [task status](../../stories/ST-197/state.json) and [contract](../../../docs/contract/ST-197.md). PR #477 delivered T-14–T-16 (backup, close on merge and related docs). T-1–T-13 and T-17–T-19 remain marked todo at baseline. agents_progress.rs still reads state.json. Confirm actual delivery and outstanding branches before assigning any work.
- The six rules in [agents.law](../../../laws/agents.law) and [their spec](../../../laws/agents.spec) provide a concrete exercise. Reproduce the reported zero activations at the selected SHA and inspect both historical E-1 approaches before reimplementing anything.

## Proposed packages

| ID | Depends on | Work and review evidence |
|---|---|---|
| A1 | All three approvals | Inventory every writer, reader and launch path. Map ST-197 tasks to shipped code, remaining stories and conflicts. Reproduce a missing return and a stale task view. Identify the authoritative record per entity. |
| A2 | A1 | Specify transitions, guards, roles, effects and failure outcomes. Exercise invalid transitions with red tests. Share representative events and allowed actions with B1/B5 and C5. |
| A3 | A2 | Complete agreed store and recovery work. Commit accepted transitions and their effects consistently. Demonstrate retry without duplicate launches, concurrent task claims, recovery and refusal of stale submissions. |
| A4 | A1, can overlap A2–A3 | Exercise real laws, diagnostic positions, minimum activations, drift and skeleton locks. Trace compile, verify, submit and Git gates separately. Publish the exact checks actually enforced, plus the revision and diagnostics contract for C4. |
| A5 | A3, A4 | Run full and light journeys, including refusal, rework, agent loss, restart and merge. Integrate a clarification from B5 when available. Record observable results in both the store and the pilot UI. |

## State model to validate

Keep domain transitions pure where possible. For each event specify actor, entity, expected revision, preconditions, outcome or refusal, history and any effect owed. Reuse existing Rust types and tests. Introduce a shared abstraction only after demonstrating a repeated need.

| Entity | Example transition | Guard or invariant |
|---|---|---|
| Work item | Active to ready for merge | Required phases and current approvals are complete |
| Phase | In progress to awaiting validation to validated, or back for changes | Eligible submitter, authorized pilot, current document revision |
| Task | Ready to claimed to awaiting verification to done | One responsible owner, dependencies satisfied, explicit evidence |
| Session | Running to waiting, exited, interrupted or failed | Process observation alone cannot close a task |
| Pilot decision | Proposed to accepted, rejected, clarification requested or stale | Match the reviewed revision. B owns decision evidence and meaningful changes |

Treat these as behavioral examples. Derive displays from existing facts when possible. Keep analysis jobs and independent task execution concurrent where prerequisites permit. A clarification must survive a restart and return to the correct task. A repeated event must not duplicate a pilot choice or side effect.

Preserve ST-197's single sheet gate, archived historical stories and handling of in-flight stories unless explicitly revised. Distinguish the existing repository workflow from the target store-backed product. Keep laws, generated specs, tests and code versioned. Check backup and restore before changing authority. Never switch live work to an unfinished writer.

## Exit evidence

- [ ] A pilot can identify the blocking condition, owner, last transition and safe next action without reading a transcript.
- [ ] Restart during validation, repeated submission, simultaneous claim, missing agent return, reopened prerequisite and stale approval are covered by executable tests. Show the wrong cases tried.
- [ ] A law edit invalidates obsolete evidence. A below-threshold Full rule blocks and the pilot sees the reason. Demonstrate a broken implementation detected by its tests.
- [ ] Full and light stories complete with their actual gates. Show where the system enforces each gate and where it relies on a human convention.

## References and decisions for review

[Stately simulation](https://stately.ai/docs/simulate-mode) inspires event-by-event inspection. [Kiro specs](https://kiro.dev/docs/specs/) illustrates requirements-to-task navigation. [Rattle](https://github.com/anthropics/rattle) motivates explicit assumptions and evidence. Keep passing tests, activation counts, model checks and formal proofs distinct.

Approve the ST-197 reconciliation first, separate entity lifecycles and the recovery scenarios above. A universal workflow framework, a full event-sourcing rewrite and a new proof language are outside the proposed MVP.
