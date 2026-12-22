# PR 2 body notes (draft, not yet in the PR body)

## RG-57 `requested_ref` consumer survey
Run on `origin/main` 388d6a38 (fetched 2026-12-21):

    for d in crates docs fixtures scripts; do git grep -n requested_ref origin/main -- $d; done

Result: no hit in any of the four. Remaining hits on `origin/main` are in `.ctdd/` (frozen architecture text `decision-diff/04-architecture.md:27`, this story's specs, the MVP log): documents, not consumers. No code consumer: nothing to migrate, no fallback offered. Future readers (C, B.2) read `Report.base.requested_ref` only.

## Fixtures (T-1)
`crates/diff/tests/fixtures/report/`: 9 files, exact list asserted. Normative/informative lists: header of `crates/diff/tests/report_fixtures.rs`. F-476 for ex1 to ex3 (`comparison-f476.json` blocks measured with `blocks::segment` over `87f4fefe..2ee6b939`: 8 blocks, 39 fragments, 22 old, 17 new); ex4 to ex6 synthetic. Symbol ids use the form `<path>::<fn>` (informative, not measured through `Project`). Deviations from the specs: ex3 is PR 477 on the same pair; ex5a/ex5b are synthetic (not #476 heads); decision id of the deterministic config decision is `d-config-.config/nextest.toml` (RG-41 example; the RG-41 formula `"d-" ++ observation id` would give `d-o-config-...`); `context_revision` preimage takes the report's own profile.
`.gitleaksignore` gained 9 fingerprints (`generic-api-key` false positives on the sha256 `key` fields).
`Block.after` is not part of the contract JSON, so `Comparison::from_value` sets it to 0.

## Open
Real git 2.45.0 run (merge condition); pilot decision on hostile row 10 (partial clone, 2 failing tests on real 2.45.0).
