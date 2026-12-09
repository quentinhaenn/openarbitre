# ST-105: plan

One PR, zone Full (authorization, core). Tests first (`tests-first-coder.md`): the owner writes skeleton and red tests in their own commit; one coder makes them green without touching a test; the owner checks `git diff --name-only <start>..HEAD`. Devil's advocate: applied, see `05_devil.md`. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-core`, `arbitre-cli`, `arbitre-plan`, `arbitre-memory`, `arbitre-agents`, `arbitre-inbox`; then once `cargo test -q --workspace --all-features`; `arbitre diff summarize` before the push.

## T-1 type and `check_pilot` (RG-105-1.1, 1.3)
Files: `core/src/principal.rs` (new), `core/src/lib.rs`, `core/src/module.rs`.
RED TESTS (`core/tests/module.rs`):
- `principal_author_mapping`: `Pilot.author()==UiUser`, `LocalCli==CliUser`, `Agent{None}==Assistant`, `Agent{Some("s1")}==Assistant`, `UntrustedClient==Assistant`.
- `principal_session_only_for_agent_with_one`: `None, None, None, Some("s1")` for the first four values, `None` for `UntrustedClient`.
- `check_pilot_admits_pilot_only`: on a `pilot_only` action `Pilot` is Ok and `LocalCli`, `Agent{None}`, `Agent{Some("s1")}` and `UntrustedClient` are `Err` with `id()=="pilot_only"`; on a non-`pilot_only` action the first four are Ok.
- `untrusted_client_refused_every_write`: for a `mutating`, non-`pilot_only` action `UntrustedClient` gets `Err` id `principal_forbidden` and `Agent{Some("s1")}` gets Ok; a non-mutating action is Ok for `UntrustedClient` (CASE-105-3b).
Skeleton: the enum and `todo!()` accessors. Green: accessors, `check_pilot`.

## T-2 surfaces build it (RG-105-1.2)
Files: `cli/src/call.rs`, `cli/src/main.rs`, `cli/src/mcp/call.rs`, `cli/src/serve/*`. Reuse: `caller()`.
RED TESTS:
- `cli/tests/principal.rs::principal_of_maps_surfaces`: the five pairs of CASE-105-4 with literal expected values.
- `cli/tests/pilot_only.rs::cli_without_session_is_refused_pilot_only` and `::mcp_without_session_is_refused_pilot_only`: a catalogue action with `pilot_only: true` (for instance `arbitre_memory.rs:25` or `agents_epic.rs:440`), no `ARBITRE_SESSION`: CLI exit 1 id `pilot_only`; MCP result id `pilot_only`. Plus `..._with_session`: `ARBITRE_SESSION=s1`, same refusal. HTTP (`UiUser`) stays allowed (existing serve tests).
Green: `principal_of`; each surface passes it to `check_pilot` and to `Context`.

## T-3 `Context` migrated, ONE commit (RG-105-2)
Files: every `Context { .. }` literal (`grep -rln "caller:" crates`): `plan/tests/*`, `inbox/tests`, `cli/tests/support/mod.rs`, `cli/src/call.rs`, `sqlite/tests/support/common.rs`, etc. Mapping: `caller: None` with `author: UiUser` gives `principal: Principal::Pilot`; with `CliUser` gives `LocalCli`; with `Assistant` gives `Agent { session: None }`; `caller: Some(s)` gives `Agent { session: Some(s) }`. `author` stays. The tree compiles only when the whole commit is in. No red test of its own: the existing suites are the net and pass unchanged but for the literal.

## T-4 readers: exact expressions (RG-105-2.1)
RED TESTS (one per site, in the crate's tests, literal values of CASE-105-6): `plan/tests/plan.rs::clear_shown_skips_agent_with_session`, `::plan_show_consumes_announcement_unless_session`, `::project_edit_refused_for_session_or_assistant`; `plan/tests/calendarsync.rs::pilot_requires_no_session_and_non_assistant`; `cli/tests/agents_session.rs::end_names_pilot_without_session` (`by == "pilot"`) and `::end_names_session` (`"s1"`); `inbox/tests/inbox.rs::by_is_pilot_or_session`.
Green, replace exactly:
- `plan/src/actions.rs:144` and `plan/src/lib.rs:613` `ctx.caller.is_some()` becomes `ctx.principal.session().is_some()`.
- `plan/src/actions.rs:301` and `plan/src/calendarsync.rs:109` `ctx.caller.is_none()` becomes `ctx.principal.session().is_none()`.
- `inbox/src/lib.rs:504` and `cli/src/wiring/agents_end.rs:559` `ctx.caller.clone().unwrap_or_else(|| "pilot".into())` becomes `ctx.principal.session().unwrap_or("pilot").to_string()`.
- `cli/src/wiring/agents.rs:346, 625`, `agents_limit.rs:230`, `agents_chantier.rs:1132, 1282` `ctx.caller.as_deref()` becomes `ctx.principal.session()`.
- `agents.rs:492, 696` `ctx.caller.clone().unwrap_or_default()` becomes `ctx.principal.session().unwrap_or_default().to_string()`.
- `agents.rs:645` `match &ctx.caller { Some(c) => .., None => .. }` becomes `match ctx.principal.session() { Some(c) => .., None => .. }`.
- `agents_pilot.rs:347` `ctx.caller.as_deref().unwrap_or("")` becomes `ctx.principal.session().unwrap_or("")`. The test helpers at `agents_pilot.rs:675-716` take `caller: Option<&str>`: build `Agent { session: caller.map(Into::into) }` when `Some`, `Pilot` when `None` (their `sim(.., true)` author is the interface).
- `cli/src/wiring/arbitre_test.rs:173` `env.caller.iter().map(|c| ("caller", Value::Str(c.clone())))` becomes `env.principal.session().iter().map(|c| ("caller", Value::Str((*c).into())))`.
- `cli/src/wiring/arbitre_memory.rs:342` `let Some(c) = crate::call::caller() else {..}` becomes `let Some(c) = env.principal.session().map(String::from) else {..}`; `:365` and `:549` `identity(crate::call::caller(), ..)` become `identity(env.principal.session().map(String::from), ..)`.
- `cli/src/mcp/call.rs:134`: `setup_gate(modules, store, action)` gains `principal: &Principal`; `let Some(me) = crate::call::caller()` becomes `let Some(me) = principal.session().map(String::from)`; `run` passes the `Agent` principal it builds.
- `Env.caller` (test-only) becomes `Env.principal`, not feature-gated.
Then run the AC-4 grep: it finds nothing.

## T-5 `LocalCli` pin (RG-105-3)
RED TEST: `cli/tests/memory.rs::local_cli_is_unbounded_in_memory`: no `ARBITRE_SESSION`, a memory write to scope `("other","env")` succeeds; the test comment says chantier 5 flips it. It passes today: it pins. The unit twin `unbound_caller_is_not_limited` in `memory/src/reach.rs` stays. Wrong case tried: make `principal_of` return `Pilot` when there is no session and watch the T-2 tests fail.

## Close
`07_review.md` (reviewer and ponytail-review), `docs/contract/ST-105.md` (Context field, `check_pilot`), `state.json`, project card; PR body lists the checks and the open hole.
