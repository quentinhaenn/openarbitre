## ST-201 F-ATLAS: law base check (T-2)

Command, run on a temp copy of `fixtures/mvp/atlas/tree/base` (git init, binary built from this branch):

    anvil law compile --check        # no output, exit 0 (law compiles, laws/sharing.spec in sync)

`laws/sharing.spec` is the output of `anvil law compile` on that copy, pasted as static text.
On `proposed/sharing.v2.law` the same command reports `missing link.grace_ends is not in the code` at 9:1 (the rule) and the draft carries the span at line 12, columns 55-69 (1-based, inclusive, 15 chars).
The instrumented verdict (`law verify`, 14 distinct cases) belongs to S-A5 PR 1.

Ignored test `heads_pass_cargo_test_in_a_copy`: run by hand, base 3 pass and `s1.h1` 5 pass in fresh target dirs; see the notes for the shared-target defect. gitleaks passed in pre-commit on every commit.

## Test edits by the story session after the skeleton
- `child_prints_shas` output parsed with `split_once` (libtest prefixes the first line under `--nocapture`).
- The ignored `cargo test` test uses one target dir per copy (a shared one reused the first copy's build).
- The hostile config gained `i18n.commitEncoding` so the test fails when the generator stops neutralising Git config (wrong case tried).
