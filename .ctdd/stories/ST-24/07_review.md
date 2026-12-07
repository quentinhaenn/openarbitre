# Review: ST-24, PR check in CI

Phase 8, reviewer and ponytail-review applied to the diff against `main`.

## PR 1 (T-1 to T-6)

Verdict: approved, with the open items below. Rules RG-ST24-1 to 9 and INV-ST24-1 to 6 are covered (`crates/diff/tests/{base,compare}.rs`, `crates/diff/src/report.rs` tests, `crates/cli/tests/diff_base.rs`); the Action is covered by local runs only (PR 2 adds the self-test).

### Fixed
- Suspect list deduplicated and sorted by `(invariant, no_code_matches)` (DA F-12), so a loosened rule never lists twice.
- Violation dedup key is `(at, invariant, rule, found)`; the head description wins (case 20), the base description is kept when only the base fires.
- The Action passes `--base=<value>` as one argument, so `-x` reaches the check and gives `base_invalid` (exit 3) instead of the CLI parser's usage error (exit 2).
- `weakened[].violations` is a set difference on `(at, rule, found)` per invariant name, not a count subtraction (a base-only violation can never be masked by a head-only one).
- Ponytail: no new dependency, no port, no new crate; `run` and `run_union` share `extract` and `report`; `weakened` reuses `QName::covers`.

### Open
- INV-ST24-2 is checked as a table of head edits (`union_never_loses_a_base_invariant_unless_identical`), not a proptest; the plan asked for a random property. Cheap follow-up.
- Union bypasses are deduplicated by `(file, invariant)`, head first, where the specs say "equal (all fields)": a reworded `reason` no longer lists the bypass twice. Same effect on the verdict.
- When nothing is declared at both ends and the base file was refused, `note` joins the two notes with `; `.
- Case 24 asserts `--base=HEAD` on the checkout (exit 0, `weakened = []`), not `--base origin/main`: the latter depends on the lane's checkout (ST-22 P-11). The PR body carries the `origin/main` run if CI provides one.
- Through the CLI, `--base -x` (two words) is refused by the argument parser (exit 2); `--base=-x` reaches `base_invalid` (exit 3). Both are refusals before any git call.
- The Action runs the check twice (JSON for annotations, human for the log); deterministic, cost negligible.
- The Action has no CI test until PR 2 (A-5 and the self-test need `ci-change`); evidence is in the PR body.
- `scope_empty` can be noisy (R-5); it is the first cut-line item if wanted.
- Mutation catch-up (suspended): `crates/diff/src/{compare,check,report,repo,lib}.rs`.
