# ST-123: plan

Mechanical removal, one session. Order: move registry tests out (T-1), remove actions and wiring (T-2), remove modules (T-3), fix callers (T-4), remove v1 index and facets (T-5). After each task: `cargo check --workspace --all-targets`.

- RED: the registry tests moved to `crates/memory/tests/registry.rs` pass before and after; a source scan test (`crates/cli/tests/one_dispatcher.rs` style) asserts no catalogue action name of AC-2 remains; the pilot-action snapshot updated by hand with the v2 names only.

Coder: Haiku (mechanical, closed list). Receives this plan and the list of AC-3.
