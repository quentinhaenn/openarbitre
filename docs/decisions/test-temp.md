# Test temp folders (ST-228)

Decided 2026-12-22 (approach validated by the pilot).

**Every test program runs through `scripts/test-tmp.pl`**, declared as Cargo's runner in `.cargo/config.toml`. `cargo test` and `cargo nextest` both use it, with nothing to type. It creates `$TMPDIR/anvil-tests/<pid>-<n>`, gives it to the program as `TMPDIR`, and removes it at the end.

## Why

- About 120 calls create temp folders, in 91 files. A guard in each (ST-218) is a large change, and removes nothing when a test is killed or aborts.
- One place for all worktrees: the next run, from any of them, removes what a killed run left, even if its worktree is gone.
- Outside any repository: some tests check what happens there.

## How it knows that a folder is free

The runner holds a lock (`flock`) on the folder, and the test program and its children inherit it. The system releases it when the last of them ends. So a process number that is used again, or a runner killed alone, never makes a live folder look free. A folder that is locked, cannot be opened, or has another kind of name is kept. At the end of a test the runner waits 2 seconds at most for a child that is closing; after that the folder is left to the next run.

Recovery of killed runs happens when a run starts: while nextest lists its tests, or at each program of a plain `cargo test`. The end of a test only touches its own folder.

## When the root is not ours

`anvil-tests` is used only if it is a real folder, owned by the user, private, and marked by the sticky bit, which the runner sets before the folder gets its name. A link, a folder others can open, or a folder made by something else, even empty: the runner refuses to start the test, says why, and removes nothing. The mark is a mode and not a file, because macOS deletes files older than 3 days in this place every night.

## Why perl

A shell cannot hold such a lock on macOS, and it delays signals until its command ends. A compiled runner would have to be built before the first test. Perl is on macOS and on the Linux images of GitHub. Cost: about 15 to 20 ms per test, the same beside 300 other folders (measured 2026-12-22 on a throwaway crate, machine under load).

## Browser journeys

A journey of `crates/web/ui/render/` starts itself again under the same runner. Chrome is a separate matter: left to quit by itself it can take more than 12 seconds (5 of 15 trials). A small shell waits for the journey to end, killed or not, then kills every process that uses its profile (0.8 s at most in 15 trials). On macOS Chrome ignores `TMPDIR` and copies itself at each start: the journey sets `MAC_CHROMIUM_TMPDIR` and turns the copy off. Captures go to `target/render/<journey>/`, replaced at each run.

## Limits

- **macOS removes the `DYLD_*` variables** when it starts a system program such as perl. nextest keeps a copy, which the runner gives back. Plain `cargo test` and `cargo run` do not get them. No test program or binary of this repository needs one (checked with `otool -L` on 113 programs).
- After a killed run, its folder stays until the next run. So does the folder of a test whose child lives on.
- A child that closes the files it inherits does not hold the lock: its folder can go when its test ends, even if it still runs. Node and Python's `subprocess` start their children that way. A script can hand it over: the number of the lock's file is in `ANVIL_TEST_LOCK` (the journeys give it to Chrome).
- A folder that cannot be removed (a file locked by `chflags`, for instance) delays its test by 2 to 4 seconds, and stays. Nothing is printed.
- A `TMPDIR` that does not exist stops every test, with a message.
- A first launch that is killed can leave an empty `anvil-tests.<pid>` beside the root. It holds nothing and is not removed.
- The root is checked when a program starts. If other users can write its parent folder, and that folder has no sticky bit, one of them could replace the root just after. The temp folder of macOS and `/tmp` are not in that case.
- A volume mounted inside the folder is not entered, so that folder stays.
- A documentation test keeps the temp folder of the user.
- Cargo also reads the `.cargo/config.toml` of parent folders: a worktree under `.claude/worktrees/` uses the runner of the main checkout until its own branch has it.
