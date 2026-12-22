# ST-228: review (phase 8)

Independent reviewer: one Opus agent that wrote none of the code, 2026-12-22, two passes in its own worktree, with throwaway commands and one throwaway crate. **Verdict after the second pass: runner go; journeys go with amendments** (folded in PR 2).

## Runner, first pass (`78c5ea03`)

| # | Severity | Finding | Outcome |
|---|---|---|---|
| 1 | major | a cancel in the first milliseconds was lost, and the command ran to its end (46 of 1,600) | fixed: signals wait until there is a command; 0 of 1,600 at the second pass |
| 2 | medium | a test could be given the folder, and the files, of a dead run | fixed: a folder that exists is never taken |
| 3 | medium | `chmod` could change a file outside, through a hard link | fixed: only folders are changed |
| 4 | low | a recovery could take a folder whose name was just used again | fixed: the locked folder is compared with the named one. No test: it needs a pause inside the runner; the reviewer tried it that way |
| 5 | low | `rm` entered a volume mounted in the folder | fixed; tried by the reviewer, no test |
| 6 | medium | the signal test was not stable (7 of 60) | fixed: the cause was the shell it started |
| 7 | low | folders were made without end when none could be used | fixed: 100 at most, then a message |
| 8 | low | limits missing from the record | added |

After the full run, the lead added a wait of 2 seconds at most for a child that is closing. The reviewer read and tried it at the second pass.

## Second pass (`82cfa0dd`)

All eight closed. One new low point: a signal during the removal went to a process number that no longer existed. Fixed after the pass, not read again.

## After the review: the root folder (asked by the pilot on the PR)

The runner now checks that the root is its own before anything else (AC-3b), with five tests, seen failing first. Third pass of the reviewer (`7f892d2f`): **go**, three low remarks. Two are limits in the record; the third (a private folder of the user that already has the sticky bit passes as ours) comes with the mark and is accepted. 2,400 first launches at once: no failure, nothing left.

After that pass, two defects of the runner's own tests were fixed (the runner did not change): the signal test failed when the tests were started by a job that ignores SIGINT, and the cargo test used one fixed folder, so two runs in one worktree removed each other's. One error seen once before these fixes was not recorded in detail and did not come back; its cause is not established. These two fixes were not read by the reviewer.

Ponytail: nothing to cut.

## Not checked

Linux.
