# Phase 8 review: ST-28

## PR 1 (T-2 facts digest, T-4 line of heads)

Reviewer skill and `ponytail:ponytail-review` run on the PR 1 diff. Verdict: APPROVED, one gap fixed, two items left to PR 3.

### Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST28-1 (digest `1:` + SHA-256 of the substance) | covered | `extract/mod.rs` `digest()`; substance per category at the place the decision is built; pinned literal digests in `tests/extract_digest.rs` (dependency, public API, module, migration, YAML, TOML config), checked against `shasum -a 256` |
| INV-ST28-2 (shift of lines changes no digest) | covered | line-shifted manifest, blank-line property (case 34) |
| Summary text plays no part | covered | `regex` 1 to 2 vs 1 to 3: same summary, different digests |
| Removal digests the base side | covered | dependency and migration removals |
| RG-ST28-6 (line: dedupe, move to end, `LINE_MAX`, damaged body absent) | covered | `line.rs`, `tests/line.rs` (cases 28, 36, 37, store ids with `/`, `:`, `#`) |
| `sha2` inherited from the workspace | covered | `crates/diff/Cargo.toml`, `workspace = true`; rule (e) of `scripts/lib/graph.py` satisfied |

### Findings
- R-1 (MAJOR, fixed): the TOML-config branch of `paths::normalised` (canonical tree) had no pinned digest. Added `case_33_toml_config_digest_is_its_canonical_tree`.
- R-2 (MINOR, left to PR 3): `line::is_head` is a third copy of the 40-hex check (`cli/src/wiring/diff.rs` `head_ok`, `eval/case.rs`). PR 3 owns `wiring/diff.rs`: it should call a shared one.
- R-3 (MINOR, accepted): an unreadable side (not UTF-8) gives the empty substance for migration and config files. Commented in `by_path`; such a file is "modified" by the status check already.
- ponytail-review: `branch_key` / `pr_key` are one-line wrappers; kept, they name the key grammar once for the two callers of PR 3. Net: no cut.

### Not in PR 1
`decisions[].digest` stored in the summary body (T-5, PR 3, needs ST-26 PR 4). `Decision.digest` exists in memory only.
