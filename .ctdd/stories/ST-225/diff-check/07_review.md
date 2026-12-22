# ST-225 review (`diff check --base` refuses a base it cannot read)

Independent Opus reviewer, 2026-12-22, commit `d4d60392`, tree `0a4d51ce`. By reading, plus plain `git` in throwaway repositories. No test of this repository was run by the reviewer; the wrong cases tried are the author's report.

## Final verdict: APPROVED at `4ac08f3b` (see "Third pass"; D1 is for the pilot)

A base invariants file git cannot read ends in `base_unreadable` and a partial clone in `partial_clone_unsupported`, both exit 3. A file git read and the check does not accept keeps its note, as ST-24 decided. To merge before the engine pull request of ST-225, which forbids the download that hid this gap.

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

# Third pass (`0e0bef51..4ac08f3b`): APPROVED

The pilot asked for no unknown state taken for complete, a degraded pass that says so, and an answer for a deleted file. All three are met for `diff check`. This replaces the C1 resolution above.

## Checked

- **Detection without the version floor**: not weaker. Same commands, signals, configuration isolation and pack directory test; only the 1 MiB cap on the configuration output is gone. Run by hand on a complete and a partial clone, the real git 2.39.5 of this Mac and 2.56.1 give the same answers.
- **Unknown state**: every other error of the guard is exit 3. No exception is left.
- **Refused base**: with valid head rules, `pass-without-base-rules` or the headline of the failure says it. File deleted, emptied or without a rule: `invariants_refused` with the base's problems. A valid base whose file is deleted still judges.
- **Readers of the verdict**: none misreads the new value. The Action uses the exit code; its filter, run with `jq` on five hand-made reports, adds the warning on a pass and on a failure and stays silent otherwise. `summary::from_report` does not read the report's verdict. A script that tests for `pass` sees something else, which is the safe side.

## D1 (medium, existed before): the gate shows a plain pass when the base file is malformed

`diff summarize` drops `note` and the verdict of the report (`summary.rs`, `from_report`). For a malformed base and valid head rules, the summary lists the head's rules only, says `pass`, and is stored. `gate.rs`, `read_summary`, then sends `decision_state: pass` with no warning, and the review screen shows the same. The pilot sees nothing at the place where the merge is decided.

- With no rule at the head either, `diff summarize` now ends in `check_failed_unreadable`, nothing is stored and the gate says `unreadable`: better than before.
- **Fix**: an optional, add-only key in the summary (`base_refused`), which the review screen shows next to the rules. The gate can also put it in `decision_warning`, but that alone shows nothing: no code outside `gate.rs` and the input schema (`wiring/prs.rs:176`) reads that field. It changes a stored format and two Full files, so a pull request of its own is right. It is the same condition the pilot set for `diff check`, so whether it can wait is the pilot's call.

## Low

- **D2** `docs/diff-check.md:46` still says that only violations and unreadable files change the verdict, and `docs/glossary.md:164` lacks the new verdict and `partial_clone_unsupported`. ST-24's A-4 (`arbitrations.md:20`) deserves a dated line with the pilot's condition.
- **D3** `a_clone_whose_state_cannot_be_told_...` removes the rights on a directory: run as root, as in some CI containers, it would fail. Nothing to do while it runs as a user.

## Passes that remain although something was not checked

Sparse checkout, as above. Nothing else was found. A base refused while the head brings one rule that matches no code still passes, but visibly: the verdict and `suspect` both say it.
