# Decision: one build folder per worktree, with a size limit (ST-229)

- Date: 2026-12-22 · Status: **accepted in principle** by the pilot ("Oui à ST-229, avec propriété exclusive des artefacts par worktree et budget disque explicite."); the numbers and the text of `AGENTS.md` D and E wait for his answer · Review: independent Opus, on the first version, see "Tried and not kept" · Builds on `session-resource-lifecycle.md` ("Build directories", Q-4) and `test-temp.md` (the runner).

## The defect

Two worktrees, one function body apart, sources older than the first build, one shared `CARGO_TARGET_DIR`: the tests of the wrong worktree **passed**, with `cargo test` and with nextest. Cargo compares dates and takes the other worktree's program as fresh. The test `test_a_worktree_never_tests_what_another_one_built` reproduces it; it failed before this decision.

## Decision

1. **Each worktree builds in its own `target/`**, and nobody sets `CARGO_TARGET_DIR`. No slot, no claim file: a slot could change hands only after a purge, so its next build would be as cold as in a new folder. `git worktree remove` takes the folder away.
2. **The test runner refuses a program built outside its worktree** (`scripts/test-tmp.pl`): the nearest parent folder with a `.git` must be the same for the program and for the crate. For a doctest, which cargo builds in a temp folder, `CARGO_TARGET_DIR` is judged when it is an absolute path. The message says what to do.
3. **Limit: 8 GB for `target/debug`.** Above it, nextest does not start: the message asks for `cargo clean --profile dev`, which keeps the signed release binary. The size is read at most once an hour, when nextest lists its tests. Plain `cargo test` (`law.verify`) is never stopped.
4. **At most 6 worktrees hold a `target/`**, besides the main checkout.
5. **Smaller builds**: `debug = "line-tables-only"` (a backtrace keeps names and lines; a debugger no longer shows variables) and `incremental = false` for everybody.
6. **sccache**: not now, nothing measured asks for it.

## The total

(6 + 1) x 8 GB = 56 GB planned. It is not a hard maximum: only nextest is stopped, at most once an hour and after the build; clippy and `cargo test` never are, and `target/release` is not counted. On 2026-12-22 at 22:31 the disk had 50 GB free, and the three shared folders held 44.6 GB. Without them, 38 GB would stay free with every folder at its limit; nine worktrees would leave 14 GB. Nothing enforces the number of worktrees: the orchestrator counts them.

## Who releases a build folder

**One mechanism**: the release pass of `session-resource-lifecycle.md`, a story after R6. It removes a finished work item's copy, and `target/` with it. This decision gives it what it needs: a `target/` with one owner, and a lock to hold during a removal (`target/debug/.cargo-lock`, cargo's own). A script that cleaned at each deployment was written and dropped (pilot, 2026-12-22): it would have been a second mechanism, and neither a deployment nor an hour without a build proves that a work item is finished.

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
- Whole workspace (2026-12-23, `main` at `f53a661a` merged in): all the test programs, 3.0 GB; with clippy on all targets, 3.1 GB. The 8 GB limit leaves about 5 GB for the builds later edits replace. The folder already held 1 GB of dependencies, so its 47 s are not the time of a cold build.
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
