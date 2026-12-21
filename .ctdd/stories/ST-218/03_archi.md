# ST-218 architecture (amended by I-1 to I-7)

One type and one function in `crates/cli/tests/support/mod.rs`, plus one detector script:

```
#[derive(Debug)]
pub struct Tmp(PathBuf);              // Deref<Target=Path>, AsRef<Path>, Drop = let _ = remove_dir_all
pub fn tmp_guard(tag: &str) -> Tmp    // under CARGO_TARGET_TMPDIR (temp_dir() if unset)
pub fn tmp_outside_repo(tag: &str) -> Tmp // under temp_dir(), panics if inside a repository (2 tests)
fn make(root, tag) -> Tmp             // create_dir, retry on AlreadyExists
scripts/check-tmp-guard.sh            // lists dangerous tmp sites (RG-ST218-11)
```

`tmp_guard` is renamed `tmp` by the last PR, which deletes the leaking `tmp()` (so each PR compiles; see `04_plan.md`).

Choices:

- **Own 10 lines, no `tempfile`.** Not a workspace dependency; a new one is a foundation amendment. `tempfile::TempDir` would also create names we do not control.
- **`Deref<Target = Path>` and not `Deref<Target = PathBuf>`.** Same ergonomics, smaller surface. `&Tmp` coerces to `&Path`, the type every helper (`cmd(home: &Path, ..)`) takes. Cost, found by the DA (I-1): `tmp(tag).join(..)` and `.canonicalize()` compile and return a `PathBuf`, the guard dying at the end of the statement. The compiler is therefore not a safety net; the detector is.
- **Root: `CARGO_TARGET_TMPDIR`, single (pilot, 2026-12-21).** Cargo never cleans it and a leftover stays in the checkout's `target/`. It is inside a git checkout, which changes `diff.rs:197` and the `.git/HEAD` garbage test of `agents_exec.rs:491`; the DA's I-3 and I-4 are resolved by listing those tests (`amendment.md` section 4) on a second constructor, `tmp_outside_repo` (system temp dir, same guard through `make`), not by changing the default root. Smallest mechanism: a second constructor, not a parameter (a parameter would put a bool or root at 90 call sites). Unset `CARGO_TARGET_TMPDIR` (unit tests, benches): `tmp_guard` falls back to `temp_dir()`, said in its doc line. Cost accepted: leftovers of an interrupted run are spread over `target*/tmp` (cleaned by `cargo clean`), not under the coordinator's `anvil-st03-*` sweep of the system temp dir.
- **Exclusion list cannot rot silently.** `scripts/tmp-outside-repo.txt`, detector rule (e), run-time ancestor check, and the in-repository step (RG-ST218-13).
- **Why not a `Drop` plus a sweep of old names at start.** A sweep deletes what it did not create (another session's live directory). Forbidden by RG-ST218-5.
- **Drop order.** Locals drop in reverse declaration order, and struct fields in declaration order: a guard field is declared LAST in a fixture struct, a guard local is declared before a `Child`/`Server`. T-3 checks each spawn.
- **Frozen lines.** The helper, `conformance.rs` `fresh`/`copy` signatures and `support/agents.rs` are test tooling under `CONTRIBUTING.md` "Frozen contract"; `Env` is not touched. Exact lines in `amendment.md`.

Pilot points: **P-1** (the pilot's single root `CARGO_TARGET_TMPDIR` + the explicit exclusions, for his final signature of the lines); **P-2** no `into_path`/`keep` escape hatch; **P-3** the `conformance.rs` and `support/agents.rs` signature changes; **P-4** size L and the PR split. Arbitrations with recommendations in `05_da_review.md`, "Disposition".
