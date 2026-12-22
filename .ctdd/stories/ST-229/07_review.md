# ST-229: review (phase 8) and simulation

Independent reviewer: one Opus agent that wrote none of the code, 2026-12-22, with throwaway crates. Decision: `docs/decisions/build-dirs.md`.

## First version (`309eaad1`): go with amendments, then dropped in part

It removed "replaced" builds by itself. The review showed that builds of one crate name are often all in use (library, program, tests, clippy), that its messages were never visible, and that no test proved the removal was called. The removal was dropped for a refusal.

## Second version (`dc582ff4`): go with amendments

| Finding | Outcome |
|---|---|
| the size test passed only when the temp folder's path has no link | fixed, tried with the system's own temp folder |
| a relative `CARGO_TARGET_DIR` refused doctests by mistake | fixed: only an absolute one is judged; test added |
| foreign doctests pass with `--target-dir` | written in the limits |
| `du` missing or failing: the size was not checked, without a word | fixed: refused, with a message; test added |
| with `--target <triple>`, the advised `cargo clean --profile dev` leaves the folder | accepted: nothing here builds that way |
| no test noticed if only `CARGO_TARGET_DIR` was judged, never the program | fixed: the test uses `--target-dir` too |
| three false sentences in the record | corrected |

Wrong cases of the final code, all caught: never refuses; only the variable judged; doctest not judged; relative variable judged; limit of 80 GB; limit off by one; stamp kept after a refusal; measured in every phase; never measured again; always measured; `du` that fails accepted. The amendments were not read again by the reviewer.

## Simulation of an automatic release (2026-12-22, 22:42), read only, nothing removed

Conditions: merged PR whose head contains the worktree's commit, clean tree, no process inside, no open file, cargo's lock free, one owner. Unknown means kept.

| What | Size | Verdict |
|---|---|---|
| `target-a` | 13.9 GB | kept: shared, no provable owner; test programs running |
| `target-b` | 10.3 GB | kept: shared, no provable owner; files open; holds `git245` |
| `target-c` | 21.7 GB | kept: shared, no provable owner |
| `target` of the main checkout | 0.7 GB | kept, always: signed release, the service runs from it |
| 2 worktrees with a build | 1.0 GB | kept: work in progress |
| 41 worktrees without a build | 0 | kept: 17 without a PR, 13 with an open one, 6 without a branch, 3 with a closed PR, 2 with commits after the merge |
| 3 worktrees without a build | 0 (0.3 GB whole) | passed every check |
| temp folders of the background jobs | 5.8 GB | kept: the end of a job is not proven |

**Two of the three that passed were in use**, by sessions whose process has its working directory elsewhere. Recoverable by an automatic rule today: nothing.

## Not checked

Linux. A whole-workspace build with these settings (its number is still to come).
