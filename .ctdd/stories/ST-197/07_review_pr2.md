# Code Review: ST-197 PR 2, cycle documents in the store

Reviewer: Opus, independent session (zone `Full`: authorization, submit gate). It read the code only and ran no test.

- **Scope**: `git diff 2e1b966e 82b93cba` (2e1b966e is the head of PR 1).
- **Verdict of the first pass**: changes requested, 1 blocking, 6 major, 11 minor.

## Findings and what was done

| # | Finding | Outcome |
|---|---|---|
| B1 | The test lock never applied to a real work item: the `validated` entry of `skeleton` had no commit. The tests wrote one by hand. Older than this story (ST-163) | Fixed, then corrected by the second pass (below). New test through real submits and decisions |
| M1 | Validating the sheet approved the current head of the copy, not the commit handed over | Fixed: the commit handed over is the one shown, approved and launched from |
| M2 | After an amend, an old verdict was `pending` again (`round` starts again) | Fixed: the digest counts the hand-overs |
| M3 | A phase done again was not told to read its own document, and could be sent to a review that did not exist | Fixed: a launch reads every document handed over so far |
| M4 | A `review` or `da` of an earlier round could be handed over again | Fixed: refused, a revision of the current attempt is needed |
| M5 | Git attributes left in the copy could hide added lines from the gate | Fixed: `--text --no-textconv --submodule=short` |
| M6 | The restore drill compared record names only, ignored `-wal`, and counted deleted work items | Fixed, tried on a made-up store: altered field refused, deleted work item left out, newer `-wal` warned |
| 1 | A file turned into a link refused every submit | Fixed, tested |
| 2 | Unreachable fallback on the default branch | Deleted |
| 3 | `da` and `review` accepted an unreadable head | Fixed, tested |
| 4 | `cycle_doc_in_repo` at `sheet` and `code` only | Kept as RG-197-12 says; limit written in the contract |
| 5 | `doc.show` did not accept `ST-9`; the launch message left out the story | Fixed, tested |
| 6 | A custom cycle with `code` and no `sheet` cannot hand over | Kept; limit written in the contract |
| 7 | "A refusal writes nothing" ignored the adoption of old records | Contract text corrected |
| 8 | A tree that cannot be read gave no law finding | Fixed: refused; a single unreadable law too, after the second pass |
| 9 | The app picks the first of two stories of the same name in two projects | Older, not in this PR: to plan |
| 10 | Suspicion: after a refresh the app may show the old text beside the new digest | Not reproduced, not fixed: to check with 9 |
| 11 | Every read decodes every document of the store | `ponytail:` comment naming the limit |

Documents: the pilot's right to write tasks, and what the coder reads, corrected. "In a Light cycle the `sheet` phase commits the red tests" is kept: the launch message sends the planner to that section of `AGENTS.md`; nothing checks it before S-A5 PR 2.

Deletions: `Confirm.base`, the session lookup of the sheet view, `absolute` in `progress.ts`, a redundant name check in `revisions`. `latest_doc_ref` and `doc_ref_exists` stay for ST-204 and ST-211 (RG-197-21).

## Second pass, on the fixes (`82b93cba..90a3e475`)

Same reviewer. Changes requested: 0 blocking, 3 major, 5 minor.

| # | Finding | Outcome |
|---|---|---|
| 1 | Opened by the B1 fix: after `back-sheet` then Light, the lock of the dropped skeleton refused honest work | Fixed: one lookup, `Chantier::handed_over`, for a validated phase still in the cycle |
| 2 | B1 still open for a skeleton validated by its own submit (`:auto`) and for old records | Fixed by the same lookup, which reads the hand-over; no commit refuses `code` |
| 3 | A sealed test found wrong after `code` can only be fixed by removing the implementation at `back-skeleton` | Older; limit and way out written in the contract and `tests-first-coder.md` |
| m1, m2 | One unreadable law, or an unreadable list of changed files, passed silently | Fixed: refused. No test: neither read can be made to fail alone in the harness |
| m3 | `lib.rs`, `mod.rs` and tests must be in the plan when the story cites a rule | As decided in ST-163; written in the contract |
| m4 | A dropped `da` was still given to read | Fixed, tested |
| m5 | The drill ended on "passed" with a stale backup | Fixed: the last line says it is not a go |

These last fixes were not reviewed again.
