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

## Browser journeys (PR 2)

Same reviewer, own worktree, on `bfc5680a`: **go with amendments**.

| Finding | Outcome |
|---|---|
| a folder name with special characters was read as a pattern: Chrome could stay | fixed: the name is escaped; the test uses such a name |
| Chrome's own temp files went to the system folder | fixed: `MAC_CHROMIUM_TMPDIR`; its copy of itself (`MacAppCodeSignClone`) is turned off |
| Chrome started before its watcher | fixed: the watcher starts first |
| captures of an earlier run stayed beside the new ones | fixed: cleared at each run |
| one failure of the "throws" case in 69 runs | explained after the review and fixed: Chrome, not dead yet, made its folder again 1 to 6 ms after the runner had removed it and ended. Chrome now holds the folder's lock too (`ANVIL_TEST_LOCK`), so the runner waits for its death. Before: 3 failures in 40 runs of the whole test, 3 in 60 of the two cases; after: 0 in 95 |

Second reading, by the same reviewer and without running anything (`ffba47f3`): the four fixes hold, **go with amendments**. Applied: `bar.mjs` and `needs.mjs`, which came with main, printed the path of a folder that is removed; the lock is in the decision record (with the runner's line, see "Two PRs"). Accepted: a journey started by another Node program already under the runner would get the number of a lock it does not have, without any message (nothing does this today); on a machine where Chrome takes over 2 s to die, the folder stays until the next run and the test fails; on Linux, an apostrophe in `TMPDIR` would keep the watcher from finding Chrome.

Wrong cases, all caught, tried before the lock was given to Chrome: no watcher (3 of 4 cases fail), name not escaped (3 of 4), Chrome's files elsewhere (4 of 4).

**A step that depended on chance.** In `lost-answer.mjs`, "the page is free while the reads hang" failed 2 times in 40: when the page had six reads waiting, they held all of Chrome's connections, and the next action could not leave. The stub now leaves only the reads that follow an action without an answer, four at most. Wrong case tried, a page that waits for its reads: the old and the new step fail on the same five actions of six (`runInWindow` passes in both: it does not go through the line that was changed). The second reading found that a page waiting only for the Touch ID window's state could pass: that read is held too now. A page that piles up reads until no connection is left is no longer caught here; it is the limit accepted in ST-214.

## Final checks (2026-12-22, evening), after the amendments of the second reading

On tree `e4161aba`: 26 tests of the runner; the six journeys (`lost-answer` 126 of 126); 32 render rules; leftovers 0 failures in 20; the step that depended on chance, 0 in 20; two wrong pages, each caught on 5 actions of 6; no Chrome and no folder left. Then `main` was merged (documents only) and the stub of `lost-answer.mjs` took its reserved actions from `crates/cli/tests/pilot_only/` instead of a copied list: same result for its 56 actions, `lost-answer` 126 of 126. Third reading, by another independent Opus agent and without starting a journey: the runner's line **go**; the journeys **go with amendments**, all applied (merge order, words of this file, two useless filters in the stub).

## Two PRs

A PR with the `ci-change` label may not touch `crates/`, so the line of the runner that gives the lock's number (`ANVIL_TEST_LOCK`) goes alone, with its own test. Until it is merged, the journeys work, but the runner can remove the folder before Chrome is dead, and Chrome makes it again: the leftovers test fails now and then (1 in 10 on this branch without the line), and `npm run render` then stops before its 32 rules. The runner's line is better merged first.

## Not checked

Linux.
