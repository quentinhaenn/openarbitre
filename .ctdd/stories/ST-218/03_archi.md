# ST-218 architecture

One type and one function in `crates/cli/tests/support/mod.rs`:

```
pub struct Tmp(PathBuf);        // Deref<Target=Path>, AsRef<Path>, Drop = let _ = remove_dir_all
pub fn tmp(tag: &str) -> Tmp    // create_dir under CARGO_TARGET_TMPDIR, retry on AlreadyExists
```

Choices:

- **Own 10 lines, no `tempfile`.** `tempfile` is not a dependency of the workspace (checked in the `Cargo.toml` files); a new dependency is a foundation amendment. `tempfile::TempDir` would also create names we do not control.
- **`Deref<Target = Path>` and not `Deref<Target = PathBuf>`.** Same call-site ergonomics, a smaller surface, no `&mut PathBuf` pushing the guard's path somewhere else. `&Tmp` coerces to `&Path`, the type every helper (`cmd(home: &Path, ..)`) already takes.
- **`CARGO_TARGET_TMPDIR` as the root.** Cargo sets it for integration tests (compile time and run time), creates it, and never empties it. Leftovers from a killed run stay inside `target/` and go with `cargo clean`. It is not set for unit tests in `src/`, which do not use this helper. No fallback to `temp_dir()`: two roots would double the cases. Pilot point P-1 below.
- **Path length.** `target/tmp/anvil-st03-..` is longer than `/tmp/..`; no test binds a Unix socket (checked), so the 104-byte `sun_path` limit does not apply. A test that later does must use a short path of its own.
- **Why not a `Drop` plus a sweep of old names at start.** A sweep deletes what it did not create (another session's live directory). Forbidden by RG-ST218-5.
- **Drop order.** Rust drops locals in reverse declaration order: a `Tmp` declared before a `Child` outlives it. T-3 checks that each spawned child is waited or killed before the end of its test, or declared after the guard.

Pilot points: **P-1** root is `CARGO_TARGET_TMPDIR` alone (the decision says "may serve as an extra root"; this plan makes it the only root). **P-2** no `into_path`/`keep` escape hatch. Both answered by the pilot's signature of `amendment.md`, or reversed there.
