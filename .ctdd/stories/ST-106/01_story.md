# ST-106: one identity type and one dispatcher for every surface (chantier 1, part 2)

Split from ST-105: this part crosses `crates/core`, `crates/cli`, `plan`, `memory`, `agents` (about 60 `caller:` sites and three call paths) and the UI action inputs; the ST-105 fixes stay local to core and sqlite. Verdicts are in `ST-105/01_story.md` (Principal, Dispatcher, 5.6: confirmed). Start ST-106 after ST-105 merges (no shared file, but one review at a time).

## Need (pilot, audit 2026-12-09, chapter 1 and 5.6)
1. "No `ARBITRE_SESSION`" is read as "the pilot": `ctx.caller == None` (`plan/src/calendarsync.rs:109`, `plan/src/actions.rs:144,301`, `plan/src/lib.rs:613`), `reach::allowed(None, ..)` limits nothing (`memory/src/reach.rs`), `agents_end.rs:559` names the pilot by default. Any process that does not set the variable is the pilot.
2. The call path exists three times (CLI `main.rs:117-135`, MCP `mcp/call.rs:63,113-121`, HTTP `serve/routes.rs:303-307`, plus `arbitre_forecast.rs:206` and `arbitre_pilot.rs:306` calling modules by hand). CLI and MCP fill omitted lists and booleans; HTTP does not, so three UI calls are refused `input_invalid`: `plan.capacity.show` (`environment` declared on the output), `arbitre.memory.search` (`states`), `arbitre.memory.answer` (`domain`, `codomain`).

## Acceptance criteria
- AC-1 `Principal` is a closed type in `arbitre_core`: `Pilot`, `LocalCli`, `AgentSession { id }`, `UntrustedClient`. `Context` carries it; `caller: Option<String>` is gone.
- AC-2 No code outside the surfaces decides "pilot" from an absent value: grep for `caller.is_none()`, `caller.is_some()` and `unwrap_or("pilot")` finds nothing; sites ask the Principal (`is_pilot`, `session()`, `author()`).
- AC-3 `UntrustedClient` can read the catalogue's non-mutating, non-pilot actions it is granted and nothing else; it never reaches a module as `Pilot`. (The HTTP split `/api/` vs `/api/pilot/` is chantier 5; here the type and the rule exist and are tested at the Dispatcher.)
- AC-4 One `Dispatcher::call(principal, action, raw_input)` does, in this order: pilot-only check, default filling of omitted lists and booleans (the rule `mcp/call.rs` applies today), `conforms` of the input, execution, `conforms` of the output (`call.rs::settle`). CLI, MCP, HTTP, `arbitre_forecast` and `arbitre_pilot` call it; none calls `conforms` or `module.execute` itself.
- AC-5 Every `useRead`/`st.run` input the UI sends today conforms to the real action schema; a test walks the UI's call list against the catalogue (the check missing in #371 and #373). `plan.capacity.show` declares `environment` as an optional input; `states`, `domain`, `codomain` are filled by the Dispatcher when omitted.
- AC-6 A memory session still reads and writes only its scope; an absent `ARBITRE_SESSION` is `LocalCli` (not `Pilot`) and the memory rules decide for `LocalCli` and `Pilot` explicitly (RG-106-3).

## Contract change (thawed until v2)
`Context.caller` replaced by `Context.principal` (RG-ST04-3.2 was frozen). `catalog`: `plan.capacity.show` input gains `environment`, its output keeps it. Defaults filled on HTTP: a request that omitted a required list now succeeds. Migration: mechanical rename at every `Context { .. }` literal (about 60); store contents unchanged; `ARBITRE_SESSION` and its token proof (ST-38a) stay as they are, only their reading moves to one constructor, `Principal::from_env`.

## Tasks
T-1 `Principal` type and constructors, T-2 `Dispatcher` and default filling, T-3 call sites migrated (CLI, MCP, HTTP, forecast, pilot), T-4 `caller` readers migrated (plan, memory, agents), T-5 5.6 schemas and the UI-vs-catalogue test. See `04_plan.md`.

## Out of scope
HTTP route split `/api/` vs `/api/pilot/`, Touch ID, `gate.rs` (chantier 5); token cryptography `ARBITRE_SESSION_TOKEN` and `setup_gate`/`triage_gate` in the Dispatcher (chantier 4); memory scoping and freshness (chantier 3).
