# Review, PR 1 (T-1 to T-12)

Reviewer pass and ponytail-review on the diff against `main`, 2026-12-05.

## Fixed in the PR
- Matrix US-3 rows 6, 7, 8, 14 had no test: added (`crates/diff/tests/rust_reader.rs`, `unreadable_scope_rules_matrix_us3`).
- The "no absolute path in the report" check of plan T-4 had no test: added in `crates/diff/tests/repo.rs`.
- `repository_unreadable` test asserted only a length: now asserts git's message names the index.
- Ponytail: duplicated "must look like" message code in `invariants.rs` merged; trivial closure in `report.rs` removed.

## Open
- R-1 (minor): `use` trees and paths are walked recursively (`use_leaves`, `segments`); a crafted file with tens of thousands of nested `use` groups could overflow the stack (plan DA F-6 covered macro bodies and TOML only).
- R-2 (minor): the "dubious ownership" message of `repository_unreadable` (DA F-7) is not tested (needs a repository owned by another user); the message carries git's first stderr line.
- R-3 (info): mutation testing not run (suspended by human decision); `prop_st02_9_contract_suite_on_sqlite` (unchanged, very slow under load) was skipped in the local full run.
- R-4 (info): conformance suite 6.5 s under load after the change; no "before" figure taken.
- G-22b: Quentin confirms the two descriptions of `.arbitre/invariants.toml` (RG-ST22-1.10).

## G-22b (Quentin, 2026-12-05)

Both invariant descriptions confirmed; `core-no-std` reworded to give the real reason (purity: no clock, disk or network in the core), not portability.
