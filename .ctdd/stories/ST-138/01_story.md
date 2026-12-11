# ST-138: agents, escalation, quota mode and launch wiring

Chantier 4, epic E4.3. Audit 4.2, Design D points 2 and 3. Needs ST-137. Rewritten 2026-12-11 against `main` 326169d2 after the devil's advocate and the pilot decisions (`.ctdd/cadre/refonte-4-epics.md`, "E4.3: pilot decisions").

## Need
Choose the model at launch from the router, count a send-back of the code phase as an escalation, and let the quota gauges throttle background work, so cheap models carry the closed work and the pilot keeps the last 10 percent.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| quota gauges (5h/7d) not used at launch | confirmed; the file is `crates/agents/src/limit.rs` | `limit.rs:46-68` `parse_usage`; `:82-108` `Gauge`, `gauge`; `high_usage` (`:110`) only raises an alert; `launch_of` (`agents_session.rs:790-815`) never reads a gauge |
| escalation after a failed round | confirmed missing | the model is chosen before the work item is known: `launch_of` fixes `ask.model` at `agents_session.rs:803-808`, `launch_gate` runs later inside `reserve` (`:892`, call at `:932`); phase, round and history exist only there (`agents_chantier.rs:1709-1760`) |
| three settings tiers | confirmed missing | `agents/settings/pilot` holds `critical_targets` and the session limits (`settings.rs:8-10, 51`; `agents_session.rs:426-436`) |
| "failures = phase.round" (first plan) | false | `launch_gate` computes `round = phase.round + 1` and a launch cap from `reopened("code")` (`agents_chantier.rs:1733-1743`); a resume or a second review also moves a round without being a failed implementation |
| change to `machine.rs` (`Launch.failures`) | not needed | the machine only picks role, base and message (`machine.rs:24-36`); routing happens in `reserve`, after `launch_gate`, for every launch path |
| a `contradiction` input, an `Initiator`, a deferral queue | dropped | no source for the first; `ctx.principal` already says who calls (`principal.rs:9-18`); "deferred" is a refusal |
| a pin and the RoleUndeclared alert | settled | a router launch has source `Router`, never `ToolDefault` (`agents_session.rs:975`: the alert fires only on `ToolDefault`), so it does not fire; `ToolDefault` stays for old records |

## Rules
**RG-138-1 Mode.** `mode(five_hour: Gauge, seven_day: Gauge) -> Normal|Economy|Reserve` from the larger percentage: below 75 `Normal`; 75 up to but not including 90 `Economy`; 90 and above `Reserve`. Only `Gauge::Unavailable` and `Gauge::Reset` count as 0; a `Gauge::Value` keeps its `pct`, `old` or not.

**RG-138-2 Economy.** Launches of `setup` and `inbox-triager` that are not a pilot gesture are refused `quota_economy` (no queue: the pilot launches again). A `codeur` with a skeleton and a zone that is not `Full` has its base tier lowered to Tier 1 whatever its file count or fan-in; only the base is lowered, failures are added after (`codeur`, 1 failure, Economy: Tier 2).

**RG-138-3 Reserve.** Every launch that is not a pilot gesture is refused `quota_reserved`. A pilot gesture is `ctx.principal` `Pilot` or `LocalCli` (validate, resume, back-to-code, `agents.session.launch` typed by the pilot); `Agent` is not. Reserve lowers no tier.

**RG-138-4 Inputs, read in `cli`.** Built in `launch_gate`, where phase, round and history are known, and returned in `Gate`: `failures = reopened("code")` as `launch_gate` computes it for the cap (a resume, a second review or a stall does not count; the router only applies it to a `codeur`); `files` = the files of the story sheet at the base of the validated `sheet` entry (none before the sheet is validated, and for a work item not named `st-N`); `zone` = the strictest over those files from `facts_of` (`agents_chantier.rs:746-786`): a file with no zone on the base, in the Full-paths list or frozen counts `Full`, no file gives `None`; `has_skeleton` = a `skeleton_lock` exists in `state.json` at the base of the validated `skeleton` entry (`lock_from_json`, `:789`; a light cycle has none); `fan_in` = the number of distinct crates among `arbitre_diff::radius::radius(base, base, files)` `untouched_callers` (`diff/src/radius.rs:47`), read only for a code-phase `codeur`, else `None`. The files are per phase: what the phase's launch can know.

**RG-138-5 Launch.** After `launch_gate` (or the branch that has none: orchestrator, setup, triage), `reserve` builds the router's `Task` for every launch path (machine, `agents.session.launch`, orchestrator, story draft, triage): a pin (`agents.role.set`) first while it exists; `setup` with no pin stays `sonnet` with source `Role` and is not routed; otherwise the router. The quota gate (RG-138-2, 138-3) runs in `launch_of` before `reserve`. Effort: the launch's own, else the pin's, else the tier's. The session record stores `model`, `model_source` (`router` for a routed launch) and `tier` (`1|2|3`, empty for `setup` and for old records); `agents.session.list` returns `tier`.

**RG-138-6 Tiers are settings.** `agents.settings.tier` (pilot only) sets `(model, effort)` of tier 1, 2 or 3, validated with `validate_model` and `validate_effort`; stored in `agents/settings/pilot` as `tier1_model`, `tier1_effort`, `tier2_model`, ...; a stored value that no longer validates falls back to the default of that field (as `SessionSettings::from_texts`, `settings.rs:51`); `agents.settings.get` shows the three tiers.

**RG-138-7 Unset.** `agents.role.unset` (pilot only) deletes a role's declaration: a pin stays first while it exists, afterwards the role returns to the router.

## Acceptance criteria
AC-1 a first launch of a skeleton-backed `codeur` on a `Gen` file with `fan_in` 0 starts `haiku` effort `low`; AC-2 the same work item sent back once starts `sonnet`/`medium`; AC-3 at 92 percent an `Agent` launch is refused `quota_reserved` and a pilot validation still launches; AC-4 the orchestrator and a second review start Tier 2; a resume after a quota stall does not escalate.

## Out of scope
UI for the tiers (chantier 6); a failure count smarter than `reopened("code")` (test-run history); caching the radius by base sha.

## Dependencies
ST-137. `arbitre_diff::radius` and `checkout::read_tree` are on `main`; `fan_in` `None` (unreadable index, no repo) keeps Tier 2. Chantier 1 `Principal` is on `main`.
