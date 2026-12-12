# ST-193 — Review

Read of the coder's diff (agents_setup.rs, kg.rs, setup.ts; no test file touched by the coder) plus the story session's test-side fixes (clippy `from_ref` in agents_setup_tests.rs, `name` on SetupRepo fixtures, golden ui-inputs.json regenerated: the knowledge link moves from `concerns:file:/r:a.rs` to `concerns:file:r:a.rs`).

- AC-1: `with_declared` passes `names` parallel to `declared`; `setup.show` rows carry `name`, matched on the canonical repository path.
- AC-2, AC-5: `nodeInput` takes the registry name; an empty name sends no link (hypothesis path).
- AC-4: `link_facts` refuses `kg_link_unresolved` for a `file:`/`sym:` end whose repository is not a readable registry name, only when the end is not a known node; nothing is written (refusal before `commit`).
- Wrong cases: the 8 tests were red before the code (path form, no `name`, link accepted), green after.
- Existing setup knowledge keeps its path links: not migrated, the setup is replayed after K2 (pilot, 2026-12-13).

Checks: `cargo fmt --check`, `cargo clippy -p anvil --all-targets --all-features -D warnings`, `cargo test -q -p anvil --all-features` all green; `npm test` 526 pass; `tsc --noEmit` ok.
