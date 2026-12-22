# ST-228: tests leave nothing in the temp folder

Light cycle, size S. ST-218 and ST-219 are merged into this story. Approach validated by the pilot on 2026-12-22 (Cargo runner), with the conditions below.

## Need

Tests and browser journeys create folders in the system temp folder and do not remove them. On 2026-12-22 it held 573,635 entries and 45 GB. One run of the `anvil` crate left about 1.1 GB (measured by stream A). The disk filled up and test results became unreliable in every session. A normal test must never need a person to recover its disk space.

## Approach

One runner, `scripts/test-tmp.pl`, declared in `.cargo/config.toml`. Cargo and nextest start every test program through it. It gives the program a temp folder of its own (`TMPDIR`), and removes it at the end. This replaces the edits ST-218 planned at about 90 call sites, and the 13 helpers of ST-219. Nothing changes under `crates/cli/tests/support/`. Reasons and limits: `docs/decisions/test-temp.md`.

## Acceptance criteria

- **AC-1** After a normal run (`cargo nextest`, `cargo test`), passed, failed or crashed tests included, no folder is left.
- **AC-2** After a killed run, the next run removes what it left, from any worktree, even if the first one was deleted.
- **AC-3** A folder is removed only when no process holds it: a run in progress, a test whose runner was killed, a child that outlives its test, an unreadable or unknown folder are kept.
- **AC-3b** The root folder itself is used only if the runner made it (pilot, on the PR): foreign, not private or a link, it is refused and kept as it is.
- **AC-4** The end of a test touches its own folder only. Recovery runs when a run starts, not at each test: the cost of a test does not grow with the number of folders.
- **AC-5** `cargo run` is unchanged: the real `anvil` keeps the user's `TMPDIR`.
- **AC-6** Exit codes, signals, standard streams, Ctrl-C and nextest timeouts work as without the runner.
- **AC-7** The folder is outside any git repository, as before.
- **AC-8** A browser journey removes its Chrome profile on success, on failure and when killed, and its Chrome never outlives it. Captures go to a fixed place, replaced at each run.

## What is kept of ST-218 (PR #538, `story/st-218-tmp-guard`)

Its pull request can be closed: this story replaces it. Its rules, and where they hold now (tests in `scripts/lib/test_tmp_runner.py`):

| Rule of ST-218 | Here |
|---|---|
| 2, 3: the tree goes, read-only files included, after a panic too | tested, a crash included |
| 4: links are never followed | tested |
| 5: only what it created; an existing folder is never taken | tested |
| 7: a folder already removed changes nothing | tested |
| 10: a killed or interrupted run leaves its folders | no longer a limit: the next run removes them |
| 12: a check on a whole run | the count before and after, in the PR |
| 13: some tests must run outside a repository | every folder is outside; no list to keep |
| 1, 6, 8, 9, 11: the guard type, its root, the call sites, the detector | not needed |

The pilot's earlier choice of `CARGO_TARGET_TMPDIR` as the single root goes with the guard: that folder is inside the repository.

## Tasks

- **T-1** Runner, Cargo configuration, tests, decision record (AC-1 to AC-7). PR 1.
- **T-2** Browser journeys (AC-8). PR 2: a PR with the `ci-change` label may not touch `crates/`.

## Out of scope

Deleting what is already in the temp folder (the pilot's decision). Build directories (ST-229).
