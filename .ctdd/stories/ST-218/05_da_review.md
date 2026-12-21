# ST-218 devil's advocate (independent pass)

Read: `01_story.md` to `04_plan.md`, `amendment.md`, `zones.toml`, `state.json`, on branch head `7b1f6d9d` (contains `origin/main` `9e0c0d1f`). Checked against the real code: `crates/cli/tests/**`, `crates/cli/src/store.rs`, `crates/ctdd/src/rt.rs`, `crates/cli/Cargo.toml`, `.config/nextest.toml`, `CONTRIBUTING.md`. Documents only: nothing compiled or run.

Counts: 2 blockers, 5 majors, 8 minors.

## Blockers

### I-1 (blocker) The compiler does not flag the dangerous sites, and there are 27 of them, not 4

- Rule/task: RG-ST218-8, AC-2, T-2 ("the compiler lists the sites that break").
- Attack: with `Deref<Target = Path>`, `tmp(tag).join("anvil.db")` and `tmp(tag).canonicalize().unwrap()` **compile**: they return a `PathBuf`, and the guard is a temporary dropped at the end of the statement. The story lists 4 struct-field sites. The grep gives 27 chained sites: `serve.rs:17,115`, `repo_reads.rs:49`, `pilot.rs:20`, `plan.rs:20,376`, `signals.rs:10`, `items.rs:22`, `agents_report.rs:16`, `conformance.rs:34,61`, `calendar.rs:644`, `sandbox.rs:27,37,97,118,121`, `gate_repo_reads.rs:52`, `diff_excerpt.rs:44`, `mcp.rs:17,54,70,103,129,144,207,356`. Worse, `crates/cli/src/store.rs:55` (`open`) runs `create_dir_all` on the store's parent: the binary rebuilds the deleted directory, the test passes, and the directory then leaks forever with no guard. That is the opposite of AC-1, and a green suite. Same for `repo_reads::fx`, which runs `create_dir_all(repo.join("dir/sub"))` on a canonical path to a deleted directory.
- Fix: in T-2, replace "the compiler lists the sites" with a closed list: every `tmp(..)` followed by `.` (`grep -nE 'tmp\([^)]*\)\.' crates/cli/tests`), plus every helper that binds `tmp()` and returns without the guard (I-2). The code PR must report that grep empty. Each listed site binds the guard first (`let dir = tmp(tag); let store = dir.join(..)`) and keeps it as long as the path is used (I-2 says how). Drop the `(Tmp, Options)` wording of RG-ST218-8: these helpers return `Env`, `Ctx` or `PathBuf`, not `Options`.
- Recommendation: accept.

### I-2 (blocker) The T-2 brief tells the coder to apply the fix that deletes the directory at once

- Rule/task: RG-ST218-8 ("sites that need an owned `PathBuf` call `.to_path_buf()`"), T-2 brief ("change a type or add `&`/`.to_path_buf()`, nothing else"; "a fresh Haiku coder").
- Attack: fixture helpers bind `let home = tmp(tag)` and return a struct. Where the struct has `home: PathBuf` (`modules.rs` `Dev`, `diff.rs` `Repo`, `diff_base.rs` `Repo`, `diff_summary.rs` `R`, `serve_agent.rs` `Rig`, `calendar.rs` `Rig`), the compiler fails and the brief's fix, `home.to_path_buf()`, compiles and drops the guard at the helper's return: the fixture (git repositories, fake `curl`, built `dist`) is deleted before the test uses it. Where the struct has no `home` field (`source.rs` `ctx_in`, `support/agents.rs` `ctx_bare`, used by every `agents_*` test), nothing fails to compile at all. Helpers that return a bare `PathBuf` or a frozen `Env` (`pilot::store`, `signals::setup`, `mcp::enabled`, `serve::env`, `sandbox::{real, sandbox}`, `conformance::{fresh, copy}`) need a new return type and every caller changed. Two more traps for a mechanical coder: `let (_, e) = env(..)` drops the guard at once (`_` does not bind; it must be `_dir`), and a guard moved into a `thread::spawn` closure dies with the thread.
- Fix: rewrite the T-2 brief as rules, not edits: (1) a fixture struct gets a guard field (`_dir: Tmp`) declared **last**, so a `Server`/`Child` field declared before it is dropped first; (2) a helper that returns a `PathBuf` or an `Env` returns `(Tmp, X)` and callers bind `let (_dir, x)`; never `_`; (3) `.to_path_buf()` only where the guard stays bound in the same scope. This is judgment, not typing: T-2 by the story's Sonnet session, or Haiku per file with these rules and a review of every helper signature. The check is the post-run scan of I-5.
- Recommendation: accept.

## Majors

### I-3 (major) The new root is inside a git repository: at least one test changes outcome

- Rule/task: RG-ST218-6, AC-4, `03_archi.md` "CARGO_TARGET_TMPDIR as the root".
- Attack: `CARGO_TARGET_TMPDIR` is `<target dir>/tmp`. In this repo the target dirs are inside a git checkout (`target/` of a worktree, or `target-a`..`target-orch` at the root of the main checkout). Before, `temp_dir()` was outside any repository. `diff.rs:197` (`a8_module_off_outside_repository_and_subdirectory`) runs `anvil diff check` in `tmp("a8-outside")` and asserts `not inside a git repository`: under the new root git finds the enclosing checkout, so the test fails, or runs `diff check` against the real repository. `crates/ctdd/src/rt.rs:82` walks the cwd's ancestors for `laws/` when `CARGO_MANIFEST_DIR` and `LAW_SPEC_DIR` are unset: a process started with its cwd in the temporary now finds the repository's `laws/`. The plan forbids assertion changes, so T-2 cannot absorb this.
- Fix: keep `std::env::temp_dir()` as the root (see I-4). If the pilot keeps `CARGO_TARGET_TMPDIR`, T-2 must name `diff.rs:197` and every test relying on "no enclosing repository", and the root must be checked to be outside any checkout.
- Recommendation: accept.

### I-4 (major) P-1 is a deviation from the pilot's words, and the story misquotes them

- Rule/task: pilot decision point 5, `01_story.md` "Origin", `03_archi.md` P-1.
- Attack: the pilot wrote "`CARGO_TARGET_TMPDIR` peut servir de racine **complémentaire**". `01_story.md` paraphrases this as "may serve as a root", which drops the word that matters. "Complémentaire" means an additional root, not the only one. Using it as the only root is a deviation, and it needs an arbitration, not just a signature line. `03_archi.md` does name P-1 correctly. Side effects of the only-root choice: I-3, and leftovers spread over up to nine `target*/tmp` roots that the coordinator's sweep (`anvil-st03-*` older than 2 h, system temp dir) never visits. The plan's reason for keeping the `anvil-st03-` prefix ("so the coordinator's cleanup pattern still matches") only works if the root stays the system temp dir.
- Fix: quote the pilot verbatim in `01_story.md`. Put P-1 as an explicit question with a default: root `temp_dir()` (no change in behaviour, the coordinator's sweep covers kills and aborts). `CARGO_TARGET_TMPDIR` is then the alternative, with the I-3 cost stated.
- Recommendation: accept.

### I-5 (major) `a_run_leaves_no_directory_behind` cannot see a run's leak

- Rule/task: AC-5, RG-ST218-9, T-1 wrong cases.
- Attack: the test counts only its own 30 guards (`st218run`, its own pid). It proves what `removes_the_tree` and `removes_after_panic` already prove. It cannot see the leaks that matter: the 27 sites of I-1 live in other test binaries and other processes. Each binary compiles its own copy of `support/mod.rs`, so there is no shared registry to check. The run-level check is `ls target/tmp | grep -c anvil-st03` in T-2, which is a manual step. It is also wrong when `CARGO_TARGET_DIR` is shared (the memory rule for agents) or another session runs at the same time: it counts their live directories, or older kills.
- Fix: say in AC-5 that the run-level check is a script step, not a test. The code PR runs the suite, then lists `anvil-st03-*` entries created after a timestamp taken before the run, under the chosen root. It reports the count (expected 0) and the I-1 grep (expected empty). Either fold RG-ST218-9 into RG-2 and RG-3, or keep it but stop calling it "a run".
- Recommendation: accept.

### I-6 (major) The migration changes frozen tooling that the amendment says does not change

- Rule/task: `CONTRIBUTING.md` "Frozen contract" (test tooling: `crates/cli/tests/conformance.rs`, the conformance helpers, the surface contract `Env`); `amendment.md` ("Only `tmp()` changes; ... the conformance helpers ... do not"); `zones.toml`.
- Attack: `conformance.rs` `fresh` and `copy` build `Env { store: tmp(tag).join(..) }`. To hold the guard, either `Env` gets a field, which amends the frozen surface contract, or `fresh`/`copy` change their return type, which amends the frozen conformance helpers. `zones.toml` puts `crates/cli/tests/conformance.rs` and `support/agents.rs` (under the frozen `support/`) in `Gen`. The strictest zone wins (`CONTRIBUTING.md` "Zones"), and nothing else covers them, so they really would drop to `Gen`.
- Fix: add the `conformance.rs` and `support/agents.rs` signature changes to `amendment.md` (before/after). Keep `Env` unchanged with tuple returns. Move both files out of `Gen`: leave them unlisted, so they are Full by omission.
- Recommendation: accept.

### I-7 (major) The size is understated: about 60 one-line edits is really closer to 200 lines

- Rule/task: `01_story.md` "Tasks and split", `state.json` `plan.effort`.
- Attack: callers of the helpers whose return type changes, counted by grep: `serve.rs` `env(` 34, `sandbox.rs` `real(`/`sandbox(` 23, `mcp.rs` `enabled(` 11, `plan.rs` `ctx(` 12, `items.rs` 9, `agents_report.rs` 9, `conformance.rs` 13, `repo_reads.rs` 7, `pilot.rs` 6, `signals.rs` 6. That is about 130 call lines, plus about 15 helpers and struct fields, on top of the 90 `tmp(` sites. One reviewer cannot check every guard lifetime in one diff.
- Fix: re-estimate as size L. Split the code PR in two: T-1 with the PathBuf-compatible call sites (one commit), then the helper-signature migration file by file. The I-1 grep and the I-5 scan close each part.
- Recommendation: accept.

## Minors

### I-8 (minor) The T-3 child list is incomplete

- Rule/task: T-3, RG-ST218-10.
- Attack: T-3 misses four places. `calendar.rs:466`: on `recv_timeout` it panics "the command hung" while the child is still running. `serve.rs:798`: `kill` is not on the panic path (`unwrap` on the port line). `agents_report.rs:261` and `agents_deposit.rs:147` (through `support/agents.rs`) are not listed. In `support/surfaces/mcp.rs:33` the child is killed only by a timer thread after `BOUND`, so it can outlive the guard and write the store back.
- Fix: list them in T-3. Where a fix is one line, kill on the panic path (a small kill-on-drop wrapper already exists as `gui::Server`). Otherwise name the site under RG-10. Add `agents_deposit.rs`, `agents_chantier.rs` and `agents_exec.rs` to `zones.toml` if they are edited; today they are Full by omission.
- Recommendation: accept.

### I-9 (minor) The RG-ST218-5 test is racy under `cargo test`

- Rule/task: RG-ST218-5, T-1 `never_deletes_a_preexisting_directory`.
- Attack: the counter is per process and shared with `names_are_unique_across_threads`, which makes 160 calls on 8 threads. Under `cargo test`, the tests of `tmp_guard.rs` run on parallel threads, so the "next" name the test pre-created is often taken by another thread first. A wrong implementation (`create_dir_all`, no `AlreadyExists` branch) then passes. Under nextest (one process per test) the test is deterministic.
- Fix: pre-create a window of the next 256 names (more than the 160 calls), then assert that the returned path is outside the window and that every pre-created file survives. Or state that the test relies on nextest.
- Recommendation: accept.

### I-10 (minor) One wrong case must not be run for real

- Rule/task: RG-ST218-9 wrong case "removes `self.0.parent()` content", T-1 (b).
- Attack: run for real, this mutant deletes the whole root, including other sessions' live directories (the root is shared through `CARGO_TARGET_DIR`, or it is the system temp dir).
- Fix: replace it with "removes a sibling with the same prefix" on a private sub-root, or drop it. Wording (b) of T-1 is also unclear: say "drop removes only when `!thread::panicking()`".
- Recommendation: accept.

### I-11 (minor) `location.rs:79` already restores its mode

- Rule/task: RG-ST218-10, T-2.
- Attack: `uncreatable_directory` already sets mode 0755 again at `location.rs:88`, before its assertions. The only residual case is a panic in `anvil(..)` before that line. Even then `ro` is empty or holds only `x`, and removing an empty 0555 directory needs write permission on its parent only.
- Fix: drop the T-2 item, or reduce it to "restore the mode on the panic path if cheap". No change needed.
- Recommendation: accept.

### I-12 (minor) Method-resolution and formatting traps on `Tmp`

- Rule/task: RG-ST218-1.
- Attack: `Tmp` has no `Clone`, so autoref makes `home.clone()` and `home.to_owned()` resolve to `&Tmp`, not `PathBuf`. That is confusing when it compiles. `{home:?}` in an assertion message does not compile without `Debug`.
- Fix: `#[derive(Debug)]` on `Tmp`, and a line in the brief: use `.to_path_buf()`, never `.clone()` or `.to_owned()`, on a guard.
- Recommendation: accept.

### I-13 (minor) The "nextest timeout kill" limit is mostly theoretical here

- Rule/task: RG-ST218-10.
- Attack: `.config/nextest.toml` sets no `slow-timeout.terminate-after`, so nextest never kills a slow test. The real kill cases are Ctrl-C, a cancelled session and `kill -9` of the runner. Unwinding is always on for test builds (no `panic = "abort"` in any profile), so RG-3 holds.
- Fix: reword the limit as "a run interrupted (Ctrl-C, session cut) leaves its live directories". No other change.
- Recommendation: accept.

### I-14 (minor) The follow-up for the 13 other helpers is promised nowhere

- Rule/task: `01_story.md` "Follow-up", AGENTS.md boy-scout rule ("its own follow-up PR, opened right away").
- Attack: the other helpers keep leaking under other prefixes, which neither the guard nor the coordinator's sweep (`arbitre-st03-*`/`anvil-st03-*` only) covers. "Named here, not promised" means the leak goes on with no owner.
- Fix: one backlog line or inbox entry with the list, opened when this story merges.
- Recommendation: accept.

### I-15 (minor) Small factual drifts in the story

- Rule/task: `01_story.md` "What exists today".
- Attack: "29 files" counts `support/mod.rs` itself (28 files hold calls). The spawned-children list misses `calendar.rs` and `agents_report.rs` (I-8). "4 call sites build a path from a temporary" is 27 (I-1).
- Fix: correct the counts when the plan is revised.
- Recommendation: accept.

## What holds

The helper itself (`amendment.md` "After") is right. It uses `create_dir` with retry on `AlreadyExists`, which also absorbs pid reuse against old leftovers. `let _ = remove_dir_all` does not follow symlinks (std, since the CVE-2022-21658 fix). There is no pre-delete and no new dependency. Only `crates/cli/tests/**` includes `support/mod.rs`: there are no `#[path]` includes from other crates. `env!("CARGO_TARGET_TMPDIR")` is set for every binary that compiles it, all of them integration tests. `tmp_guard.rs` in `Gen` is fine.

## Verdict

**Not ready for signature as planned.** Sign the helper lines only after P-1 is answered: the default proposed by I-3 and I-4 is root `temp_dir()`. Before the code PR, rewrite T-2 around I-1, I-2 and I-6, re-size per I-7, and make the run-level check of I-5 a scripted step of the PR. The minors can be folded into the same revision.

## Disposition of the independent pass

Each finding was re-checked on `origin/main` (27 chained sites by grep: confirmed; `store.rs:55` `create_dir_all` of the parent: confirmed; `diff.rs:197` and `ctdd/src/rt.rs:82`: confirmed; `Env` at `support/surfaces/mod.rs:14` and `conformance.rs` `fresh`/`copy` at 29/60: confirmed; `location.rs:88` restores 0755: confirmed; no `slow-timeout` in `.config/nextest.toml`: confirmed; 90 calls in 29 files incl. `support/mod.rs`: confirmed). Result: 15 accepted, 0 rejected. Items that change scope or a contract row are also arbitrations for the pilot (right column).

| Id | Decision | Where applied | Pilot |
|---|---|---|---|
| I-1 | accept | RG-ST218-8 rewritten, RG-ST218-11 new (detector), `04_plan.md` T-0 and T-2 category list, `01_story.md` facts, AC-2 | no |
| I-2 | accept | RG-ST218-8 rules 1-6, `04_plan.md` T-2 (Sonnet, one reviewed batch per category, not Haiku) | no |
| I-3 | accept | RG-ST218-6, `03_archi.md` root choice | arbitrate (P-1) |
| I-4 | accept | pilot quoted exactly in `01_story.md` and RG-ST218-6; default `temp_dir()`, `CARGO_TARGET_TMPDIR` opt-in via `ANVIL_TEST_TMP=target` | arbitrate (P-1), recommendation: default `temp_dir()` |
| I-5 | accept | RG-ST218-9 reworded (not a run-level check), RG-ST218-12 new (scripted, timestamp-filtered scan), AC-5, plan checks | no |
| I-6 | accept | `amendment.md` section 3 (exact before/after), `zones.toml` (frozen files out of `Gen`), `03_archi.md` | arbitrate (P-3), recommendation: sign the tuple returns, `Env` untouched |
| I-7 | accept | size L about 200 lines, split PR 1 (Full) / batches (Gen) / rename PR (Full), `state.json`, `01_story.md`, `04_plan.md` | arbitrate (P-4), recommendation: accept the split |
| I-8 | accept | `04_plan.md` T-3 list completed, `zones.toml` note | no |
| I-9 | accept | RG-ST218-5 window of 256 names | no |
| I-10 | accept | RG-ST218-9 and T-1 wrong cases replaced by safe ones (c, d on a private sub-root) | no |
| I-11 | accept | `01_story.md`, RG-ST218-10, T-2 item removed | no |
| I-12 | accept | RG-ST218-1 (`Debug`, no `.clone()`/`.to_owned()`), `amendment.md` | no |
| I-13 | accept | RG-ST218-10 reworded (interrupted run, no nextest kill) | no |
| I-14 | accept | `01_story.md` and `04_plan.md`: one follow-up story, id pending, to be requested from the coordinator (not invented) | no |
| I-15 | accept | `01_story.md` counts (90 calls, 29 files incl. `support/mod.rs`, 27 chained, children list) | no |

Own addition: a rule against testing source text (AGENTS.md) turned the detector into a script with a process-level self-test, not a `#[test]` that greps sources. To keep each PR compiling the guard first lands as `tmp_guard`, the old `tmp` stays until the last PR renames it (a transitional design choice, shown in `amendment.md`).

Update 2026-12-21 (pilot decision, log #540): I-3 and I-4 are resolved by the explicit exclusion list (`amendment.md` section 4: `diff.rs:197` and `agents_exec.rs:491` on `tmp_outside_repo`, kept honest by detector rule (e), a run-time ancestor check and an in-repository run step) instead of a default root change. The pilot chose `CARGO_TARGET_TMPDIR` as the single root; the revised P-1 (default `temp_dir()`, opt-in `ANVIL_TEST_TMP=target`) is withdrawn and no environment variable remains. The recommendation column for I-3 and I-4 above is superseded; P-1 is now the pilot's single root plus the explicit exclusions, for his final signature of the lines.
