# Positioning and research track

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
