# ST-218 — Temporary directories of the CLI tests are deleted on drop (full cycle)

Full cycle: the helper `tmp()` in `crates/cli/tests/support/mod.rs` is frozen test tooling (`CONTRIBUTING.md`, "Frozen contract": test tooling under `crates/cli/tests/support/`; thawed during the engine-first rebuild, a change states itself and its migration in its PR) and the file is Full by omission (no `Gen`/`Std` entry; not in `scripts/full-paths.toml`). The pilot signs the changed lines (`amendment.md`, `docs/contract/ST-218.md`).

## Origin

Pilot decision 2026-12-21, point 5, option B: the helper returns a guard that deletes its directory on drop; `CARGO_TARGET_TMPDIR` may serve as a root (Cargo does not clean its content, so the guard does). Old leftovers (`arbitre-st03-*`, `anvil-st03-*`) are deleted by the coordinator by hand: out of scope.

## Need

Every run of the CLI acceptance tests leaves one directory per `tmp()` call in the system temp dir and never removes it. Nothing reads them afterwards. They accumulate without bound (about 90 call sites in 29 files, each run), and the old pre-delete (`remove_dir_all` before create) only hides a pid reuse.

## What exists today (checked on `origin/main` `64b00687`)

- One leaking helper is the frozen one: `crates/cli/tests/support/mod.rs:41` `pub fn tmp(tag) -> PathBuf`, name `anvil-st03-{tag}-{pid}-{n}` under `std::env::temp_dir()`. `arbitre-st03-*` is the same helper before the rebrand (no code names it any more).
- About 90 calls (`grep -rn "tmp(" crates/cli/tests`, minus the definition) in 29 files under `crates/cli/tests/` (incl. `support/agents.rs`).
- 4 call sites build a path from a temporary: `store: tmp(tag).join("anvil.db")` (`plan.rs:20`, `items.rs:22`, `agents_report.rs:16`, `conformance.rs:34`). With a guard the temporary dies at the end of the statement and the directory is deleted before use: these must hold the guard.
- Other test helpers named `tmp` leak the same way under other prefixes and are not frozen: `crates/diff/tests/{hook,reads,base,git_floor,repo,checkout}.rs`, `eval_support/mod.rs`, `crates/sources/tests/{forge,git_setup,fingerprints,git}.rs`, `crates/cli/src/store.rs`, `crates/cli/src/wiring/pulls_tests.rs`; about 80 files use `temp_dir()` in all. They cannot share the CLI support module (a crate's tests do not depend on another's). Out of scope here; see the follow-up below.
- Spawned children under a `tmp()` home: `serve.rs`, `status_line.rs`, `agents_chantier.rs`, `agents_exec.rs` (and `support/agents.rs`).
- One test makes a directory read-only (`location.rs:79`, mode 0555); several make symlinks (`serve.rs:166`, `project.rs:190`, `sandbox.rs:281`). No test uses a Unix socket.

## Acceptance criteria

- AC-1 A test that calls `tmp(tag)` leaves no directory behind when it ends, passing or failing by panic (RG-ST218-2, 3).
- AC-2 `tmp()` returns a guard; every existing call site compiles with the smallest edit (RG-ST218-1, 8); the 4 `tmp(tag).join(..)` sites hold the guard for the whole test.
- AC-3 The guard removes only the directory it created, never follows a symlink out of it, never panics in `drop` (RG-ST218-4, 5, 7).
- AC-4 The root is `CARGO_TARGET_TMPDIR`, not the system temp dir; names stay unique across parallel tests and processes (RG-ST218-6).
- AC-5 A test fails if the run leaves a directory behind (RG-ST218-9), and fails when the drop is broken (wrong case, `04_plan.md` T-1).
- AC-6 The accepted limits are written in the helper's doc line and in `02_specs.md`: `mem::forget`, abort, kill -9, a held read-only directory, a child outliving its test.

## Tasks and split

Size **M**, zone **Full** (frozen helper), one PR after this plan PR: helper + guard test (T-1), call-site migration (T-2), child audit (T-3). Estimate: helper about 25 changed lines, call sites about 60 one-line edits in 29 files. Detail in `04_plan.md`.

## Follow-up (not in this story)

The 13 non-frozen local `tmp` helpers and the other `temp_dir()` users: a later `Gen` story may give `anvil-core`'s test support a shared guard, or each crate a 10-line copy. Named here so it is not forgotten; not promised.
