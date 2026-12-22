# Test temp folders (ST-228)

Decided 2026-12-22 (approach validated by the pilot).

**Every test program runs through `scripts/test-tmp.pl`**, declared as Cargo's runner in `.cargo/config.toml`. `cargo test` and `cargo nextest` both use it, with nothing to type. It creates `$TMPDIR/anvil-tests/<pid>-<n>`, gives it to the program as `TMPDIR`, and removes it at the end.

## Why

- About 120 calls create temp folders, in 91 files. A guard in each (ST-218) is a large change, and removes nothing when a test is killed or aborts.
- One place for all worktrees: the next run, from any of them, removes what a killed run left, even if its worktree is gone.
- Outside any repository: some tests check what happens there.

## How it knows that a folder is free

The runner holds a lock (`flock`) on the folder, and the test program and its children inherit it. The system releases it when the last of them ends. So a process number that is used again, or a runner killed alone, never makes a live folder look free. A folder that is locked, cannot be opened, or has another kind of name is kept.

Recovery of killed runs happens when a run starts: while nextest lists its tests, or at each program of a plain `cargo test`. The end of a test only touches its own folder.

## Why perl

A shell cannot hold such a lock on macOS, and it delays signals until its command ends. A compiled runner would have to be built before the first test. Perl is on macOS and on the Linux images of GitHub. Cost: 11 to 15 ms per test, the same beside 300 other folders (measured 2026-12-22 on a throwaway crate, machine under load).

## Limits

- **macOS removes the `DYLD_*` variables** when it starts a system program such as perl. nextest keeps a copy, which the runner gives back. Plain `cargo test` and `cargo run` do not get them. No test program or binary of this repository needs one (checked with `otool -L` on 113 programs).
- After a killed run, its folder stays until the next run.
- A child that closes the files it inherits (Node does) does not hold the lock. Its folder can go when its test ends.
- A documentation test keeps the temp folder of the user.
- Cargo also reads the `.cargo/config.toml` of parent folders: a worktree under `.claude/worktrees/` uses the runner of the main checkout until its own branch has it.
