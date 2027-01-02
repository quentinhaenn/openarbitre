# Decision: one build folder per worktree, with a size limit (ST-229)

- Amended 2026-12-28 (ST-247, **accepted** by the pilot): incremental compilation is on and the limit goes from 8 to 10 GB, see "Incremental, measured again".
- Date: 2026-12-22 · Status: **accepted in principle** by the pilot ("Oui à ST-229, avec propriété exclusive des artefacts par worktree et budget disque explicite."); the numbers and the text of `AGENTS.md` D and E wait for his answer · Review: independent Opus, on the first version, see "Tried and not kept" · Builds on `session-resource-lifecycle.md` ("Build directories", Q-4) and `test-temp.md` (the runner).

## The defect

Two worktrees, one function body apart, sources older than the first build, one shared `CARGO_TARGET_DIR`: the tests of the wrong worktree **passed**, with `cargo test` and with nextest. Cargo compares dates and takes the other worktree's program as fresh. The test `test_a_worktree_never_tests_what_another_one_built` reproduces it; it failed before this decision.

## Decision

1. **Each worktree builds in its own `target/`**, and nobody sets `CARGO_TARGET_DIR`. No slot, no claim file: a slot could change hands only after a purge, so its next build would be as cold as in a new folder. `git worktree remove` takes the folder away.
2. **The test runner refuses a program built outside its worktree** (`scripts/test-tmp.pl`): the nearest parent folder with a `.git` must be the same for the program and for the crate. For a doctest, which cargo builds in a temp folder, `CARGO_TARGET_DIR` is judged when it is an absolute path. The message says what to do.
3. **Limit: 10 GB for `target/debug`** (8 GB until ST-247). Above it, nextest does not start: the message asks to remove `target/debug/incremental`, which causes no build, or for `cargo clean --profile dev`; both keep the signed release binary. The size is read at most once an hour, when nextest lists its tests. Plain `cargo test` (`law.verify`) is never stopped.
4. **At most 6 worktrees hold a `target/`**, besides the main checkout.
5. **Smaller builds**: `debug = "line-tables-only"` (a backtrace keeps names and lines; a debugger no longer shows variables) and one test program per crate (`test-programs.md`). `incremental` was `false` until ST-247.
6. **sccache**: not now, nothing measured asks for it.

## The total

(6 + 1) x 10 GB = 70 GB planned (56 GB with the first limit, which the rest of this paragraph uses). It is not a hard maximum: only nextest is stopped, at most once an hour and after the build; clippy and `cargo test` never are, and `target/release` is not counted. On 2026-12-22 at 22:31 the disk had 50 GB free, and the three shared folders held 44.6 GB. Without them, 38 GB would stay free with every folder at its limit; nine worktrees would leave 14 GB. Nothing enforces the number of worktrees: the orchestrator counts them.

## Who releases a build folder

**One mechanism**: the release pass of `session-resource-lifecycle.md`, a story after R6. It removes a finished work item's copy, and `target/` with it. This decision gives it what it needs: a `target/` with one owner, and a lock to hold during a removal (`target/debug/.cargo-lock`, cargo's own). A script that cleaned at each deployment was written and dropped (pilot, 2026-12-22): it would have been a second mechanism, and neither a deployment nor an hour without a build proves that a work item is finished.

**The reconciliation tick gives back the folder of the copies Anvil created** (RG-254-24): `<copy>/target` goes when the session has handed its phase over, or its run has ended, it is stopped and it may not be continued, no run of this session works in the copy (other sessions of the item have their own copies) and git ignores `target`. A stopped session that still holds the current attempt of its item and has not handed it over keeps its folder, because it may be continued. Each removal is decided under the session lock on a record read again: the folder is moved to `<data>/trash`, the lock is given back, then the trash is deleted, so a crash leaves only trash, emptied at the next tick. Only the folder goes; the copy, its branch and its files stay. This is the one exception to the "one mechanism" rule above, limited to those copies.

**The gap: worktrees made outside Anvil**, those of the `claude --bg` sessions. They are not under `<data>/worktrees`, so the pass never touches them. The look of the folder proves nothing. In the simulation of 2026-12-22 (`.ctdd/stories/ST-229/07_review.md`), three worktrees were merged, clean, with no process inside and no open file; **two of the three were in use**, by sessions whose process has its working directory elsewhere. It is the gap the amendment of `session-resource-lifecycle.md` names.

**Proposal for that story, not built.** The proof comes from the session, never from the folder: at launch, the work item records the worktree's path, its branch and the session. The pass then has the owner (that record, and `git worktree list`), the final state (the work item's) and the inactivity (the session has ended). An idle session has not ended. Without the record, the worktree is kept.

Until then a worktree made outside Anvil is cleaned by hand, one at a time, after a look.

## Measured (2026-12-22)

| Build folder, before | `target` | `target-a` | `target-b` | `target-c` | `target-d` |
|---|---|---|---|---|---|
| Whole folder, GB | 14.0 | 16.4 | 9.5 | 20.5 | 14.6 |
| `debug/incremental`, GB | 2.2 | 6.0 | 1.8 | 10 | 6.0 |

- Object files, which hold the debug information, were 54 to 68 % of `debug/deps`.
- With point 5, from an empty folder, `anvil` and one integration test with all their dependencies: 0.97 GB, 69 s.
- Whole workspace (2026-12-23, `main` at `f53a661a` merged in): all the test programs, 3.0 GB; with clippy on all targets, 3.1 GB. The limit, then 8 GB, leaves about 5 GB for the builds later edits replace. The folder already held 1 GB of dependencies, so its 47 s are not the time of a cold build.
- `syspolicyd` (the macOS check of new programs): about 350 % of a core in one reading out of three during that build. macOS protections stay as they are.
- Spotlight lists no file under `~/Perso`: excluding build folders would gain nothing.

## Moving away from the shared folders

`target-d` was deleted on 2026-12-22, on the pilot's yes. `target-a`, `target-b` (except `target-b/git245`, which stays) and `target-c` can go once no session builds there; each session then starts with one cold build. No agent deletes them without the pilot's yes.

Git ignored only `/target`, so every action that indexes the repository also walked the shared folders. `/target` covers a worktree's own folder and everything this decision writes.

## Tried and not kept

**Removing replaced builds automatically.** Written, then dropped after its review: builds that share a crate's name are often all in use (library, program, tests, clippy, feature sets), so the oldest were not useless; plain `cargo test` never says what it will still run; and the message was invisible inside a passing test. A cold build costs less than those rules.

Cargo's `build.build-dir` with `{workspace-path-hash}` isolates the libraries, but a test keeps the path of the program it starts (`CARGO_BIN_EXE_*`): after a change of `CARGO_TARGET_DIR`, a test of the wrong worktree started the other's program and passed. `-Z checksum-freshness` would remove the cause; it is still unstable (cargo 1.99.1).

## Limits

- Not refused in a foreign folder: `cargo clippy`, `cargo build`, and doctests or `cargo run` when the folder comes from `--target-dir` or a relative path. If a worktree builds in the folder of another one, the owner can then test the wrong code (tried: it happens).
- `cargo run` with an absolute `CARGO_TARGET_DIR` outside the worktree is refused too.
- `law.verify` with a `target_dir` or a `CARGO_TARGET_DIR` outside the repository is refused on a checkout that has this runner; it then says that no test ran.
- Commands that build a throwaway repository into our `target/` do not read our settings: they can bring back incremental folders. The limit counts them.
- Several listings at once: only the first measures. The folder can pass the limit during the hour that follows.

## Incremental, measured again (2026-12-28, ST-247)

One clone, one configuration at a time, no other build on the machine; seconds of wall time. "Separate" is `main` at `dec65256`, "grouped" is `test-programs.md`. An edit adds a public function; the shared type is `Value` of `anvil-core`, whose alignment changes.

| | separate, off (before) | separate, on | grouped, off | **grouped, on** |
|---|---|---|---|---|
| Cold build of `anvil` | 17.8 | 19.0 | 19.2 | 23.8 |
| Then all test programs | 34.9 | 45.8 | 32.1 | 40.6 |
| `anvil` after an edit in `core` | 12.3 | 3.1 | 13.4 | **4.1** |
| `anvil` after an edit in `wiring` | 6.0 | 1.9 | 6.4 | **1.7** |
| `anvil` after a change of the shared type | 12.3 | 14.2 | 13.3 | **12.9** |
| All test programs after an edit in `core` | 34.0 | 13.3 | 26.6 | **9.7** |
| All test programs after the shared type | 32.8 | 40.0 | 27.6 | **29.8** |
| Tests of `anvil` after an edit in `wiring` | 13.0 | 3.0 | 14.0 | **2.6** |
| Tests of `anvil-diff` after an edit in its source | 14.6 | 6.2 | 14.3 | **2.5** |
| Tests of `anvil-diff` after an edit in one test file | 0.5 | 0.4 | 6.6 | **0.9** |
| Programs linked after an edit in `core` | 233 | 233 | 75 | **75** |
| Time in the linker for them, added up | 27.2 | 27.0 | 8.6 | **8.7** |
| nextest, one test of `anvil-diff`: list and run | 2.2 | refused, over 8 GB | 0.8 | **1.6** |
| Highest memory of the compilers and linkers, GB | 3.1 | 3.4 | 3.7 | **3.4** |
| `target` after all test programs, GB | 2.9 | 5.6 | 2.0 | **4.2** |
| `target` after edits, with `--workspace` and two `-p` builds, GB | 4.5 | 11.2 | 2.9 | **8.6** |
| of which `deps` / `incremental` | 4.4 / 0 | 4.3 / 8.3 | 2.8 / 0 | **2.9 / 6.7** |

- **Neither works alone.** Incremental with separate programs passes 10 GB in ordinary use. Grouping without incremental makes an edit of one test file 14 times slower.
- **A changed shared type gains nothing**: everything that uses it is compiled again.
- **What fills the folder is the number of feature sets.** `--workspace` and each `-p <crate>` resolve other features, so each keeps its own copies. More edits on the same command add little.
- **Removing `target/debug/incremental` builds nothing again** (0.1 s, 4 GB left); the next edit costs one ordinary build (15.5 s for the tests of `anvil`), the one after is fast again (2.5 s).
- `law.verify`: same 14 verdicts and case counts on both sides; its folder goes from 1.7 to 2.6 GB.
- Memory is the sum read every 0.25 s: a short peak can be missed. One run per cell: differences under 2 s mean nothing.

**Cost for several worktrees**, `target/debug` and `target/law-verify` together: 4 to 11 GB each, against 3 to 6 GB before. Three active worktrees: 12 to 34 GB (before: 9 to 19). Seven, the maximum of point 4: 29 to 78 GB (before: 20 to 43). The limit is now 10 GB (pilot, 2026-12-28), above the 8.6 GB of mixed use; the message names the cheap way out.

**To go back**: `incremental = false` in `.cargo/config.toml`, or `CARGO_INCREMENTAL=0` for one session.
