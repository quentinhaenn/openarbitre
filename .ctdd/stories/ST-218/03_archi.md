# ST-218 architecture (amended by I-1 to I-7)

One type and one function in `crates/cli/tests/support/mod.rs`, plus one detector script:

```
#[derive(Debug)]
pub struct Tmp(PathBuf);              // Deref<Target=Path>, AsRef<Path>, Drop = let _ = remove_dir_all
pub fn tmp_guard(tag: &str) -> Tmp    // create_dir under the root, retry on AlreadyExists
scripts/check-tmp-guard.sh            // lists dangerous tmp sites (RG-ST218-11)
```

`tmp_guard` is renamed `tmp` by the last PR, which deletes the leaking `tmp()` (so each PR compiles; see `04_plan.md`).

Choices:

- **Own 10 lines, no `tempfile`.** Not a workspace dependency; a new one is a foundation amendment. `tempfile::TempDir` would also create names we do not control.
- **`Deref<Target = Path>` and not `Deref<Target = PathBuf>`.** Same ergonomics, smaller surface. `&Tmp` coerces to `&Path`, the type every helper (`cmd(home: &Path, ..)`) takes. Cost, found by the DA (I-1): `tmp(tag).join(..)` and `.canonicalize()` compile and return a `PathBuf`, the guard dying at the end of the statement. The compiler is therefore not a safety net; the detector is.
- **Root: system temp dir by default, `CARGO_TARGET_TMPDIR` opt-in (I-3, I-4).** The pilot wrote "racine complémentaire". `CARGO_TARGET_TMPDIR` is inside a git checkout, which changes `diff.rs:197` and `ctdd/src/rt.rs:82`, and spreads leftovers over several `target*/tmp` that the coordinator's sweep never visits. So the default does not change, and the extra root is selected by `ANVIL_TEST_TMP=target` (one `if`, no second code path beyond the root choice). See RG-ST218-6.
- **Path length.** Unchanged under the default root. Under the opt-in root `target/tmp/..` is longer; no test binds a Unix socket (checked).
- **Why not a `Drop` plus a sweep of old names at start.** A sweep deletes what it did not create (another session's live directory). Forbidden by RG-ST218-5.
- **Drop order.** Locals drop in reverse declaration order, and struct fields in declaration order: a guard field is declared LAST in a fixture struct, a guard local is declared before a `Child`/`Server`. T-3 checks each spawn.
- **Frozen lines.** The helper, `conformance.rs` `fresh`/`copy` signatures and `support/agents.rs` are test tooling under `CONTRIBUTING.md` "Frozen contract"; `Env` is not touched. Exact lines in `amendment.md`.

Pilot points: **P-1** (replaced) default root `temp_dir()`, `CARGO_TARGET_TMPDIR` opt-in only; **P-2** no `into_path`/`keep` escape hatch; **P-3** the `conformance.rs` and `support/agents.rs` signature changes; **P-4** size L and the PR split. Arbitrations with recommendations in `05_da_review.md`, "Disposition".
