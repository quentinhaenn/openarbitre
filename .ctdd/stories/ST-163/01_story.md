# ST-163: ctdd, `skeleton_lock` and the compiled contract for Decision-Diff

Specs: `.ctdd/cadre/ctdd-lang/lang.md` 10; decisions L-13, L-25. Epic: `.ctdd/cadre/refonte-4-epics.md` E4.1. Needs ST-132 (tags, story tasks) and chantier 2 (`verify_task_bounds`, `body_hash`). Replaces the old ST-132 lock plan and the old ST-133 contract plan.

## Need
Once the red tests are written, the coder can neither change them nor the law, nor touch a file outside the plan; and a PR that changes a rule without changing its tests is flagged in Decision-Diff.

## Acceptance criteria
- AC-1 Lock at the skeleton submit: the lock holds, for every rule the story's tasks cite, each tagged test as `(symbol id, body_hash)` from codegraph (works for tests in `tests/` and in `mod tests`), and the `.law` and `.spec` of each cited domain as file hashes. Before sealing, every sealed test must fail: a passing one is `vacuous_red`, one that does not compile `not_compiling`, one with no result `not_run`. The lock is written to the story's `state.json` as `skeleton_lock` (JSON by the CLI; `ctdd` holds the types).
- AC-2 Check at the code submit: re-index the head; a sealed test whose body hash changed is `sealed_changed`, one gone is `sealed_removed`; a changed `.law` or `.spec` is `law_locked` (L-13); a changed file outside the union of the tasks' `Files`, the story folder and `Cargo.lock` is `file_outside`. File bounds and file hashes go through `arbitre_diff::bounds::verify_task_bounds` (`Locked::Bytes`), called by the CLI; `ctdd::lock` only compares sealed `(symbol, body_hash)` pairs, so `ctdd` never depends on `diff`. Violations sorted, refused with `precheck_failed` like the other prechecks.
- AC-3 Compiled contract: for a branch, the rules whose hash differs between the base and head `.spec` (added, changed, removed), each with its resolved symbols and its checks. Decision-Diff reports `rule_untested`: a changed rule none of whose checks changed body hash and that gained no check. The report lists it beside `weakened`; it does not fail the report (a warning for the reviewer).

## Out of scope
The prompt pack (ST-139) reads the lock later; its references to the old ST-130/132 are updated when it is planned again.
