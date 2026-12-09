# ST-105: coder brief (self-contained)

Make the red tests of `06_red.md` green. Read only this file, the skeleton and the tests.

## State of the tree (skeleton commit)
- `arbitre_core::Principal` exists (`core/src/principal.rs`), accessors are `todo!()`.
- `arbitre_core::check_principal(action, &Principal)` exists (`core/src/module.rs`), `todo!()`. `check_pilot(action, Author)` is unchanged and stays (many catalogue-level tests call it with an `Author`); do not remove it.
- `Context` and `Env` carry BOTH `caller` (old) and `principal` (new). Every literal already sets `principal` correctly. `principal_of` in `cli/src/call.rs` is a stub returning `Pilot` (wrong on purpose).

## Tests to turn green (never edit them)
- `core/tests/module.rs`: `principal_author_mapping`, `principal_session_only_for_agent_with_one`, `principal_is_pilot_for_pilot_only`, `check_pilot_admits_pilot_only`, `untrusted_client_refused_every_write`.
- `cli/src/call_tests.rs`: `principal_of_maps_surfaces`.
- `plan/tests/plan.rs`: `clear_shown_skips_agent_with_session`, `plan_show_consumes_announcement_unless_session`, `project_edit_refused_for_session_or_assistant`.
- `plan/tests/calendarsync.rs`: `pilot_requires_no_session_and_non_assistant`.
- `inbox/tests/inbox.rs`: `by_is_pilot_or_session`.
- `cli/src/wiring/agents_end_tests.rs`: `end_names_pilot_without_session`, `end_names_session`.
- Pins, green before and after (must stay green): `cli/tests/pilot_only.rs` (2), `cli/tests/mcp.rs::mcp_{without,with}_session_is_refused_pilot_only`, `cli/tests/memory.rs::local_cli_is_unbounded_in_memory`.

## Work
1. `Principal` accessors: `author()` Pilot=UiUser, LocalCli=CliUser, Agent/UntrustedClient=Assistant; `session()` Some only for `Agent{Some(s)}` (`as_deref`); `is_pilot()` only Pilot.
2. `check_principal`: `pilot_only && !is_pilot` -> refusal `pilot_only`, message `"{name} is offered by the interface only"`; else `mutating && UntrustedClient` -> refusal `principal_forbidden`; else Ok.
3. `principal_of(author, session)` in `cli/src/call.rs`: `UiUser` -> `Pilot`; `CliUser` -> `Agent{Some(s)}` when `session` is Some and non-empty, else `LocalCli`; `Assistant` -> `Agent{session}` (empty -> None); `System` -> `Agent{None}`. A missing or empty variable never gives `Pilot`.
4. Surfaces: `cli/src/main.rs:117` and `:161` use `check_principal(action, &principal_of(Author::CliUser, caller()))`; `cli/src/mcp/call.rs:113` builds `Principal::Agent{session: caller()}` and uses `check_principal`; `call::call` keeps building its own principal. Pass the same principal to `setup_gate`.
5. Readers: replace exactly (then `ctx.caller` has no reader left):
   - `plan/src/actions.rs:144`, `plan/src/lib.rs:613`: `ctx.caller.is_some()` -> `ctx.principal.session().is_some()`.
   - `plan/src/actions.rs:301`, `plan/src/calendarsync.rs:109`: `ctx.caller.is_none()` -> `ctx.principal.session().is_none()`.
   - `inbox/src/lib.rs:504`, `cli/src/wiring/agents_end.rs:559`: `ctx.caller.clone().unwrap_or_else(|| "pilot".into())` -> `ctx.principal.session().unwrap_or("pilot").to_string()`.
   - `cli/src/wiring/agents.rs:346, 625`, `agents_limit.rs:230`, `agents_chantier.rs:1132, 1282`: `ctx.caller.as_deref()` -> `ctx.principal.session()`.
   - `agents.rs:492, 696`: `ctx.caller.clone().unwrap_or_default()` -> `ctx.principal.session().unwrap_or_default().to_string()`.
   - `agents.rs:645`: `match &ctx.caller {..}` -> `match ctx.principal.session() {..}` (same arms).
   - `agents_pilot.rs:347`: `ctx.caller.as_deref().unwrap_or("")` -> `ctx.principal.session().unwrap_or("")`.
   - `arbitre_test.rs:173`: `env.caller.iter().map(|c| ("caller", Value::Str(c.clone())))` -> `env.principal.session().iter().map(|c| ("caller", Value::Str((*c).into())))`.
   - `arbitre_memory.rs:342`: `let Some(c) = crate::call::caller() else {..}` -> `let Some(c) = env.principal.session().map(String::from) else {..}`; `:365` and `:549`: `identity(crate::call::caller(), ..)` -> `identity(env.principal.session().map(String::from), ..)`.
   - `mcp/call.rs:134`: `setup_gate(modules, store, action)` gains `principal: &Principal`; `let Some(me) = crate::call::caller()` -> `let Some(me) = principal.session().map(String::from)`.
6. Remove the field `caller` from `Context` (`core/src/module.rs`) and `Env` (`cli/src/wiring/arbitre.rs`, was feature-gated), and the `principal: ..., caller: ...` doubling: delete every `caller:` line of a `Context {..}` / `Env {..}` literal. Doing this in test files is the ONE allowed edit to a test file: delete lines `caller: ...,` (and `#[cfg(feature = "test-actions")]` above an Env one) in struct literals, nothing else. The owner checks the diff of test files shows only removed `caller` lines. Where a helper's `caller` parameter then becomes unused it still feeds `principal`, so nothing else changes; the `run_principal` helpers in new tests set `caller` on purpose: deleting those lines is the same mechanical deletion, and the `let caller = match ..` locals before them go with it (that is the only multi-line removal allowed; delete the local only if now unused).
7. AC-4 grep must find nothing: `grep -rn "ctx\.caller\|env\.caller\|crate::call::caller()" crates` (the `caller()` fn itself stays, used by `principal_of`).

## Files allowed
`core/src/{principal,module}.rs`, `cli/src/{call,main}.rs`, `cli/src/mcp/call.rs`, `cli/src/serve/*`, `cli/src/wiring/*.rs` (non-test files for logic), `plan/src/{actions,lib,calendarsync}.rs`, `inbox/src/lib.rs`. Test files only for the `caller:` line deletions of step 6.

## Rules
- Never modify a test file otherwise. If a test looks wrong, stop and report test name and reason.
- Checks: `cargo fmt --check`; `cargo clippy -p <crate> --all-targets --all-features -- -D warnings` for core, cli (package `arbitre`), plan, inbox, memory, agents; `cargo test -q -p <crate> --all-features` while working; `cargo test -q --workspace --all-features` once at the end.
- Do not commit; report the files touched.
