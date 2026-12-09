# ST-137: agents, three-tier difficulty router (pure)

Chantier 4, epic E4.3 (router). Audit 4.2, Design D tiers. `fan_in` input comes from chantier 2 but is optional here.

## Need
`role -> (model, effort)` is a flat declaration (`role.rs:19-23`, `agents_session.rs:803-808`): a mechanical red-to-green task and an architecture pass on a `Full` zone get the same model. One pure function must choose from the task, not the role.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| static role to model mapping, blind to task | confirmed | `role::assigned` and `effort_of` read the declaration only; `agents_session.rs:803-808` |
| no escalation after failure | confirmed | no reference to `round` or a failure count in role or launch code (`machine.rs:message` carries the round as text only) |
| no quota awareness | confirmed | `limit.rs:82-110` `Gauge` and `high_usage(pct >= 80.0)` only raise an alert; `parse_usage` reads `five_hour` and `seven_day` (`limit.rs:46-68`) but no launch consults them (see ST-138) |
| `agentSettings.ts` static | confirmed | `crates/web/ui/src/agentSettings.ts:4-5` `ROLES`, `MODELS` lists, one row per role (UI is chantier 6) |
| audit tiers contradictory on `codeur` in zone Std | ambiguous | Design D puts `codeur` hors `Full` with at most 2 files and `callers_across_crates == 0` in Tier 1, and "`codeur`/`reviewer` en zone `Std`" in Tier 2; resolved by RG-137-2 below, flagged to the pilot |
| audit Tier 3 "opus + high" vs standing rule "Opus at effort medium" | conflict | memory `feedback_opus_effort_medium` and AGENTS.md "Agents and tokens"; default here is `opus/medium`, tiers are settings (ST-138) so the pilot can flip it |

## Rules
**RG-137-1 Pure.** `tier(&Task) -> Tier` has no store, clock or model; `Task { role, has_skeleton, zone, files, fan_in: Option<u32>, contradiction, failures }`, `zone: Full|Std|Gen`.

**RG-137-2 Base tier.**
- Tier 3: role `architecte` or `devil-advocate`; zone `Full`; `contradiction`; `fan_in >= 3` (`HIGH_FAN_IN`, one constant).
- Tier 1: role `inbox-triager` or `setup`; or role `codeur` with `has_skeleton`, zone not `Full`, `files <= 2`, `fan_in == Some(0)`.
- Tier 2: everything else, including `codeur` with `fan_in == None` (unknown never goes down).
Order: Tier 3 first, then Tier 1, then Tier 2.

**RG-137-3 Escalation.** Final tier = min(3, base + `failures`).

**RG-137-4 Declaration.** `choose(tier, tiers) -> Declaration` maps a tier to the settings' `(model, effort)`; defaults `One=(haiku,low)`, `Two=(sonnet,medium)`, `Three=(opus,medium)`; a pilot's per-role declaration (`agents.role.set`) is a pin: the router returns it unchanged and reports `source = Role`.

**INV-137-1 Monotone.** More failures never lowers the tier; a bigger `fan_in` never lowers it.

## Acceptance criteria
AC-1 the pure module and its tests; AC-2 no behaviour change at launch yet (wiring is ST-138).

## Dependencies
Chantier 2 supplies `fan_in` (`callers_across_crates`); until then callers pass `None`. Chantier 1: none.
