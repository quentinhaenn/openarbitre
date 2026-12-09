# ST-138: agents, escalation, quota mode and launch wiring

Chantier 4, epic E4.3. Audit 4.2, Design D points 2 and 3. Needs ST-137.

## Need
Choose the model at launch from the router, count a failed round as an escalation, and let the quota gauges throttle background work, so cheap models carry the closed work and the pilot keeps the last 10 percent.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| quota gauges (5h/7d, `limits.rs`) not used | confirmed; the file is `crates/agents/src/limit.rs`, not `limits.rs` | `limit.rs:46-68` parses both windows; `:82-110` `gauge`, `high_usage` feed an alert only; `launch_of` (`agents_session.rs:790-815`) never reads them |
| escalation after 1-2 haiku failures | confirmed missing | a failed round is `phase.round` (`machine.rs` `next_launch`) but nothing maps it to a model |
| three settings tiers | confirmed missing | `agents/settings/pilot` holds `critical_targets` only (`settings.rs:8-10`) |

## Rules
**RG-138-1 Mode.** `mode(pct_5h, pct_7d) -> Normal|Economy|Reserve` from the larger percentage: below 75 `Normal`; 75 up to but not including 90 `Economy`; 90 and above `Reserve`. No reading, a reset window or an old reading counts as 0.

**RG-138-2 Economy.** Background launches (`setup`, `inbox-triager`, `inbox.triage`) are deferred with `quota_economy`; a Tier 2 `codeur` with a skeleton and a non-`Full` zone is lowered to Tier 1 whatever its file count or fan-in.

**RG-138-3 Reserve.** Every launch not started by a pilot gesture is refused `quota_reserved`; a pilot launch (validate, resume, back-to-code, `agents.session.launch` as pilot) passes. A Tier 3 never lowers in any mode.

**RG-138-4 Failures are rounds.** `failures` for the router is the work item's current phase `round` (0 on the first launch, 1 after one send-back).

**RG-138-5 Launch uses the router.** `launch_of` calls `route` (ST-137): a declared role is a pin; no declaration means the router; `ModelSource::Router` is stored on the session; the session's `model` gap alert (`role::gap`) works as before.

**RG-138-6 Tiers are settings.** `agents.settings.tier` (pilot only) sets `(model, effort)` for 1, 2 or 3, validated with `validate_model` and `validate_effort`; the record is `agents/settings/pilot` fields `tier1..tier3`.

## Acceptance criteria
AC-1 a first launch of a skeleton-backed `codeur` on a `Gen` file with `fan_in` 0 starts `haiku` effort `low`; AC-2 the same item sent back once starts `sonnet`/`medium`; AC-3 at 92 percent a background launch is refused and a pilot validation still launches.

## Out of scope
UI for the tiers (chantier 6); a failure count smarter than `round` (test-run history).

## Dependencies
ST-137. Chantier 2 for `fan_in` (optional; `None` keeps Tier 2). Chantier 1 for the dispatcher entry of the new action (it is an ordinary action).
