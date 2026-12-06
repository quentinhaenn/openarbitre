# Review: ST-41, Shared memory (assert, read, search)

Phase 8 applied by hand: the `reviewer` and `ponytail:ponytail-review` skills returned instructions only; their axes and formats were applied to the diff `main..st-41/story`. Mutation testing is suspended this sprint (`AGENTS.md`): the evidence is "wrong case tried" per behaviour, listed in `pr_body.md`.

## Verdict: APPROVED after the fixes below

## Conformity with the specs

| Rule | Status | Notes |
|---|---|---|
| RG-ST41-1.1, INV-1 (all or nothing) | covered | `crates/memory/tests/ops.rs` (crash mid-write, refused links write nothing), CLI rows 5, 6, 11b |
| RG-ST41-1.2, INV-3 (attestation) | covered | author, `verified`, revision, fingerprints; absent outside a copy (rows 7, 9); `identity` unit test |
| RG-ST41-1.3, INV-4, INV-9 | covered | golden key id, one individual for two assertions (row 8), component prefix (row 17) |
| RG-ST41-2.1 to 2.3, INV-2 | covered | scope required (14), other project empty (15), filters and paging (16, 17, 18, 19, 20) |
| RG-ST41-2.4 (read, neighbours) | covered | scope-checked read (21); neighbours returned by `assert` (CLI flow) |
| RG-ST41-2.5 (vocabulary, untyped) | covered | rows 3, 22 |
| RG-ST41-3.1, INV-6 | covered | rows 23 to 26, alert (24), dangling (D-7) |
| RG-ST41-4.1, INV-7 | covered | rows 27 to 30, help and tool list, `pilot_only` refusal (29) |
| RG-ST41-5.1, INV-5 | covered | 1,000 knowledge items leave `plan list` and `plan now` unchanged (31), blocks refused (32) |
| PROP-1 to 4 | covered | proptests: interleaving (`cli/tests/memory.rs`), rebuild equals upkeep and pagination (`sqlite/tests/index.rs`), variants (row 12) |
| Conformance (minimal-input refusals) | covered | `cli/tests/conformance.rs` green with the new actions |

## Deviations from the plan

1. **No `TextIndex` simulator, no shared contract suite** (T-3). Nothing consumes a second implementation; AGENTS.md forbids a trait with a single implementation beyond what the specs need. Search is tested against SQLite everywhere, `crates/memory` tests that need search live in `arbitre` and `arbitre-sqlite`. Recorded in `06_skeleton.md` item 6.
2. **Port signature**: no `module`/`category` arguments (one indexed category), `TextQuery` struct instead (`06_skeleton.md` item 1).
3. **Plan PR 3 (T-7, T-8) is in the same commit series**: one commit per plan PR as asked; T-6 (end to end) is covered by `a_finding_goes_from_one_session_to_another_with_its_provenance` in the PR 2 commit.
4. **T-8 touches the cadre files** (`.ctdd/cadre/04_plan.md`, `02_specs.md`) as the plan said (ST-42 fiche, INV-167 wording).
5. **Shared files touched, minimal**: `crates/cli/Cargo.toml` (one dependency line, one dev-dependency line), `wiring/arbitre.rs` (one `#[path]` line, one `descriptors` line, one `execute` arm), `call.rs` (`caller` made `pub(crate)`), `core/src/lib.rs` (2 lines), `sqlite/src/lib.rs`. Nothing under `serve/`, `arbitre-agents` or other wiring.
6. **CI crate-edge row** lives on `st-41/ci` (needs `ci-change`); `st-41/story` is based on it because `scripts/ci.sh` cannot be green without it.

## Findings and resolution

### reviewer

- **[MAJEUR] R-1: rows 2 and 9 only covered at unit level.** Row 2 (pilot convention, `verified`) and row 9 (session claims an identity, `verified=false`) are asserted through `identity` and the attestation read in `memory/tests/ops.rs`, not through the real binary under `UiUser`. `UiUser` is not reachable from the CLI by design. Accepted: the unit test and the in-process read cover the rule; no resolution needed.
- **[MINEUR] R-2: `withdraw`/`restore`/`project set` passed a seed they never use.** Fixed: `seed: ""` for the three ops that generate no ids.
- **[MINEUR] R-3: doc comment of `record::trace_value` described another function.** Fixed (see below).
- **[MINEUR] R-4: row 20 (one-letter term) asserted only at index level** (`short_words_are_answered_by_a_bounded_scan`), not through the surface. Accepted, same code path.

### ponytail-review

- `ops.rs`: `type Failure = ItemApplyError` alias is a rename for readability; kept (4 uses in tests and wiring, avoids a second import of a core type under a misleading name).
- `sqlite/src/index.rs`: `rows` and `SqliteStore::indexed` exist for the rebuild-equals-upkeep test (PROP-2); `rebuild_index` is the public rebuild; both are needed by the property, not speculative.
- `record.rs`: `trace_value` and `trace_from_text` are public because `ops::read` decodes the log history; not dead.
- No new dependency (`sha2` was already a workspace dependency; the `proptest` dev-dependency of `arbitre` is workspace-declared).
- No simulator, no factory, no config for a constant. `net: -2 lines possible` (the two unused seeds), applied.

## Open points

- `Pile::load` rereads the attestation and edge categories on every search and read (`ponytail:` in `ops.rs`, threshold in `docs/decisions/ST-41-memory.md`).
- Fingerprints are per file (A-4, BL-5), `ponytail:` at the fingerprint call in `arbitre_memory.rs`.
- `verified` stays false for sessions until ST-38a.
