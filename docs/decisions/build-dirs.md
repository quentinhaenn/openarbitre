# Decision: one build folder per worktree, with a size limit (ST-229)

- Date: 2026-12-22 · Status: **accepted in principle** by the pilot ("Oui à ST-229, avec propriété exclusive des artefacts par worktree et budget disque explicite."); the numbers and the text of `AGENTS.md` D and E wait for his answer · Review: independent Opus, on the first version, see "Tried and not kept" · Builds on `session-resource-lifecycle.md` ("Build directories", Q-4) and `test-temp.md` (the runner).

## The defect

Two worktrees, one function body apart, sources older than the first build, one shared `CARGO_TARGET_DIR`: the tests of the wrong worktree **passed**, with `cargo test` and with nextest. Cargo compares dates and takes the other worktree's program as fresh. The test `test_a_worktree_never_tests_what_another_one_built` reproduces it; it failed before this decision.

## Decision

1. **Each worktree builds in its own `target/`**, and nobody sets `CARGO_TARGET_DIR`. No slot, no claim file: a slot could change hands only after a purge, so its next build would be as cold as in a new folder. `git worktree remove` takes the folder away.
2. **The test runner refuses a program built outside its worktree** (`scripts/test-tmp.pl`): the nearest parent folder with a `.git` must be the same for the program and for the crate. For a doctest, which cargo builds in a temp folder, `CARGO_TARGET_DIR` is judged. The message says what to do.
3. **Limit: 8 GB for `target/debug`.** Above it, nextest does not start: the message asks for `cargo clean --profile dev`, which keeps the signed release binary. The size is read at most once an hour, when nextest lists its tests. Plain `cargo test` (`law.verify`) is never stopped.
4. **At most 6 worktrees hold a `target/`**, besides the main checkout.
5. **Smaller builds**: `debug = "line-tables-only"` (a backtrace keeps names and lines; a debugger no longer shows variables) and `incremental = false` for everybody.
6. **sccache**: not now, nothing measured asks for it.

## The total

(6 + 1) x 8 GB = 56 GB at worst. On 2026-12-22 at 22:31 the disk had 50 GB free, and the three shared folders held 44.6 GB. Without them, 38 GB would stay free even with every folder at its limit. Nine worktrees would leave 14 GB.

- **A session that ends runs `cargo clean --profile dev`** in its worktree. For a session that died, or an idle one when a seventh asks for a place, the orchestrator does it, after checking that no process uses the folder. `git worktree remove` does the same when the worktree goes.
- Nothing enforces the number of worktrees: the orchestrator counts them. An automatic release at the end of a work item belongs to `session-resource-lifecycle.md`.

## Measured (2026-12-22)

| Build folder, before | `target` | `target-a` | `target-b` | `target-c` | `target-d` |
|---|---|---|---|---|---|
| Whole folder, GB | 14.0 | 16.4 | 9.5 | 20.5 | 14.6 |
| `debug/incremental`, GB | 2.2 | 6.0 | 1.8 | 10 | 6.0 |

- Object files, which hold the debug information, were 54 to 68 % of `debug/deps`.
- With point 5, from an empty folder, `anvil` and one integration test with all their dependencies: 0.97 GB, 69 s.
- Whole workspace: **not measured yet**.
- `syspolicyd` (the macOS check of new programs): about 350 % of a core in one reading out of three during that build. macOS protections stay as they are.
- Spotlight lists no file under `~/Perso`: excluding build folders would gain nothing.

## Moving away from the shared folders

`target-d` was deleted on 2026-12-22, on the pilot's yes. `target-a`, `target-b` (except `target-b/git245`, which stays) and `target-c` can go once no session builds there; each session then starts with one cold build. No agent deletes them without the pilot's yes.

Git ignored only `/target`, so every action that indexes the repository also walked the shared folders. `/target` covers a worktree's own folder and everything this decision writes.

## Tried and not kept

**Removing replaced builds automatically.** Written, then dropped after its review: builds that share a crate's name are often all in use (library, program, tests, clippy, feature sets), so the oldest were not useless; plain `cargo test` never says what it will still run; and the message was invisible inside a passing test. A cold build of about a minute costs less than those rules.

Cargo's `build.build-dir` with `{workspace-path-hash}` isolates the libraries, but a test keeps the path of the program it starts (`CARGO_BIN_EXE_*`): after a change of `CARGO_TARGET_DIR`, a test of the wrong worktree started the other's program and passed. `-Z checksum-freshness` would remove the cause; it is still unstable (cargo 1.99.1).

## Limits

- The runner sees tests only. `cargo clippy` and `cargo build` in a foreign folder are not refused, nor is `cargo run` with `--target-dir`. If a worktree builds in the folder of another one, the owner can then test the wrong code (tried: it happens).
- `law.verify` with a `target_dir` or a `CARGO_TARGET_DIR` outside the repository is refused on a checkout that has this runner; it then says that no test ran.
- Commands that build a throwaway repository into our `target/` do not read our settings: they can bring back incremental folders. The limit counts them.
- Several listings at once: only the first measures. The folder can pass the limit during the hour that follows.
