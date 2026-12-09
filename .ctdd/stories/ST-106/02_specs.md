# ST-106: specs

## RG-106-1 Principal
- RG-106-1.1 `enum Principal { Pilot, LocalCli, AgentSession { id: String }, UntrustedClient }`, `no_std`, in `arbitre_core`. `Principal::author()` is `UiUser`, `CliUser`, `Assistant`, and `None` for `UntrustedClient`.
- RG-106-1.2 Constructors live at the surfaces: CLI binary gives `LocalCli`, or `AgentSession` when `ARBITRE_SESSION` is non-empty (`Principal::from_env`, the one place that reads the variable); MCP gives `AgentSession` (session id from the variable) or, without it, `LocalCli`; HTTP gives `Pilot` today for every accepted request (unchanged behaviour, chantier 5 splits it) and `UntrustedClient` is built by nothing yet, only by the tests.
- RG-106-1.3 `Principal::is_pilot()` is true only for `Pilot`; `session() -> Option<&str>` only for `AgentSession`.
- INV-106-1 A missing variable never yields `Pilot`.
- CASE-106-1 empty `ARBITRE_SESSION` gives `LocalCli`. CASE-106-2 `ARBITRE_SESSION=user` gives `AgentSession{id:"user"}`, never `Pilot` (audit 3.2.2 closes here for identity; the `verified` rule is chantier 3).

## RG-106-2 Dispatcher
- RG-106-2.1 `Dispatcher::call(principal, action, raw)` order: (1) `UntrustedClient` is refused `principal_forbidden` for any mutating or pilot-only action; (2) pilot-only needs `Pilot` or `LocalCli` (what `check_pilot` allows today: `UiUser` and `CliUser`; `AgentSession` refused `pilot_only`); (3) omitted required lists become `[]` and omitted booleans `false` (the `mcp/call.rs` rule, moved); an unknown key is refused as before; (4) `conforms(input)`; (5) execution; (6) `conforms(output)`; `Usage` from an action becomes `internal_error` (`call.rs::settle`).
- RG-106-2.2 The same raw input gives the same result on CLI, MCP and HTTP (INV-10 of the surfaces).
- RG-106-2.3 Error ids of a bad input keep the surface's own wording: CLI and MCP keep `missing_option`/`unknown_option`/`invalid_value`, HTTP keeps `input_invalid`; the Dispatcher returns a typed failure and each surface maps it.
- CASE-106-3 HTTP `arbitre.memory.search` without `states` succeeds. CASE-106-4 HTTP `arbitre.memory.answer {question, option}` passes input checking. CASE-106-5 `plan.capacity.show {environment:"personal"}` passes on all three surfaces and returns the personal capacity. CASE-106-6 an output that breaks its schema is `output_mismatch` on every surface. CASE-106-7 `UntrustedClient` calling a write: `principal_forbidden`, no store write.

## RG-106-3 readers of the old `caller`
- RG-106-3.1 `plan` (`calendarsync.rs:109`, `actions.rs:144,301`, `lib.rs:613`): "not the pilot" reads `!principal.is_pilot()` where the code meant a human at the interface, and `session().is_some()` where it meant an agent; each site keeps its present behaviour for `Pilot` and `AgentSession`, and `LocalCli` behaves as the pilot did (a local user). One test per site names the choice.
- RG-106-3.2 `memory::reach::allowed` takes `&Principal`-derived scope: `AgentSession` as today (bound scope); `Pilot` and `LocalCli` unlimited as today; `UntrustedClient` refused `memory_scope_forbidden`. No behaviour change for existing callers.
- RG-106-3.3 `agents_end.rs:559`: the actor name is `principal` text (`pilot`, `cli`, session id), never a default string.
- INV-106-2 Existing behaviour tests of plan, memory and agents pass unchanged apart from the rename of the `Context` field.

## RG-106-4 schemas and UI contract (5.6)
- RG-106-4.1 `plan.capacity.show` input is `[environment (optional, enum employer|personal)]`; the output still lists `environment`.
- RG-106-4.2 A test lists every `useRead(...)` and `st.run(...)` literal of `crates/web/ui/src` (action name and input keys) and checks each against `Catalog` with `conforms` after Dispatcher defaulting. A new UI call that does not conform fails the test (the guard that #371 and #373 lacked).
- CASE-106-8 `Knowledge.tsx:33,37`, `Questions.tsx:29`, `GetStarted.tsx:18`, `Environments.tsx:207` all pass. CASE-106-9 a UI call with an undeclared key fails the test (wrong case).
