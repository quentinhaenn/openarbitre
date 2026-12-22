# ST-225 review (`diff check --base` refuses a base it cannot read)

Independent Opus reviewer, 2026-12-22, commit `d4d60392`, tree `0a4d51ce`. By reading, plus plain `git` in throwaway repositories. No test of this repository was run by the reviewer; the wrong cases tried are the author's report.

## Final verdict: APPROVED

A base invariants file git cannot read ends in `base_unreadable` and a partial clone in `partial_clone_unsupported`, both exit 3. A file git read and the check does not accept keeps its note, as ST-24 decided. No finding is left open. To merge before the engine pull request of ST-225, which forbids the download that hid this gap.

## Why

With `--filter=blob:none`, the base file is missing locally exactly when the change edits it. Once git may not download, the read fails, and the old code took that for "no base rules" and passed with a note. `docs/diff-check.md` promises the contrary.

## First pass (uncommitted diff): CHANGES REQUESTED

| Finding | Resolution |
|---|---|
| C1 (medium): every error of `partial_clone_guard` stopped the check, so a git older than 2.45 was refused on a complete clone too | Fixed: only `PartialCloneUnsupported` stops it (`lib.rs`, `check_report`). No test runs it with an old git. An old git cannot detect a partial clone, but a base file it fails to read is still refused. |
| C2 (medium): the refusal exited 1, like a broken rule, with the bare id as message, and was not documented | Fixed: tool error, a sentence naming `--filter`, the exit table and the `--base` section of `docs/diff-check.md`. |
| C3 (low): no test on `diff summarize`, which shares `check_body` | Fixed: `check_failed_unreadable` is asserted. It used to store a summary without the base's rules; now nothing is stored. |

Both new tests start from code that breaks a rule the change drops, so a check that ignored the base would pass and the test would fail.

## Over-engineering

Lean already: one enum with two cases, both used.

## Gaps that existed before, not for this pull request

- **Sparse checkout** (`crates/diff/src/repo.rs`, `list`): tracked files missing on disk are left out and the report does not say so. A CI checkout with `sparse-checkout` passes on the files it has. Follow-up: count them in the report, or refuse.
- **`untested_rules`** (`crates/diff/src/summary.rs`, `specs_of` and `checks_in`): a spec or tree git cannot read counts as absent, so an alert can be missing or extra. It never changes the verdict.
