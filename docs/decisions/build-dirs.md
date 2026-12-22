# Decision: one build folder per worktree, with a size limit (ST-229)

- Date: 2026-12-22 · Status: **accepted in principle** by the pilot ("Oui à ST-229, avec propriété exclusive des artefacts par worktree et budget disque explicite."); the numbers and the text of `AGENTS.md` D and E wait for his answer · Builds on `session-resource-lifecycle.md` ("Build directories", Q-4) and `test-temp.md` (the runner).

## The defect

Two worktrees, one function body apart, sources older than the first build, one shared `CARGO_TARGET_DIR`: the tests of the wrong worktree **passed**, with `cargo test` and with nextest. Cargo compares dates and takes the other worktree's program as fresh. The test `test_a_worktree_never_tests_what_another_one_built` reproduces it; it failed before this decision.

## Decision

1. **Each worktree builds in its own `target/`**, and nobody sets `CARGO_TARGET_DIR`. No slot, no claim file: a slot could change hands only after a purge, so its next build would be as cold as in a new folder. `git worktree remove` takes the folder away.
2. **The test runner refuses a program built outside its worktree** (`scripts/test-tmp.pl`): the nearest parent folder with a `.git` must be the same for the program and for the crate. The message says what to do.
3. **Size limit: 10 GB per `target/`** (provisional). Above it, or when the disk has less than 15 GB free, `scripts/build-budget.pl` removes, in that worktree's own folder only, the incremental folders, then the oldest builds that a newer build of the same crate has replaced and that no test run has used for 3 hours, until the size is under the limit. The last build of each crate always stays. If that is not enough, nothing more is removed and the run goes on: a line asks for `cargo clean`.
4. **Smaller builds**: `debug = "line-tables-only"` (a backtrace keeps names and lines; a debugger no longer shows variables) and `incremental = false` for everybody.
5. **sccache**: not now, nothing measured asks for it.

## When the size is checked

At most once an hour per folder, and only when nextest starts a test: it has listed all its programs by then, and the runner has dated each of them as used. Plain `cargo test` does not say which programs it is still going to run, so nothing is removed in the hour after it starts one (`law.verify` works that way). Nothing is removed while cargo builds there (its own lock, `debug/.cargo-lock`). If a removed build is needed again, cargo builds it again.

## Measured (2026-12-22)

| Build folder, before | `target` | `target-a` | `target-b` | `target-c` | `target-d` |
|---|---|---|---|---|---|
| Whole folder, GB | 14.0 | 16.4 | 9.5 | 20.5 | 14.6 |
| `debug/incremental`, GB | 2.2 | 6.0 | 1.8 | 10 | 6.0 |

- Object files, which hold the debug information, were 54 to 68 % of `debug/deps`.
- Keeping only the 4 newest builds of each crate would still leave 8 to 13 GB: removing old builds is not enough alone, hence point 4.
- With point 4, from an empty folder, `anvil` and one integration test with all their dependencies: 0.97 GB, 69 s.
- Whole workspace: **not measured yet**.
- `syspolicyd` (the macOS check of new programs): about 350 % of a core in one reading out of three during that build. macOS protections stay as they are.
- Spotlight lists no file under `~/Perso`: excluding build folders would gain nothing.

## Moving away from the shared folders

`target-d` was deleted on 2026-12-22, on the pilot's yes. `target-a`, `target-b` (except `target-b/git245`, which stays) and `target-c` can go once no session builds there; each session then starts with one cold build in its own `target/`. `target/` of the main checkout stays: it holds the signed release binary. No agent deletes them without the pilot's yes.

## Tried and not kept

Cargo's `build.build-dir` with `{workspace-path-hash}` isolates the libraries, but a test keeps the path of the program it starts (`CARGO_BIN_EXE_*`): after a change of `CARGO_TARGET_DIR`, a test of the wrong worktree started the other's program and passed. `-Z checksum-freshness` would remove the cause; it is still unstable (cargo 1.99.1).

## Limits

- The runner sees tests only. `cargo clippy`, `cargo build` and `cargo run` in a foreign folder are not refused. If a worktree builds in the folder of another one, the owner can then test the wrong code (tried: it happens).
- A crate copied to a folder with no `.git` above it is refused nowhere: both sides are empty. The tests that build throwaway copies work that way.
- Between the end of a `cargo test` build and its first test, a nextest run in the same folder could remove an old program about to run. That run fails, and passes when started again.
- Release builds are counted in the size and never removed.
- Disk: every active worktree has its own folder. The number of sessions that build at once is the real limit.
