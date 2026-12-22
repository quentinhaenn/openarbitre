# Positioning and research track

The directing document is [product-direction.md](product-direction.md); this page keeps the vision's wording and the research track.

## Product vision (pilot, 2026-12-21)

> I don't want to manage AI agents. I want to own my software.
>
> Anvil remembers where I was, tells me what changed, and prepares what needs me.

Anvil is the pilot's daily workspace and personal assistant for steering software. The problem it solves is the cognitive load of many sessions, projects, interruptions and decisions: delegate massively, keep understanding and authority.

Four promises:
1. **I can leave.** Agents keep working within their mandate.
2. **I can come back.** I understand quickly what happened while I was away.
3. **I can focus.** Anvil filters and ranks what asks for me.
4. **I stay the owner.** I can understand, contest and change the decisions taken.

**Experience principle.** Every screen has already done part of the thinking before the pilot arrives. Progressive disclosure: an intelligible summary, then consequences and decisions, then technical detail, then proofs and original sources. Facts, interpretations, declared intents and unknowns stay distinct. The interface keeps the working context, limits interruptions and groups arbitration requests.

**Design.** G3 is Anvil's official cross-cutting design system, generalised screen by screen as deliveries extract shared components, with each composition fitted to its use. The quality bar: open next to Tern, Linear, Zed or Conductor without a break in professional quality.

**Division of responsibilities.** Observe: sources and events. Remember: the store and Knowledge. Verify: deterministic foundations, contracts and guarantees. Explain: economical narration. Organise: orchestrators. Execute: specialised agents. Arbitrate: the pilot. Deterministic work is done by ordinary code; a model is used only where reasoning, interpretation or synthesis helps. Decisions: [provider independence](decisions/provider-independence.md), [event waits](decisions/event-waits.md), [proportional compute and execution visibility](decisions/proportional-compute.md).

> Anvil should scale my capacity to act without scaling the number of things I have to keep in mind.

**Usage milestones** (distinct from the MVP rehearsals R1–R6):
- **U1.** I prefer opening Anvil to understand a PR.
- **U2.** I can close my terminals without losing the thread of my work.
- **U3.** Anvil is the first work application I open in the morning.
- **U4.** I steer several projects by intent without supervising their technical breakdown.

**Later, post-MVP, not an extension of it:** morning briefing; changes since my last visit; calendar and availability; GitHub, Jira, Linear and other sources in one place; deployments and incidents; a proposed daily priority; orchestrator mandates prepared per project; summaries of finished or blocked sessions; ranked notifications; a focus mode that batches interruptions; continuous memory of decisions.

## Positioning

**Make the human decision scale.**

With agentic AI, the human becomes the bottleneck: steering a swarm of agents, understanding the code they produce, and owning it. openarbitre and C-TDD exist so that this human capacity does not cap what agents can deliver.

The goal is to **keep human mastery of the project**, even when it no longer sits in the raw code: mastery at a higher level of abstraction, but mastery still. If the agents stop tomorrow, the human still knows the system, what it handles and above all why: every decision keeps its where, when, why and who, reachable from the element it shaped.

## Preprint (planned)

Target: an arXiv preprint bundling
- measurements over a few weeks: code built with C-TDD + openarbitre vs "vibe-coded" code with little review;
- the C-TDD methodology;
- the Spec-NL (`.law`) / Spec-DSL (`.spec`) compiler;
- this open-source repository.

Constraints to respect, decided before any measurement starts:
- **n = 1.** Framed as an instrumented case study, not a causal claim.
- **ABAB protocol.** Comparable stories, randomly assigned to each method over the same period, to cancel the learning effect.
- **Ownership defined up front.** Candidate measures: time to a first correct change on code not written by the subject; a comprehension quiz per story, written in advance; defects and rework in the two weeks after merge.
- **Cost measured too.** Total human time per story and number of decisions; better ownership at triple the time is not scaling.
- **Data source.** openarbitre already logs every decision with its timestamp and presence window.

Next step: design the experiment at the end of sprint v4.1; start measuring the following sprint.

## Genesis (to write)

The project's origin story is part of the paper and of the README: how the idea emerged, the C-TDD whitepaper (v5.0), the Spec-NL discussions, and the turns the plan took (`.ctdd/cadre/`). To be reconstructed from the history and written here.
