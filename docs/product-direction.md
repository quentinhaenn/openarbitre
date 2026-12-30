# Anvil · Product direction and pilot mandate

**Adopted by the pilot · 21 December 2026** · the directing document of Anvil

Reviewed against `main` at `07032fd3` (unchanged at adoption). The standing delegation in §6 is confirmed by the pilot. The document grants no permission beyond the pilot decisions it records; it replaces neither the signed [contracts](contract/) nor the repository protections. Every orchestration session reads it first.

> I don't want to manage AI agents. I want to own my software.
>
> Anvil remembers where I was, tells me what changed, and prepares what needs me.

**The test for every investment is whether the pilot can delegate more work while keeping fewer things in mind.** If the agents disappeared tomorrow, the owner should still be able to explain what the software does, why a decision was made, what was checked, and where to challenge it.

**How Anvil earns the pilot’s attention.** Compute what you can. Learn what repeats. Generate what requires language. Reason when necessary. In [§5](#5-classical-ml-optimisation-and-explanation), a forecast, an attention budget and a daily briefing illustrate how these choices work together.

**The next useful delivery is [visible agent progress](#2-visible-agent-progress).** Put Review, Work and Needs you through a real day. Connect recovery, blockers and durable work state to the gaps that day exposes. Keep narration experimental. The pilot should get this benefit even with every model quota exhausted.

## 1. What the pilot should experience

Imagine coming back after two hours. One agent is running tests. A second says it is waiting for a merge. A third needs permission. A fourth has stopped reporting. Within a minute the pilot should know what changed, which request needs a decision, and what can safely wait.

Needs you leads with the permission request and its consequence. Work shows the four sessions under their projects and orchestrators. The merge wait says who reported it and whether Anvil has verified it. The silent session shows its last reliable observation. Review opens the decision at the relevant revision, with the strongest contrary evidence in reach. The pilot can investigate one issue and return to the same place.

This journey puts the [four promises](positioning.md) into practice.

| Promise | Product behaviour | What would break the promise |
|---|---|---|
| I can leave | Agents continue within their mandate and record useful transitions. | A model has to stay awake to watch a PR. |
| I can come back | Show changes since my last visit, the last result and the next known step. | I have to ask every orchestrator for a recap. |
| I can focus | Group routine updates. Surface the decisions only I can make, with urgency and consequences. | Every completed task interrupts me. |
| I stay the owner | Connect intent, changed behaviour, evidence, uncertainty and the person who decided. | A persuasive summary becomes the only way to understand a change. |

### How the interface earns trust

G3 is the shared design system. Carry its typography, materials, spacing, controls, interaction states and motion into each screen as it ships. Review sets the quality bar alongside Tern, Linear, Zed and Conductor. Work needs density, Needs you needs focus, and Review needs room for evidence. Extract shared components during delivery.

Start with a sentence the owner can understand, then the consequence and choice, then technical detail, then the original source. Preserve navigation, selection and reading position. A deeper explanation unlocks no authority.

- **Work** answers “Where are we?” across all projects, down to a single agent’s latest result.
- **Needs you** explains what requires the pilot, why it matters now and what happens if it waits. Routine progress stays in Work.
- **Review** distinguishes observed behaviour, declared purpose, interpretation and unknowns. Keep contradictions and unexplained changes visible. Zero decisions with residual changes still means work to review. After a new push, a moved comment or line anchor alone cannot carry approval forward. Nothing is accepted without evidence that can be consulted and was actually consulted, and a change of the analyser never silently lifts a human decision: a rejection stays active until the pilot decides (pilot, 22 December 2026).
- **Laws and Knowledge** show what was checked, against which revision, and what is missing or stale. A Git commit date cannot stand in for the date of a human decision. An empty guarantees list gives no assurance.

## 2. Visible agent progress

**I should be able to see where the work stands without asking the orchestrator.** This is a primary use of Anvil throughout the day, including while agents are working. A glance should answer three questions. What moved since I last looked? What is each agent doing now? Can I leave it alone?

### From the whole project to one session

**Work → Agents** gives a project overview. Count work items by state separately from running sessions. Group agents under their orchestrator. Keep unattached sessions visible. Mark changes since the last visit without moving the row being read. One blocked child should be visible even when its siblings are making progress.

**Expand a work item** to see its goal, current phase, completed and remaining tasks, latest result and next known step. Show the start time and elapsed time. Each session has its own role, tool or model when known, activity and last signal. Show duration and cost estimates only when supported, with their uncertainty. A task count belongs to its work item. Never copy it onto every agent or turn it into a percentage of time spent.

**Open a session** for a chronological account of meaningful changes. Link to the exact test result, diff, PR, proof, terminal or conversation when available. Returning from a detail view preserves the project, expanded rows, selection and reading position.

### A glance at 15:02

Illustrative target for one work item with two agents. These events and numbers are examples.

> **Review · Show both sides of a renamed file**<br>
> 8 of 10 tasks complete · Started 14:32 · 30 min elapsed<br>
> Remaining · regression check and independent review<br>
> **Implementation agent** · Running the regression suite · Process observed 8 s ago<br>
> **Reviewer** · Waiting for a passing run · No action required from you<br>
> **Last progress** · The previously failing test passed at 14:57. Full suite still running.<br>
> **Next** · Reviewer will inspect the change if the suite passes. Automatic handoff unconfirmed.

The implementation agent’s activity log explains how the work got here.

| Time | What changed | Basis and link |
|---|---|---|
| 14:32 | Session started for this attempt | Observed · launcher record |
| 14:36 | Agent identified the old path lookup as the suspected cause | Declared · task note |
| 14:41 | New regression test failed on the original code | Observed · failing run |
| 14:52 | File lookup changed | Observed · diff |
| 14:57 | Targeted test passed | Observed · test result |
| 14:58 | Full suite started | Observed · running command |

A fresh process signal at 15:02 must not change the last progress time of 14:57. If the suite result cannot be observed, keep the last known event and say when visibility was lost. A session ending without a usable result is distinct from verified delivery.

### Where progress comes from

1. **Observed by Anvil.** Reuse launcher, process, test runner, Git and forge events where available. Record meaningful transitions such as a build starting, a test failing, a commit landing or a PR merging. Show the source and observation time. Coalesce repetitive output.
2. **Declared by the agent.** Reuse task changes and short notes at useful boundaries. An agent can identify the current task, next step or reason for a wait. No periodic status essays. A declared merge wait remains unverified until the forge confirms it.
3. **Summarised on demand or after a meaningful change.** A small model may later explain the sequence in the pilot’s language. The underlying timeline remains usable without it. Refreshing progress consumes no model tokens.

For every wait, show the condition, how long it has lasted, who can lift it and whether a verified automatic resume is scheduled. A silent process might be compiling. A stale signal calls for an observation check, not an automatic relaunch. Surface a failure in Needs you when the pilot can act on it. Link directly to that action and show which work it would unblock.

### Delivery and acceptance

**Available at the reviewed revision.** [Work rows](../crates/web/ui/src/work.ts) and [their shared source](../crates/web/ui/src/workSource.tsx) combine `agents.session.list` with `agents.progress.list`, declared milestones and a last-visit marker. [Sessions](../crates/web/ui/src/screens/Sessions.tsx) shows the initial grouped view. The current name-based association and latest task note cannot establish a full per-session history.

**Next, within centralisation.** Use S-A2 for session and attempt identity across recovery, S-A3 for causes of blocking, S-A4 for durable task state, C.5 for Work and C.2 for Needs you. Reuse existing refresh mechanisms. Keep ambiguous progress at work-item level. A resumed attempt must not inherit a previous attempt’s success. Show missing telemetry honestly while adding sources incrementally. Avoid a second tracking system.

**Coverage at adoption (21 December).** What #561 delivers, what the current centralisation plans cover, and what no plan covers yet.

| Experience above | State |
|---|---|
| Work items by band (needs you, failed or unobservable, working, waiting normally, closed), agents under their orchestrator, unattached sessions, task count per work item, latest declared progress marked since the last visit, cause of a wait, who can lift it, resume stated or "not guaranteed", Needs you limited to the pilot's interventions | Delivered (#561), fixtures and real data |
| Observation time and last activity shown apart | Delivered; the observation time is the page's, not the store's read (review finding 3). Covered by S-A2 PR 2 (`observation{available, since}`) |
| Session ↔ attempt identity; a resumed attempt does not inherit success | S-A2 (#563 PR 1, PR 2 adds `session.list` attempt fields), then the C.5 wiring task |
| Merge wait checked against the forge | S-A2 PR 2 (`pr`, `merged_outside`, forge states open, closed, merged); a verified automatic resume needs [event waits](decisions/event-waits.md), after centralisation |
| Wait duration and a distinct "waiting" state | S-A3 (blocking view) |
| Start time, elapsed time, effort apart from elapsed, human waits marked | Task `started` exists; the UI does not read it yet. S-A4 (durable work state) and the C.5 wiring task |
| Navigation, expanded rows, selection and reading position kept on return | C.5 plan; checked at reception |
| A session's chronological account of observed events (test runs, diffs, commits, forge) with direct links | **Not planned.** No per-session event record exists beyond the launcher record. Prioritise it from the gaps the real day records below, not before |
| Duration and cost estimates with uncertainty | Post-MVP (§5) |

**U2 acceptance.** Start with the four labelled fixture cases, then repeat on real sessions with narration disabled. After two hours away, allow one minute to answer the following without opening terminals or prompting an agent.

| Situation | What the pilot must be able to tell |
|---|---|
| Waiting for a merge | Which PR, whether the forge was checked and whether work will resume by itself |
| Running tests | Last completed result, what is still running and when it was last observed |
| Waiting for permission | Exact request, affected work and where to decide |
| Stale observation | Last reliable milestone, what is unknown and how to investigate |

During a real workday, count unsolicited interruptions and the pilot’s “where are we?” requests. When a request is still necessary, record which fact or link was missing. Use those gaps to prioritise the next change.

**Reference case (22 December 2026).** The local narration results were ready for an hour before the pilot knew; he had asked for them. A finished task whose result waits for the pilot without his knowledge is a product failure. Work and Needs you must announce a delivery the pilot asked for as soon as it is usable, apart from progress, with the result, where it is and any decision expected.

## 3. What to deliver, in order of user value

The [usage milestones](positioning.md) describe behaviour to observe. The [S1–S5 scenarios](../.ctdd/cadre/mvp/scenarios/README.md) and R0–R6 rehearsals test integration. A merged PR or passing fixture alone establishes neither adoption nor mastery.

| Milestone | Evidence of success | Position on 21 December |
|---|---|---|
| U1 · Understand | I prefer Anvil for a real PR and can explain a decision, cite its evidence and name an uncertainty. | #551 and #555 connect real reports and excerpts to G3. The review reads and stores a derived comparison. It sends no verdict. Test preference on real work. |
| U2 · Resume | I can close my terminals, return after two hours and recover the thread in one minute. Count the times I still ask for status. | #561 brings initial Work and Needs you views. Session association still relies on the work item name. A declared merge wait is not forge confirmation. |
| U3 · Prepare | I open Anvil first in the morning and can choose a feasible day. | Later. Combine changes, calendar, tickets, deployments, incidents and focused work periods. |
| U4 · Delegate by intent | I steer several projects by goals, constraints, budgets and exceptions. | Later. Prepare mandates per project, keep a portable decision history and escalate meaningful conflicts. |

**Current work.** Exercise U1 and U2 now. Keep the existing order for shared implementation files, S-A2 recovery → S-A3 blockers → S-A4 durable work state. Tie the views to reliable session and attempt identity as the contracts allow. Preserve the restore drill. Keep economical narration separate from B.2 interpretation and B.3 review authority. A failed narration trial must not delay the return-to-work journey.

**MVP boundary.** The [21 December scope decision](../.ctdd/cadre/mvp/scope-reduction-2026-12-21.md) amends the earlier plan.

| Area | Retained | Deferred |
|---|---|---|
| Laws, ST-205 / ST-213 | Read proposed worktree text, inspect evidence and diagnostics, run read-only `law.check`. | Full editing, draft lifecycle, conflict resolution and `law.save`. |
| S-A5 | Finish the #510 minimum in §4 of the scope decision, including status v2, rigor drift, exact diagnostics, instrumented REF-01, documentation and review. | PR 2, including bound checks, law fingerprints at plan validation and the test lock. Further formal-engine work waits for the PDD Kit audit. |
| Knowledge | ST-204 T-1 Markdown reading, already delivered. | T-2 through T-7 and further enrichment. |

[S1](../.ctdd/cadre/mvp/scenarios/S1-expiry-grace.md) now ends with reloading and checking the proposed text. The pilot does not save it in Anvil. V2, V3, V13, V14 and the save-on-changed-base test are deferred, as are V4, V5, V11 and AC5. Do not claim protection against a law changing after plan validation. The estimate removes **33.25 planned sessions** across Laws and Knowledge, including 22.25 for Laws and 11 for Knowledge. Laws retains 38.75 plus one reserve. These are estimates, not measured savings.

## 4. How Anvil does the work

Sources observe. The store and Knowledge remember. Deterministic code verifies. A narrator explains. Orchestrators organise. Specialised agents execute. The pilot arbitrates.

### Wait once, resume deliberately

For a dependency such as “resume after this PR merges”, persist the condition with the work item, attempt and revision. Check it immediately. Share observation across consumers, survive restarts, support cancellation and expiry, then recheck the forge, current mandate, budget and authority before resuming once. Record why. Closing without merging does not satisfy the wait. Ambiguity pauses automatic resumption.

Start with bounded, adaptive GitHub polling only for outstanding waits. Keep forge vocabulary behind adapters for GitLab and others. Reuse client long polling. Webhooks with reconciliation and SSE can follow if needed. No public endpoint on the pilot's Mac is required. This is the [target behaviour](decisions/event-waits.md), beyond the declared waits visible today.

### Choose the least costly method that works

The [proportional compute decision](decisions/proportional-compute.md) gives four options. An operation can finish at any one of them. A session refresh, for example, needs only the first.

| Method | Question it answers | Example result |
|---|---|---|
| Rules, graphs and optimisation | What is true, required or feasible? | Which work a signature would unblock |
| Statistics and classical machine learning | What tends to happen in comparable cases? | Expected review effort and its uncertainty |
| Small language model | How can the pilot understand the evidence quickly? | A short French account with links to the facts |
| Advanced model | What needs investigation or competing interpretations? | Two readings of an ambiguous requirement and a case that distinguishes them |

Monitoring, safety checks, essential alerts and access to the underlying facts survive the loss of every model. Under memory pressure, defer optional narration before it interferes with active work. A resource decision can use measured pressure, running builds and model residency without asking a language model.

### Keep providers replaceable

Separate text generation from sessions with tools. Assign providers and accounts per use, with explicit data scope, capabilities, availability, billing mode, budget and provenance. Official subscriptions, metered APIs and local inference have different permissions. Never switch provider, account, billing mode or data scope silently. Unknown usage stays unknown. Validate [provider independence](decisions/provider-independence.md) through concrete adapters before expanding the platform.

**Narration remains an experiment.** Code supplies counts, coverage, residuals, statuses and evidence identifiers. The narrator can explain them in French, label interpretations and cite sources. It cannot change facts, infer declared intent or write to projects. Invalidate cached prose when relevant inputs change. Fall back to the facts.

- [Haiku trial #559](experiments/narration-2026-12-21.md) passed 59 format checks yet human review found unsupported statements. The prototype used separate scripts. The [ST-207 adapter](contract/ST-207.md) fixes the prompt, schema and model for interpretation. Narration needs a separate configuration before it can share that implementation. The inherited environment was a one-off deviation. Resolve isolated authentication before another remote trial. Separate CLI estimates, subscription usage and equivalent API cost.
- [Local trial #562](https://github.com/quentinhaenn/openarbitre/pull/562) is a draft. The 8B run stopped under critical memory pressure before producing text. The pilot reported roughly 25–30 concurrent sessions. Treat this as exceptional load. It says nothing about narrative quality or ordinary use.
- [Local trial #562](experiments/narration-local-2026-12-21.md): keep the deterministic rendering alone until B.2; local narration stays experimental. Lesson: correct provenance of a sentence does not guarantee its semantic fidelity; logical consequences, negations, conditions and business exceptions must not depend solely on a generative rephrasing.
- **Pilot follow-up, applied in #562.** The 4B ran the compact and the enriched variants under everyday load (11 of 12 generations; one stopped by the memory guard during a concurrent test run); a lightened-machine series of the 4B and the 8B follows. Compare 4B and 8B under comparable daily load. Prioritise compact facts and compact facts with context. Use the raw report only where it fits. Record skipped inputs, cold and warm latency, memory pressure, swap, interference, fidelity and readability. Keep inference local, one generation at a time, without silent truncation. Defer non-urgent work under pressure. Never close the pilot’s applications or fall back remotely. This record grants no further download or transmission rights.

## 5. Classical ML, optimisation and explanation

**Product direction.** Anvil should learn which work tends to need attention, how much effort remains and which events belong together. The owner should be able to inspect and correct the answer even with narration disabled. The methods below are post-MVP experiments. Existing triage and forecasting provide the baselines. This section authorises no new telemetry, training, dependency or data transfer.

### What changes in a working day

Consider a hypothetical morning. The pilot has 45 minutes before a meeting. Two reviews and a request for permission are waiting.

1. The dependency graph establishes that answering the permission request would unblock two work items. It does not decide which answer is right.
2. A forecast estimates the pilot's active reading time for each review from earlier comparable reviews. One estimate lacks enough history and stays unknown.
3. The scheduler proposes a feasible order using the calendar, hard deadlines, dependencies and available people. It leaves the uncertain review uncommitted.
4. Needs you offers a short explanation in the pilot's language. “Two work items are waiting for your permission. The first review usually fits this slot. I have too little history to estimate the second.” Each sentence opens its supporting record or estimate.
5. The pilot can change the order, request an investigation or reject the recommendation. None of those gestures implicitly grants the pending permission.

### What to predict, what to optimise

| User question | First comparison | When to try more |
|---|---|---|
| Where does this ticket or document belong? | Project references and rules vs TF-IDF with logistic regression | Examine confusion between projects and abstain on ambiguous assignments. Classification never changes access scope. |
| Which review needs me first? | [Current PR triage](../crates/prs/src/triage.rs), deadlines and blocked dependants | Compare a learned ranking on explicit reorderings. Track urgent requests missed or surfaced late, including those below the fold. |
| Is this session taking unusually long? | Historical duration quantiles by activity and comparable work | Try anomaly detection if simple thresholds interrupt too often. A long build is evidence of elapsed time, not proof of a stalled agent. |
| What will this cost? | Size-based estimates and medians vs simple regression | Try quantile regression for ranges, then random forests or gradient boosting for nonlinear effects if enough cases exist. |
| What can run together? | Schedule ready tasks subject to dependencies, shared files, available memory, quotas and deadlines | Compare fewer context switches, less contention and shorter completion time. Keep a proposed schedule separate from launch authority. |

**Separate delivery, effort, attention and cost.** Work should answer when delivery is likely, how much agent effort remains, how much pilot attention will be needed and when, and how many tokens or currency units may be spent. Two concurrent one-hour runs can use two hours of agent effort in one elapsed hour. An overnight wait for a signature changes the delivery date without teaching the estimator that writing code took all night.

The [current estimator](../crates/agents/src/forecast.rs) uses a planned duration until three completed stories share a zone and size. It then uses their median, capped at 450 minutes, and scales remaining time by the open share of steps. The [measurement code](../crates/cli/src/wiring/anvil_forecast.rs) spans the first task start to the last completion. Keep this baseline visible when comparing alternatives. Separate active work, tests and builds, review, retries, human waits and dependency waits where the records allow. Unknown intervals stay unclassified. Preserve the difference between observed subscription usage, a provider estimate and actual billing.

### Explain a prediction without inventing a cause

Give the narrator a structured result with the time it was computed, target, units, scope, estimate, interval if available, sample size, comparable records and only the contributions the method actually exposes. Pair the explanation with **Why this estimate?** and a deterministic fallback. For example, a median can support “the median review took 20 minutes”. It cannot support “the author saved 20 minutes by adding tests”.

Use already recorded task transitions, test results, review outcomes, model versions and available usage counters. Prefer scoped aggregates over raw conversations. A pilot explicitly splitting a group, correcting an estimate or changing a proposed order is a candidate learning signal. A dismissal, pause or delayed response is ambiguous. Preserve provenance, allow correction and keep protected evaluation cases out of learning. Never learn away an authority boundary.

### A research question from the pilot’s thesis

**How few real events can represent what happened while I was away, with a bound on how unlike its representative any event may be?** Start with a fixed set of events from one absence. Separate permission requests, integrity alerts and critical interventions first. Only compare events within permitted data scopes. Keep every event reachable.

Quentin Haenn’s [*Partitionnement sous contrainte de similarité*](https://theses.hal.science/tel-05465598v1) studies this problem for dissimilarities that need not satisfy the triangle inequality, motivated by electricity consumption series. For Anvil, candidate inputs include shared objects, time separation, event types and dependencies. Document a symmetric dissimilarity. Missing information gives no positive evidence of similarity. Keep directional causality separately.

- **Fixed radius.** Connect events whose dissimilarity is at most τ. A minimum dominating set gives the fewest representatives for this radius. Assign each event to its nearest representative. With an approximate solver, verify domination and the effective radius directly. The number of groups may exceed the optimum. See [RadiusClustering](https://github.com/scikit-learn-contrib/radius_clustering) and thesis §3.1.
- **Fixed reading budget.** Use the trade-off studied by Curgraph (§3.2) to ask how large a radius the available number of representatives would require. If the result would mix unrelated subjects, offer more groups or another page. Critical requests remain visible regardless of the budget.
- **Stable reading.** In theorem 4.8, C and D share a group at radius 1 and separate at radius 3. Increasing the radius does not guarantee nested groups. Freeze the current grouping during reading. Expanding a group reveals its original members. Recomputing makes a fresh view. Read state, decisions and actions stay attached to source events.

A representative is an actual event. It may be neither the most urgent nor a sufficient account of the group. Show exceptions and member counts. A small model can name the group after inspecting its members. Proximity to a common representative establishes neither pairwise similarity nor a common cause.

If this helps the briefing, test three other uses independently. In Decision Diff, propose fragment groups while allowing multiple links and unexplained residue. A central caller can join unrelated decisions, and mathematical coverage never proves intent. In Knowledge, select diverse historical examples within a context budget and measure useful examples lost. In orchestration, suggest batches that share context while leaving hard constraints to the scheduler.

### How an experiment earns adoption

Replay the same periods against a raw feed, simple grouping by project, PR and attempt, and radius-constrained grouping. Measure time to regain context, critical items missed, corrections, group churn, computation and tokens. Add prose in a separate comparison so its benefit can be distinguished from grouping. A shorter briefing that hides a critical intervention fails.

Evaluate forecasts on later work using only facts available at prediction time. Compare absolute error, interval width and coverage, missed overruns and changes across model or workflow versions. Expose freshness and uncertainty. Keep the simpler method if an improvement does not repay its operating cost, and abstain when evidence is thin.

## 6. How the orchestrator works with the pilot

**Existing authority.** The [execution protocol, §2](../.ctdd/cadre/mvp/execution.md#2-autonomy-protocol) grants implementation authority only for validated units. The [handoff log](../.ctdd/cadre/mvp/README.md) records the pilot's four-hour autonomy window for Review and the subsequent delivery mandate. That window is evidence of how the pilot wants to work. It does not extend an expired approval. On 21 December 2026 the pilot confirmed the standing instruction below. Its scope: work already authorised (validated plans, signed contracts, explicit pilot decisions), inside the standing limits that follow; it grants no new unit, spend, transfer or install.

**Standing instruction for already authorised work** (confirmed by the pilot, 21 December 2026)

> Take responsibility for delivery within the agreed objective, budget and boundaries. Settle reversible technical and interaction choices yourself. Keep one accountable owner per workstream and group related tasks. Reuse accepted specifications. Reopen a decision only when new evidence changes it.
>
> Keep progress visible in Anvil. Spare me routine status messages, but notify me at once when a result I asked for becomes usable, even while other work continues: the essential result, where it is and any decision expected, in one to three lines. A progress report is optional; a delivery notice is not. Verify in proportion to the blast radius and never twice on the same tree: this Mac is my workstation, not anyone's private CI runner. Continue independent work when one unit stops. Bring non-urgent decisions together at reception. For a real stop, describe the decision, the evidence, your recommendation, its cost and what it unblocks.
>
> At reception, show me what I can use, how to try it, what remains uncertain and what requires my authority. Keep the PR, test and review evidence available without making me reconstruct the work.

**Autonomy epic, ST-251 to ST-255** (pilot, 30 December 2026). The pilot delegated the technical steering of these stories: arbitration, intermediate validations, reviews, opening and merging their pull requests, full zones included where the scope needs them, with the existing security invariants. A delegated validation is always named as such. He is asked only for a critical or high security flaw, a substantial change of the authority model, an unauthorised spend or data transfer, an irreversible act out of scope, a product contradiction, or a real dead end. The target is one substantial validation before the autonomous work and one reception after it. ST-252 brings the same shape into the product, one work item at a time: [`delegated-decisions.md`](decisions/delegated-decisions.md).

**Standing limits.** Preserve tests first, independent phase 8 review, the protected branch, named approvals, and [repository rules](../AGENTS.md). Use [CONTRIBUTING](../CONTRIBUTING.md) and the [signed contracts](contract/) for exact requirements. Escalate only the affected unit when a mandatory stop applies.

- Full zones or changes to the merge gate, authorization, presence or contract text.
- A new dependency or vendored asset, scope change, contract amendment or changed scenario outcome.
- A guard refusing a push, failed checks after two correction rounds, a unit exceeding twice its estimate, or a dependency moving the critical path.
- Any action outside the mandate, including unapproved data transfer, spend, installation, destructive action or live exercise. Preserve pilot-only actions and the pilot's CI label.

A session exit is not proof of completion. Reconcile work against Git, PRs, checks and stored progress. Preserve relevant traces for retrospective cost analysis without adding routine reporting. Follow the [signed local deployment procedure](../README.md#the-local-interface) on macOS, including signature checks before UI installation.

## 7. How we decide what earns its place

Use Anvil on real work now. Start the scored comparison only after the integrated exit, amended R6 and a frozen protocol. Compare with the pilot's actual **orchestre** setup, including its normal delegation and context. Keep rehearsal data separate, protect held-out cases, pin the assistance build, balance budgets and use independent blind review. Measure active time, interruptions, waiting, comprehension, defects caught and rework. A single-pilot study can inform this product without establishing a universal accessibility claim.

**Proportionate experiments** (pilot, 22 December 2026). Start with the cheapest experiment that answers the question: one pass over each relevant case. Repetitions, cold and warm runs, several load regimes, stabilisation windows and extra statistics are justified only when the first result leaves an ambiguity that could change the decision. Stop as soon as the decision has what it needs. Optimise elapsed time, machine resources, tokens and the pilot's attention together.

**Evidence before optimisation** (pilot, 22 December 2026). No optimisation of time, memory or storage may degrade the validity of evidence. Caches, shared build directories, pre-computation and cleanup are judged first on this. A build directory belongs to one worktree for its whole life. It is reassigned only after its artefacts are purged, or through a mechanism whose isolation has been demonstrated. A check that cannot be made is a refusal, never an apparent success.

Measure the maintenance cost of controls alongside what they detect and the consequences of a silent failure. Preserve evidence of corrections, elapsed time and review rounds from existing traces. A safeguard that has never fired may still protect an irreversible boundary.

## 8. How to keep this document useful

Use this page for product intent, priorities, boundaries and the working relationship. Keep rationale in [decision records](decisions/), exact interfaces in [contracts](contract/), dependency order in the [execution graph](../.ctdd/cadre/mvp/execution.md) and dated evidence in the [journal](../.ctdd/cadre/mvp/README.md). Update the relevant paragraph when a pilot decision changes direction. Keep routine merges and task status in their existing homes.

**Maintenance.** Any pilot decision that changes the vision, priorities, architecture doctrine, scope or the autonomy mandate updates the relevant paragraph here, in the same PR as its record. Technical signatures, delivery history and task states stay where they live.

**Reconciled at adoption (21 December 2026)**

1. S-A6 depended on S-A5 PR 2 only for the merge order of `agents_chantier.rs`. With S-A5 PR 2 frozen, S-A6 merges after S-A4 PR 2 and B.3; the critical path, R4 and R6 in the [execution graph](../.ctdd/cadre/mvp/execution.md) and the [rehearsal table](../.ctdd/cadre/mvp/README.md) now follow the [scope decision](../.ctdd/cadre/mvp/scope-reduction-2026-12-21.md). No gate is waived.
2. ST-206 PR 3b: the section's status says the rows beyond P-1, P-9 and P-12 are signed with the PR 3b merge review, and the pilot signed #551 at `cfc95cde`. Marking the comparison-record row and the evidence-check row signed in the [contract](contract/ST-206.md) is contract text (Full zone): it waits for the pilot's confirmation, in its own change.
3. The standing delegation in §6 is confirmed. When #562 lands, replace its draft reference with the measured outcome and keep ordinary and exceptional load apart.
