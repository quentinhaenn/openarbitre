# ST-104: plan

One PR, three tasks, one fresh agent each (Sonnet; Opus at effort medium only for the devil's-advocate pass on the plan, zone Full, authorization).

## T-1 Authorization
Brief: rules RG-104-1. Files: `crates/agents/src/triage.rs`, `crates/cli/src/mcp/call.rs` (test only), `crates/cli/src/wiring/agents_triage_tests.rs`, `crates/cli/tests/agents_triage.rs`. Reuse: `check_allowed`, `check_confined`, `allow_rules`. Update the tests that assert exactly two actions (`the_surface_is_two_actions_and_no_built_in_tool`, the catalogue test, the settings-file test, the integration test). Wrong case: add `agents.epic.drop` to `ALLOWED` (test fails).

## T-2 Prompt
Brief: RG-104-2 (DATA sentence, `triage-` ignore, quote kept in the drop text). File: `crates/agents/src/triage.rs` (`prompt`) and its tests. Reuse the "every action named is allowed" test. Fixed frame, no note text. Wrong case: prompt naming `plan.list`.

## T-3 Contract and docs
Brief: `docs/contract/ST-104.md` (the add-only widening), glossary line if "triager" is defined there, `state.json` phases. Nothing else.

Order: T-1, T-2 (same file, sequential), T-3. Before pushing: `cargo fmt --check`, `cargo clippy -p arbitre-agents -p arbitre-cli --all-targets --all-features -- -D warnings`, `cargo test -q -p arbitre-agents -p arbitre-cli --all-features`. Mutation suspended (sprint v4.1). The devil's-advocate pass (`05_devil.md`) dropped the repo pin (option b).
