# ST-218 plan

PR split: this PR carries the plan only. The code PR follows after the pilot signs `amendment.md`: T-1, T-2, T-3 together (one helper change forces the migration of every call site in the same commit, or the tree does not compile).

## T-1 Guard and its tests (Full)

- Rules: RG-ST218-1 to 7, 9.
- Files: `crates/cli/tests/support/mod.rs` (the helper, lines in `amendment.md`), new `crates/cli/tests/tmp_guard.rs` (`mod support;`, as the other test files do).
- Reuse: `std::fs::remove_dir_all`, `std::panic::catch_unwind`, `AtomicUsize` already imported by `support/mod.rs`. No new dependency.
- Tests, red first (a skeleton `Tmp` whose `drop` does nothing): `removes_the_tree` (read-only files, nested), `removes_after_panic`, `does_not_follow_symlinks`, `never_deletes_a_preexisting_directory`, `names_are_unique_across_threads` (8 x 20), `drop_after_manual_removal_does_not_panic`, `a_run_leaves_no_directory_behind` (RG-ST218-9).
- **Why `a_run_leaves_no_directory_behind` can fail (wrong case, to run and report in the PR):** (a) `Drop` empty: the scan finds 30 entries named `anvil-st03-st218run-<pid>-*`; (b) `Drop` removing the parent's children of the same prefix only on success path (`if !thread::panicking()`): the panicking guard remains, the scan finds 1; (c) `tmp` ignoring `CARGO_TARGET_TMPDIR` and using `temp_dir()`: the scan of the root finds nothing and the test's first assertion (`root.join(name).starts_with(CARGO_TARGET_TMPDIR)` and `created > 0` counted live before the inner scope ends) fails. The count is taken live inside the scope (must equal 30) and after it (must equal 0), so an empty scan cannot pass.
- **Stability under parallel nextest:** one process per test, pid in the name, tag `st218run` used by this test only; the scan filters on `…-{own pid}-`, so no other test's directory can be counted. Under `cargo test` threads the other tests of the file use other tags. No global lock, no sleep.

## T-2 Call-site migration (Gen: test files only)

- Rules: RG-ST218-8, 10.
- Files: the 29 files of `crates/cli/tests/` listed by `grep -rln "tmp(" crates/cli/tests`; the compiler lists the sites that break (`PathBuf` expected). Known: `plan.rs:20`, `items.rs:22`, `agents_report.rs:16`, `conformance.rs:34` (guard held, helper returns `(Tmp, Options)`); `support/agents.rs:94`; `location.rs:79` (restore mode 0755 before the end of the test, so the guard can remove).
- Brief: change a type or add `&`/`.to_path_buf()`, nothing else; no assertion changes (`git diff` shows no `assert*` line changed). Mechanical: a fresh Haiku coder after T-1 is green.
- Check: `cargo nextest run -p anvil --all-features --status-level fail`, then `ls target/tmp | grep -c anvil-st03` is 0.

## T-3 Child audit (review, Gen)

- Rules: RG-ST218-7, 10 (last item).
- Files: `serve.rs`, `status_line.rs`, `agents_chantier.rs`, `agents_exec.rs`, `support/agents.rs`.
- For each spawn: the child is waited or killed before the test ends, or the guard is declared before the child. A failure here is a flaky test, not a leak: fix in place (move a `kill`/`wait` or a `let`), no new mechanism.

## The frozen lines to present to the pilot (before / after)

Full text in `amendment.md` (also `docs/contract/ST-218.md`). Summary: 13 lines replaced in `support/mod.rs:40-51` by about 28 (struct, 3 impls, function).

## Checks before the code PR

`cargo fmt --check`; `cargo clippy -p anvil --all-targets --all-features -- -D warnings`; `cargo nextest run -p anvil --all-features --status-level fail`; `ls target/tmp` shows no `anvil-st03-*` afterwards; wrong cases (a), (b), (c) of T-1 tried and reported in the PR body. Mutation testing is suspended (sprint v4.1).
