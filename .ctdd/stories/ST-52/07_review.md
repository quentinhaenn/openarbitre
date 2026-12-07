# Review: ST-52 PR 1 (T-1 to T-4, the reader)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on `origin/main...st-52/pr1`. Both returned instructions only; their axes and formats were applied by hand. PR 2 (the interface, T-5 to T-7) is not reviewed here: the story ends with it.

## Verdict: APPROVED after one fix

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST52-1 (sources, caps, merge, errors) | covered | binary and in-process tests: caps 20 / 200 / 1 MiB, exact-1-MiB boundary, `..`, relative path, symlinks at `.ctdd`, `<dir>`, file, worktree root and file |
| RG-ST52-2 (tasks of a store story) | covered after fix | newest copy, story name match, sort, unknown status; symlinked copy now refused (below) |
| RG-ST52-3 (steps of a repo story) | covered | recorded statuses, skipped and reason, `current_phase` types, key without prefix |
| RG-ST52-4, 5 | covered | `waiting` only for the step named `plan`; `decide validate`, `resume` and the refusal run through the existing action (cases 10 to 12) |
| Case 21 (presence window closed) | not in this PR | pilot route not touched; belongs to PR 2 with the buttons |

## Findings applied
- Reviewer: `store_tasks` checked `.ctdd` and `stories` for symlinks but not the session directory nor the story directory. The work copy is writable by the agent, so a symlinked `ST-xx` directory made the reader open any `state.json` on disk (only task fields come out, capped, but the spec says no symlink on the way). Both are now checked with `plain_dir`. Test `a_copy_reached_through_a_symlink_gives_no_tasks_case_18`.
- Ponytail: `object_of` was a one-line wrapper of `Schema::Object`; removed.

## Findings rejected
- Reviewer: check-then-read gap between `regular` and `read_to_string` (a file swapped for a symlink in between). Local single-user tool, the read is still size-bounded by the earlier check only; closing it needs `O_NOFOLLOW` and a bounded reader, a new dependency or `unsafe`. Left, named here.
- Reviewer: the story-directory cap counts non-directory entries (a stray file takes a slot). Cap stays a ceiling; the effect is at worst fewer rows, never more reads.
- Reviewer: `skippedfoo` reads as skipped with reason `foo`. No recorded status looks like this.
- Reviewer: case 23 asserts an empty `decision` on a record that has none, not the clearing by `end`; the clearing is tested in `agents_end` (ST-39).
- Ponytail: `Row`/`rows` core for ST-63, `Parsed`, `Task` struct: each has two callers or the next story's named caller; keep.

## Wrong cases tried
Per behaviour, the named test fails (see `pr_body_1.md`, 22 cases). Added in review: story-directory check removed, session-directory check removed, each fails `a_copy_reached_through_a_symlink_gives_no_tasks_case_18`.

## Mutation catch-up (suspended this sprint)
`crates/cli/src/wiring/agents_progress.rs`.
