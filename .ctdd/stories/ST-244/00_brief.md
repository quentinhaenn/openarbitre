# ST-244 - The pilot's requests reach the right agent (S-A6)

Brief of the general orchestrator for the `planner` of work item `st-244`. The sheet it writes goes to the Anvil store (`agents.story.doc.submit`), not here.

## Need

In Review, I refuse a decision or ask for a correction. Today my answer stays on the page: no agent receives it, and I have to carry it by hand. I want it to reach the session that works on this change, or to wait where I can see it, and I want a refusal to stay shown until I lift it myself.

## Scope, already framed and approved

[`cycle/05-breakdown.md`](../../cadre/mvp/cycle/05-breakdown.md), "S-A6 Delivery of B's requests": scope, requirements (RA-Q1 to Q6, RA-B1 to B3, RA-T8, RA-W2, INV-A7), files, tasks, exit. Requirements: [`cycle/03-requirements.md`](../../cadre/mvp/cycle/03-requirements.md). **One PR with what remains of ST-223** (T-5 to T-11 of `.ctdd/stories/ST-223/04_plan.md`, already validated), whose records and actions it reads (pilot, 2026-12-23). Nothing is added to this scope: an idea goes under "Later" in the sheet.

## To check first, since the framing is of 2026-12-20

- What already exists and is reused: the push path and its uncertain delivery (ST-38b, ST-221), the blocking view (ST-217), awaited results (ST-224, #634), the pure rules of ST-223.
- What is identified by a name alone: since #618, #605 and #632, a session is tied to its work item and its project. Same rule here.
- Who may write: `docs/contract/ST-224.md` and `docs/decisions/unproven-caller.md`. No right gained by dropping an identity.
- **Pilot decisions that hold:** a refusal stays active until he decides; no acceptance without evidence that was consulted.

## Cycle and limits

Full cycle. The sheet stops at the pilot: contract rows are proposed, never signed by an agent. No model call, no automatic relaunch of a session beyond the caps that exist. No `anvil` command on the real store other than the actions of the role, and none on a copy of it.
