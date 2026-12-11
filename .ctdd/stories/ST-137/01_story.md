# ST-137: agents, three-tier difficulty router (pure)

Chantier 4, epic E4.3 (router). Audit 4.2, Design D tiers. Rewritten 2026-12-11 against `main` 326169d2 after the devil's advocate and the pilot decisions (`.ctdd/cadre/refonte-4-epics.md`, "E4.3: pilot decisions").

## Need
`role -> (model, effort)` is a flat declaration (`crates/agents/src/role.rs:19-23` `Declaration`, `:87-92` `assigned`, `:95-100` `effort_of`; `crates/cli/src/wiring/agents_session.rs:803-808` `launch_of`): a mechanical red-to-green task and a devil's-advocate pass on a `Full` zone get the same model. One pure function must choose from the task, not the role, and follow `AGENTS.md` "Model per role".

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| static role to model mapping, blind to task | confirmed | `role::assigned` and `effort_of` read the declaration only; `agents_session.rs:803-808` |
| no escalation after failure | confirmed | nothing maps a send-back to a model; `launch_gate` counts `reopened("code")` for its cap only (`agents_chantier.rs:1733-1743`) |
| audit tiers contradictory on `codeur` in zone `Std` | resolved | a `codeur` in `Std` or `Gen` with a sealed skeleton and no caller in another crate is Tier 1, whatever its file count (RG-137-2) |
| audit Tier 3 "opus + high" vs standing rule "Opus at effort medium" | resolved by the pilot 2026-12-11 | Tier 3 default `opus/medium`; tiers stay settable (ST-138) |
| audit gave Opus to design roles and to `fan_in >= 3` | overruled by the pilot 2026-12-11 | `AGENTS.md` "Model per role": Opus only for a devil's-advocate or review pass on a `Full` zone; plans and implementation stay Sonnet; a `codeur` reaches Opus by escalation only. `HIGH_FAN_IN` and `contradiction` are dropped |
| `router.rs` may use `ctdd` or `diff` types | false | `crates/agents/Cargo.toml` depends on `arbitre-core` and `serde_json` only; the router takes plain values, all reading (git, codegraph, lock) is in `cli` (ST-138) |

## Rules
**RG-137-1 Pure.** `tier(&Task) -> Result<Tier, Exhausted>` has no store, clock or model. `Task { role: String, has_skeleton: bool, zone: Option<Zone>, fan_in: Option<u32>, failed_passes: u32 }`; `Zone` is `crate::cycle::Zone` (`Full|Std|Gen`); `Tier` is `One < Two < Three`. `zone` is `None` when the launch names no files (orchestrator, setup, triage, story drafting, a work item before its sheet is validated): `None` is not `Full`. The zone comes from the sheet's files, so it exists from the validated sheet on; `fan_in` is the number of distinct crates among the untouched callers of those files, `None` when unknown (`None` never lowers a tier).

**RG-137-2 Base tier.** `base_tier(&Task)` by role, in sets that do not overlap:
- Tier 3: role `devil-advocate` or `reviewer` with `zone == Some(Full)`.
- Tier 1: role `inbox-triager`; role `codeur` with `has_skeleton` (a sealed lock), `zone != Some(Full)` and `fan_in == Some(0)` (no file-count limit, pilot amendment 2026-12-11).
- Tier 2: everything else: `planner`, `story-writer`, `specificateur`, `architecte`, `skeleton`, `orchestrator`, a `devil-advocate` or `reviewer` not in `Full`, any other `codeur`, an unknown role. (`setup` is not routed, ST-138.)

**RG-137-3 Escalation.** For role `codeur` only (the failed passes of any other role are ignored): the tier rises by one for every 3 failed passes at the same tier, `level = index(base_tier) + failed_passes / 3` (`One` 0, `Two` 1, `Three` 2). `tier(&Task) -> Result<Tier, Exhausted>` is `Ok` for `level <= 2` and `Err(Exhausted)` from `level >= 3`: after 3 failed passes at Tier 3 the codeur is not launched again (ST-138 refuses `escalation_exhausted` and raises a pilot decision). So a Tier 1 base gives One at 0..2 failed passes, Two at 3..5, Three at 6..8, `Exhausted` from 9; a Tier 2 base gives Two at 0..2, Three at 3..5, `Exhausted` from 6. What a failed pass is, and how it is counted, is ST-138 RG-138-4.

**RG-137-4 Declaration.** `choose(tier, pin: Option<&Declaration>, &Tiers) -> (Declaration, ModelSource)`: a pin (a pilot's `agents.role.set`) keeps its model and its source `Role`; its effort is its own, else the tier's. No pin: the tier's `(model, effort)` and source `Router`. `Tiers::default()`: `One = (haiku, medium)`, `Two = (sonnet, medium)`, `Three = (opus, medium)`.

**INV-137-1 Monotone.** More failed passes never lower the tier (and never go from `Exhausted` back to `Ok`); `fan_in` `None` or larger never lowers it below `Some(0)`.

## Acceptance criteria
AC-1 `router.rs` with the table above, tested without store or clock; AC-2 `ModelSource::Router` exists, `role::gap` treats it as a model chosen by the role (a mismatch is a gap); AC-3 no behaviour change at launch yet (wiring is ST-138).

## Out of scope
Quota mode, the stored tier settings, `agents.role.unset`, launch wiring and the `tier` field on sessions (ST-138). Where `fan_in`, `zone` and `has_skeleton` are read (ST-138, in `cli`).

## Dependencies
None blocking. `fan_in` comes from the code graph via `arbitre_diff::radius` (on `main`), read by ST-138; this story only takes the number.
