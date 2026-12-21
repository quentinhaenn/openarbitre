# Decision: event waits are native to Anvil

- Date: 2026-12-21 · Decided by Quentin · Vision: [docs/positioning.md](../positioning.md).

## Decision

Waiting for a deterministic event is Anvil's job, not an agent's. An agent or orchestrator declares a wait condition, hands back, and Anvil stores it, checks whether it already holds, watches once for every consumer, detects the change, re-reads the real state and the mandate, then resumes the work or asks the pilot. No model runs during the wait. First case: a work item waits for a pull request to merge.

**Guarantees.** A wait survives a server or machine restart; is tied to the work item, its attempt and the relevant revision; can be cancelled and expire; shows its cause and duration. Duplicate, late and out-of-order events are harmless; a resume never double-launches. Normal waiting, blocking and source unavailability are distinct states. No automatic resume when authority, mandate or budget no longer allow it, and none when the condition has become ambiguous. Every resume leaves a trace saying why. An external event is never, by itself, an authorization to run. Presence, replay, freshness and confinement guarantees still apply. A close without merge never satisfies a merge wait.

**Forge independence.** Internal event and wait contracts do not depend on GitHub; adapters map each forge's vocabulary: PR opened, merged, closed without merge, reopened; revision changed; checks running, passed, failed; source unavailable; state unknown.

**Delivery.** First version local: central polling through the forges' existing APIs, limited to the objects waited on, shared between consumers, adaptive to activity and provider limits, paused when nothing waits, respectful of quotas and outages. The pilot's Mac is not exposed to the Internet; webhooks may come later, always with periodic reconciliation. Client updates reuse the existing long polling before any SSE. Reuse first: the Forge port, `crates/sources/src/forge.rs` (Open, Closed, Merged), `anvil.source.refresh` and its reconciliation, PR snapshots and freshness, the merge checks in `agents_end.rs`, long polling, and S-A2 (recovery), S-A3 (blocking view) and S-A4 (work state in the store), which keep room for a persisted wait and resume through the same checks as a recovery.

**Interface.** Needs you and Work show what is working, what waits normally, what is really blocked, what needs the pilot, what will resume on its own and what resumed while the pilot was away. A normal wait never reads as an urgency or a failure.

Later event sources (CI, agents, Anvil itself, deployment, production, project tracking, calendar) belong to the product vision, not the MVP.
