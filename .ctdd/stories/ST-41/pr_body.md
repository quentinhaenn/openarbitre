## ST-41: shared memory (assert, read, search)

Sessions and the pilot record, search and read project knowledge with provenance and scope, by CLI and MCP (`arbitre memory ...`). Phases 1 to 8 are in `.ctdd/stories/ST-41/`; the decision file is `docs/decisions/ST-41-memory.md`. Quentin accepted every recommendation of `arbitrations.md` on 2026-12-06.

Needs `st-41/ci` merged first (crate-edge row, `ci-change` label by Quentin): this branch is built on top of it. See `pr_body_ci.md`.

Three commits, one per plan PR: T-1..T-3 (rules, fingerprints, index), T-4..T-6 (records, actions, end to end), T-7, T-8 (measure, docs).

### Trade-offs and where they are
- **Own records for withdraw and typed edges (A-5)**: core untouched. `crates/memory/src/record.rs` (formats), `ops.rs` (`withdraw`, `withdraw_edge`).
- **Partitioned search port, no simulator**: the scope is filtered inside the FTS query so pages stay complete. `crates/core/src/text_index.rs`, `crates/sqlite/src/index.rs`. No `TextIndex` simulator: nothing needs a second implementation (deviation from T-3, `07_review.md`).
- **Fingerprints per file (A-4, BL-5)**: `ponytail:` at the call in `crates/cli/src/wiring/arbitre_memory.rs` (`evidence`); implementation in `crates/sources/src/git.rs`.
- **Search and read reread two categories** (`Pile::load`, `ponytail:` in `ops.rs`): about 68 ms per 1,000 pieces; projection threshold (100 ms, about 1,500 pieces) in the decision file.
- **Index outside the store layout**: tables named `index_*` ignored by the layout check (`sqlite/src/lib.rs`, one filter); versioned table name, rebuilt from the log at open.
- **`verified` only for the pilot's interface** (D-3); a session is its `ARBITRE_SESSION`.

### Display time (T-7), M4 Pro, release, 1,000 pieces
`plan list` 14 ms, `plan now` 14 ms, search first page 68 ms, read 66 ms, one assertion 25 ms. Measured by the `#[ignore]`d `crates/cli/tests/memory_cost.rs` (reason and story id given); no timing asserted in CI.

### Wrong cases tried (each reverted, test failed)
- Rules: component prefix (`starts_with('/')` forced true), statement bound off by one, 9 neighbour terms, codomain check dropped, cursor length check dropped.
- Fingerprints: file read from the wrong source, `--` before paths altered, folder prefix dropped, default branch lookup broken, `ls-tree` path replaced.
- Index: partition filter removed, stem threshold, cursor `>=`, upkeep removed, withdrawn filter inverted, scan condition `>= 0`.
- Operations: scope check dropped (assert and read), withdrawn state test inverted, alert condition, `classify` always writing, restore of a withdrawn individual, project disjointness filter, `retired_by` and `verified` decoding.
- Wiring: scope-required id, `verified` for `UiUser`, state filter, `include_withdrawn`, locator repo filter, path prefix by `starts_with`, `is_work` removed from the stack predicate and from the edge rule, session alert, next token at `>= PAGE` (caught only after adding the exact-20 boundary test).
- Survivors, not fixed: `withdrawn == "withdrawn"` written as `!= "restored"` (equivalent: the field holds only those two words); `kept.len() > PAGE + 1` as the fetch stop (equivalent: results are truncated to a page anyway, it only fetches one more row).

### Skipped
- `TextIndex` simulator and shared contract suite (see above).
- `confirm` and `correct`, `tbox-*` formats (A-1, A-3, moved to ST-42).
- Row 3 of the frame matrix (needs RG-26.7).
- `crates/web` untouched: no `trunk build`.
- Mutation testing: suspended this sprint, not run.

### Open points
- ST-38a rebase: `crates/cli/Cargo.toml` (one dependency line, one dev-dependency line) and `wiring/arbitre.rs` (3 lines) are the only shared edits.
- `verified` stays false for sessions until ST-38a.
- BL-5: finer fingerprint grain, to design once ST-42 shows the noise.
