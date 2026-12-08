# ST-104: plan

One PR, three tasks, one fresh agent each (Sonnet; Opus at effort medium only for the devil's-advocate pass on the plan, zone Full, authorization).

## T-1 Authorization
Brief: rules RG-104-1, RG-104-2. Files: `crates/agents/src/triage.rs`, `crates/cli/src/mcp/call.rs`, `crates/cli/src/wiring/agents_triage_tests.rs`, `crates/cli/tests/agents_triage.rs`. Reuse: `check_allowed`, `check_confined`, `allow_rules`, the session record the gate already reads, `strings(input, "repo")` of `progress_list`. Update the two tests that assert exactly two actions (`the_surface_is_two_actions_and_no_built_in_tool`, `the_catalogue_is_refused_to_a_triager_but_for_the_two_allowed_actions`). Wrong cases: add `agents.epic.drop` to `ALLOWED` (test fails); remove the repo pin (test fails).

## T-2 Prompt
Brief: RG-104-3. File: `crates/agents/src/triage.rs` (`prompt`) and its tests. Reuse the "every action named is allowed" test. Fixed frame, no note text. Wrong case: prompt naming `plan.list`.

## T-3 Contract and docs
Brief: `docs/contract/ST-104.md` (the add-only widening), glossary line if "triager" is defined there, `state.json` phases. Nothing else.

Order: T-1, T-2 (same file, sequential), T-3. Before pushing: `cargo fmt --check`, `cargo clippy -p arbitre-agents -p arbitre-cli --all-targets --all-features -- -D warnings`, `cargo test -q -p arbitre-agents -p arbitre-cli --all-features`. Mutation suspended (sprint v4.1). A devil's-advocate pass on this plan (`05_devil.md`) comes before any code, as decided on 2026-12-08.
