# ST-218 — Temporary directories of the CLI tests are deleted on drop (full cycle)

Full cycle: the helper `tmp()` in `crates/cli/tests/support/mod.rs` is frozen test tooling (`CONTRIBUTING.md`, "Frozen contract": test tooling under `crates/cli/tests/support/`; thawed during the engine-first rebuild, a change states itself and its migration in its PR) and the file is Full by omission (no `Gen`/`Std` entry; not in `scripts/full-paths.toml`). The pilot signs the changed lines (`amendment.md`, `docs/contract/ST-218.md`).

## Origin

Pilot decision 2026-12-21, point 5, option B: the helper returns a guard that deletes its directory on drop; pilot's words: "`CARGO_TARGET_TMPDIR` peut servir de racine complémentaire, Cargo ne nettoie pas son contenu" (an extra root, not the only one; Cargo does not clean its content, so the guard does). Amended by I-4: the quote was shortened before. Amended by the pilot's decision of 2026-12-21 (log #540): agreement in principle for `CARGO_TARGET_TMPDIR` as the SINGLE root of the integration tests concerned, with the `Tmp` guard; the tests that need to be outside a repository are excluded and listed (`amendment.md` section 4). Old leftovers (`arbitre-st03-*`, `anvil-st03-*`) are deleted by the coordinator by hand: out of scope.

## Need

Every run of the CLI acceptance tests leaves one directory per `tmp()` call in the system temp dir and never removes it. Nothing reads them afterwards. They accumulate without bound (90 call sites in 29 files (28 files plus `support/mod.rs`), each run), and the old pre-delete (`remove_dir_all` before create) only hides a pid reuse.

## What exists today (checked on `origin/main` `64b00687`)

- One leaking helper is the frozen one: `crates/cli/tests/support/mod.rs:41` `pub fn tmp(tag) -> PathBuf`, name `anvil-st03-{tag}-{pid}-{n}` under `std::env::temp_dir()`. `arbitre-st03-*` is the same helper before the rebrand (no code names it any more).
- About 90 calls (`grep -rn "tmp(" crates/cli/tests`, minus the definition) in 29 files under `crates/cli/tests/` (incl. `support/agents.rs`).
- Amended by I-1, I-15: 27 call sites chain on the temporary (`tmp(..).join(..)`, `.canonicalize()`), in 13 files (checked on `origin/main`: `mcp.rs` 8, `sandbox.rs` 5, `plan.rs` 2, `serve.rs` 2, `conformance.rs` 2, and one each in `agents_report`, `calendar`, `diff_excerpt`, `gate_repo_reads`, `items`, `pilot`, `repo_reads`, `signals`). With a guard the temporary dies at the end of the statement. The compiler does NOT flag them (`Deref<Target = Path>` returns a `PathBuf`). Worse, `crates/cli/src/store.rs:55` (`open`) runs `create_dir_all` on the store's parent: the binary rebuilds the deleted directory, the test passes, and the directory leaks with no guard. Further sites bind a guard in a helper and return a path or a struct without it (list in `04_plan.md` T-2).
- Other test helpers named `tmp` leak the same way under other prefixes and are not frozen: `crates/diff/tests/{hook,reads,base,git_floor,repo,checkout}.rs`, `eval_support/mod.rs`, `crates/sources/tests/{forge,git_setup,fingerprints,git}.rs`, `crates/cli/src/store.rs`, `crates/cli/src/wiring/pulls_tests.rs`; about 80 files use `temp_dir()` in all. They cannot share the CLI support module (a crate's tests do not depend on another's). Out of scope here; see the follow-up below.
- Spawned children under a `tmp()` home (amended by I-8, I-15): `serve.rs` (also 798), `status_line.rs`, `agents_chantier.rs`, `agents_exec.rs`, `agents_report.rs:261`, `agents_deposit.rs:147`, `calendar.rs:466`, `support/agents.rs`, `support/surfaces/mcp.rs:33`.
- One test makes a directory read-only (`location.rs:79`, mode 0555, restored to 0755 at line 88 before the assertions (I-11)); several make symlinks (`serve.rs:166`, `project.rs:190`, `sandbox.rs:281`). No test uses a Unix socket.

## Acceptance criteria

- AC-1 A test that calls `tmp(tag)` leaves no directory behind when it ends, passing or failing by panic (RG-ST218-2, 3), including the 27 chained sites (RG-ST218-11).
- AC-2 (amended by I-1, I-2) `tmp()` returns a guard; call sites migrate by the rules of RG-ST218-8; the detector of RG-ST218-11 reports no dangerous site, and the compiler is not the check.
- AC-3 The guard removes only the directory it created, never follows a symlink out of it, never panics in `drop` (RG-ST218-4, 5, 7).
- AC-4 (amended by the pilot, 2026-12-21) `tmp_guard` creates under `CARGO_TARGET_TMPDIR` (system temp dir if Cargo does not set it); the two tests of the exclusion list use `tmp_outside_repo` (system temp dir); names stay unique across parallel tests and processes (RG-ST218-6, 13).
- AC-5 (amended by I-5) The guard tests fail when the drop is broken (RG-ST218-9, wrong cases in `04_plan.md` T-1); the run-level leak check is a scripted scan after the suite, not a test (RG-ST218-12).
- AC-7 The exclusion list (`scripts/tmp-outside-repo.txt`, 2 tests) is complete on `origin/main`, enforced by the detector rule (e), a run-time ancestor check and the in-repository step (RG-ST218-13).
- AC-6 The accepted limits are written in the helper's doc line and in `02_specs.md`: `mem::forget`, abort, kill -9, an interrupted run (Ctrl-C, session cut), a held read-only directory, a child outliving its test.

## Tasks and split (amended by I-2, I-6, I-7)

Size **L** (unchanged by the single root: about 25 lines more than first counted are the second constructor, `ctx_outside_repo`, the list file and the detector rule; about 200 edited lines: about 90 `tmp(` sites, about 130 caller lines of helpers whose return type changes, about 15 helpers or struct fields), zone **Full** for PR 1 (frozen lines), **Gen** for the batches. Three PRs or more after this plan PR, detail in `04_plan.md`: PR 1 guard + tests + detector + the frozen-line changes (Full); PR 2..n call-site batches by category (Gen), each closed by the detector and the post-run scan. The tree compiles after each PR: PR 1 adds the guard as a NEW function `tmp_guard(tag) -> Tmp` and leaves the leaking `tmp()` untouched; each batch moves its files to `tmp_guard`; the last PR (Full, mechanical) deletes the old `tmp()` and renames `tmp_guard` to `tmp`. Migration is judgment work (guard lifetimes), run by Sonnet in one reviewed batch per category, not Haiku.

## Follow-up (not in this story)

Amended by I-14. The 13 non-frozen local `tmp` helpers and the other `temp_dir()` users get an owner: one follow-up story (`Gen`, a shared guard in `anvil-core` test support or a 10-line copy per crate), opened when this story merges. Its id is to be asked of the coordinator (not invented here): **ST-219**.
