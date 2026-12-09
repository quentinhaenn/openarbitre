# ST-136: plan

Full cycle. Hard dependency: chantier 1 merged. Owner writes red tests against chantier 1's final names; one fresh coder; devil's advocate on this plan.

## T-1 Gate as a dispatcher check
- Rules: RG-136-1, INV-136-1
- Files: the Dispatcher module from chantier 1 (path set by it), `crates/agents/src/setup.rs`, `crates/agents/src/triage.rs` (unchanged API: `check_allowed`, `check_confined`), `crates/cli/src/mcp/call.rs`
- Reuse: `setup::check_allowed`, `triage::check_confined`, `modules::is_setup`, `modules::role_of` (moved calls, not rewritten).
- Red tests (dispatcher level, principal injected, no env):
  - `a_setup_session_is_refused_an_action_outside_allowed_on_every_entry`: for entries CLI, MCP, inter-module, `Principal::AgentSession{role:"setup"}` calling `plan.list` gives refusal id `setup_forbidden` (the id `setup::check_allowed` already returns; the owner pins the literal from `setup.rs`).
  - `a_triager_reaches_exactly_the_four_allowed_actions`: the four of ST-104 pass, `agents.epic.drop` gives `triage_forbidden`, from all three entries.
  - `an_unconfined_role_passes_the_gate`: role `codeur` gives `Ok` for `plan.list`.
  - `the_gate_runs_for_a_call_not_made_through_mcp`: an inter-module call by the setup principal is refused.

## T-2 Principal from token
- Rules: RG-136-2
- Files: `crates/cli/src/call.rs` (`caller()` becomes the principal builder), `crates/cli/src/wiring/agents_session.rs` (`caller_with`/`identify`)
- Reuse: `identify`, `claimed_digest`, `token_digest`.
- Red tests:
  - `an_empty_session_variable_is_local_cli`: `principal(session=Some(""), token=None) == LocalCli`.
  - `a_session_with_a_matching_token_is_an_agent_session`.
  - `a_session_with_a_wrong_token_is_untrusted`, not `LocalCli`.
  - `a_token_without_a_session_is_local_cli`.
  - `local_cli_cannot_read_an_orchestrator_thread`: refusal `pilot_only`; the orchestrator's own session reads it.

## T-3 Remove the MCP-only gate
- Files: `crates/cli/src/mcp/call.rs` (delete `setup_gate`), `crates/cli/src/wiring/agents_triage_tests.rs`, `crates/cli/tests/agents_triage.rs`
- Red tests: the existing `agents_triage` integration tests pass unchanged (they are the net); one new `mcp_call_has_no_gate_of_its_own` is not written (asserting source text is rejected by AGENTS.md); the deletion is the diff.

Closing line for epic E4.2: see ST-134's plan (the coder starts ST-136 only once chantier 1 is on main).
