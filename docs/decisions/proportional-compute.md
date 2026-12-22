# Decision: compute proportional to the need; execution made visible

- Date: 2026-12-21 · Decided by Quentin (note "Anvil — attention, ML et avancement") · Vision: [docs/positioning.md](../positioning.md).

## Proportional compute (doctrine)

Use the simplest means that meets the need in quality, cost and latency. Four levels, options rather than a ladder to climb:

| Level | Examples in Anvil |
|---|---|
| Rules, graphs, optimisation | dependencies, events, deadlines, authority checks, critical path, constrained planning |
| Statistics and classical ML | document classification, duration and token estimates, ranking, anomalies, similarity |
| Small language model | summary, translation, explaining computed results in the pilot's language |
| Advanced model | investigation, complex arbitration, critique of an interpretation or an architecture |

A ranking may propose what to look at first and explain the cost of postponing; authority constraints, critical alerts and hard deadlines stay first. A predicted preference is never a permission to launch, merge, spend or transmit. A narrator explaining a computed result gets the result, its scope, date, uncertainty, comparables and the contributions the method really exposes; it never invents a cause, and a deterministic fallback wording exists.

## Execution visibility (folded into C.2, C.5, S-A2..S-A4)

Work shows one row per work item, expandable per session, agents grouped under their orchestrator: goal, current step, what is known to remain, latest progress since the pilot's last visit, the cause of a wait and who can lift it, a direct link to the action, PR, terminal or proof, and whether an automatic resume is planned and on what condition (or that it is not guaranteed). Needs you shows only the interventions that fall to the pilot; a normal wait stays in Work; a session ended without a usable result is distinct from a verified delivery.

Three sources, kept apart: **observed** (process, launcher, tests, git, forge; last observation and last significant progress shown separately), **declared** (existing task changes and notes; no periodic report from agents), **synthesized** (later, by the narrator; the data stays reachable if the synthesis fails). "8 of 10" counts tasks, not time; without a reliable denominator, show the last milestone; an unobservable external session shows its limit and its last signal; a story's progress is never attributed to each of its agents. No model call refreshes these views. Start from `agents.progress.list`, `agents.session.list`, the `state.json` milestones and their S-A4 migration, `progress.ts`, `Sessions.tsx` and the existing long polling; no second tracking system.

Reception: after two hours away, the pilot identifies within a minute what moved, what waits normally, what failed and what needs him, tried on sessions waiting for a merge, testing, asking a permission and with a stale observation; and the number of times he still asks for a status during a real day is counted.

## Post-MVP tracks (no workstream, dependency, paid call, contract or data-policy change authorised by this note)

- **Forecast.** Keep `crates/agents/src/forecast.rs` and `crates/cli/src/wiring/anvil_forecast.rs` as the measured baseline. Today first-started to last-done measures elapsed time, so a night of human wait weighs on code effort. Answer separately: delivery date (dependencies and waits included), agent work and compute left, pilot attention minutes and when, tokens or cost if measurable. Separate elapsed time from cumulated parallel effort; a missing measure is not zero; keep counters rather than raw prompts. Compare flat rate, median, simple regression, then quantile regression and trees, evaluated forward on later work items (absolute error, interval coverage and width, missed overruns); keep the simple baseline unless the gain pays; show a range, the number of comparables and freshness; abstain without data.
- **Classical ML.** Tickets and documents: current rules against TF-IDF with logistic regression; structured data: random forest or gradient boosting if volume allows; similar work items: text similarity and shared attributes; long sessions: historical quantiles of comparable activities first. Learning separates the pilot's explicit corrections from ambiguous behaviour; never the protected evaluation corpus.
- **Radius-constrained partitioning** (Quentin Haenn, *Partitionnement sous contrainte de similarité*, 2025, NNT 2025ESMA0015; RadiusClustering for an isolated prototype). First trial: the return briefing, on a closed batch of events since the last visit, with authorization requests, integrity alerts and critical interventions kept apart and access scopes respected, compared with simple grouping by project, PR and attempt. Representatives are real events with every observation within radius τ of its representative, no triangle inequality assumed; fixed radius (minimum dominating set, approximate solutions checked for coverage and effective radius) or fixed reading budget (number of representatives versus radius frontier). Groups stay frozen during a reading (a radius change may split them, theorem 4.8); read status and actions stay on source events; a small model may name a group but never generalise from its representative. Later uses: fragment grouping in Decision Diff (multiple attachments, unexplained residue kept), diverse memory examples, task batches sharing context (the scheduler still enforces dependencies, file conflicts, quotas, parallelism). Adopted only if, over the same work periods, it reduces resumption effort without missing important interventions.
