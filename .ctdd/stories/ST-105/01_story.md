# ST-105: identity, a typed Principal (chantier 1, story 1 of 4)

Epic: `.ctdd/cadre/refonte-ch1-epics.md`. First of the epic: ST-107 builds on it.

## Need (pilot, audit 2026-12-09 chapter 1, "Typed Principal": confirmed)
"No `ARBITRE_SESSION`" is read as "the pilot": `ctx.caller.is_none()` at `plan/src/calendarsync.rs:109`, `plan/src/actions.rs:301`, `memory/src/reach.rs` (`None` = no limit), `cli/src/wiring/agents_end.rs:559` (`unwrap_or("pilot")`); about 60 `caller:` sites.

## Acceptance criteria
- AC-1 `Principal` is a closed type in `arbitre_core`: `Pilot`, `LocalCli`, `Agent { session: Option<String> }` (the pilot's AgentSession), `UntrustedClient`. `Context` carries `principal: Principal`; `caller: Option<String>` is gone.
- AC-2 `pilot_only` admits `Pilot` only. Today only `Author::UiUser` passes (`core/src/module.rs:196`): same set, not widened. CLI without a session, MCP without a session and any session are refused `pilot_only`.
- AC-2b `UntrustedClient` is refused `pilot_only` and every `mutating` action (`principal_forbidden`). Nothing builds it from a surface yet: chantier 5 wires HTTP to it.
- AC-3 MCP always builds `Agent { session }` (`session` from `ARBITRE_SESSION`, `None` when empty), so it never reads as a local user. Each surface keeps its `Author` (HTTP `UiUser`, CLI `CliUser`, MCP `Assistant`).
- AC-4 No site decides from an absent value: `grep -rn "caller.is_none\|caller.is_some\|ctx.caller" crates` finds nothing; sites ask `principal.session()`.
- AC-5 `LocalCli` stays unbounded in memory and a test pins it, so chantier 5 has to flip it.
- AC-6 No behaviour change elsewhere: existing tests pass, apart from the `Context` literal.

## Hole still open (stated plainly)
An empty or unset `ARBITRE_SESSION` is `LocalCli`; memory limits nothing for it (`reach::allowed(None, ..)`). A process that clears the variable escapes a memory scope. Not fixed here (chantier 5); AC-5 pins it.

## Contract change (thawed until v2)
`Context.caller` replaced by `Context.principal` (RG-ST04-3.2 was frozen). `Context.author` stays (the surface sets both; deriving it is a later cleanup). `check_pilot` takes `&Principal`. Migration: mechanical, one commit; store contents unchanged; `ARBITRE_SESSION` and its token proof (ST-38a) unchanged. HTTP now builds `Pilot` explicitly instead of reading the serve process's own `ARBITRE_SESSION`.

## Tasks
T-1 type and `check_pilot`, T-2 surfaces build it, T-3 `Context` migrated in one commit, T-4 readers, T-5 `LocalCli` pin. See `04_plan.md`.

## Out of scope
Building `UntrustedClient` from HTTP (the `/api/` split, chantier 5). Reads by `UntrustedClient` are not restricted here: it is unreachable until then. `memory/src/reach.rs` is unchanged.
