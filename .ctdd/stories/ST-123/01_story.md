# ST-123: knowledge graph v2, removal of v1 (chantier 3)

Needs ST-122. Old tests are deleted with their code; each deleted file is listed in the PR with the model section that replaces its contract.

## Acceptance criteria
- AC-1 v1 knowledge code removed from `crates/memory`: `tbox`, `vocab`, `reconcile`, `part`, `contradict`, `promote`, `fresh`, `key`, `answer`, pilot groups (`Group`, `is_group_item` and the guard at `arbitre_pilot.rs:115`), the knowledge part of `ops` and `record`. Kept: registry (`project.*`), `membership`.
- AC-2 v1 actions removed: `assert`, `confirm`, `correct`, `classify`, `reconcile`, `seen`, `answer`, `vocabulary*`, and v1 `withdraw`, `restore`, `read`, `search`, `question.*` replaced by ST-122's.
- AC-3 Every caller updated: `crates/agents/src/setup.rs` (`ALLOWED`, `KINDS`, prompt), `crates/agents/src/session.rs` (`MEMORY_LINE`), `crates/cli/src/mcp/call.rs` tests, `agents_triage*`, `tests/agents_setup.rs`, `tests/support/memory.rs`, the pilot-action snapshot `tests/pilot_only/base.txt`; wiring helpers kept and moved if needed: `memory::pilot`, `memory::same_dir`, `memory::descriptors`.
- AC-4 v1 text index category and v1 facets (`record_index.rs` `FACETS`) removed.
- AC-5 Registry tests kept (`crates/memory/tests/ops.rs` lines on `project.*`, moved to their own file); `cargo test --workspace --all-features` green.

The UI (`Knowledge.tsx`, questions screen, `setup.ts`) is not touched: it breaks until chantier 6 (pilot decision).
