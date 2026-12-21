# ST-218 plan (amended by I-1 to I-8, I-14)

PR split (I-7). This PR carries the plan. Code follows after the pilot signs `amendment.md` (P-1 to P-4; P-1 is the pilot's single `CARGO_TARGET_TMPDIR` root with two explicit exclusions). Size **L**, about 200 edited lines plus about 25 for the exclusions; split unchanged.

- **PR 1 (Full, frozen lines):** T-1 guard + its tests + the detector (T-0) + the frozen-line changes of `conformance.rs` and `support/agents.rs` (the signatures only, if they can stay compiling beside the old `tmp`; otherwise in the batch that owns them, still Full).
- **PR 2..n (Gen):** call-site batches by category (T-2), each closed by the detector (empty) and the post-run scan (RG-ST218-12).
- **Last PR (Full, mechanical):** delete the old leaking `tmp()`, rename `tmp_guard` to `tmp` (sed), detector and scan green.

The tree compiles after each PR because `tmp()` stays untouched until the last one.

## T-0 Detector (Full, in PR 1)

- Rules: RG-ST218-11. Files: new `scripts/check-tmp-guard.sh`; self-test with fixtures in `tmp_guard.rs`. Reuse: `grep`, no new dependency. Wrong case: a fixture of each category must be flagged; remove the `_` rule and the test fails.
- Rule (e) (RG-ST218-13): reads `scripts/tmp-outside-repo.txt`; flags any `tmp_outside_repo(`/`ctx_outside_repo(` call outside a listed function and any listed function without one. Self-test: both directions.
- Output: `file:line: category: text`, exit 1 when non-empty. An allow-list file (one line, one reason per exception) is the only escape.

## T-1 Guard and its tests (Full, PR 1)

- Rules: RG-ST218-1 to 7, 9, 12. Files: `crates/cli/tests/support/mod.rs` (adds `Tmp`, `tmp_guard`, `tmp_outside_repo`, `make`; lines in `amendment.md`), `crates/cli/tests/support/agents.rs` (`ctx_bare_in`, `ctx_outside_repo`, `Ctx._dir`), new `scripts/tmp-outside-repo.txt`, new `crates/cli/tests/tmp_guard.rs` (`mod support;`).
- Reuse: `std::fs::remove_dir_all`, `catch_unwind`, `AtomicUsize` already imported. No new dependency.
- Tests, red first (a skeleton `Tmp` whose `drop` does nothing): `removes_the_tree` (read-only files, nested), `removes_after_panic`, `does_not_follow_symlinks`, `never_deletes_a_preexisting_directory` (window of 256 names, I-9), `names_are_unique_across_threads` (8 x 20), `drop_after_manual_removal_does_not_panic`, `a_scope_leaves_no_directory_behind` (RG-ST218-9), detector self-test.
- **Wrong cases to run and report in the PR (all safe, I-10):** (a) `Drop` empty: the scope test finds 30; (b) `Drop` removing only when `!thread::panicking()`: the panicking guard remains, 1; (c) `tmp_guard` ignoring `CARGO_TARGET_TMPDIR` (always `temp_dir()`): the root test fails (asserts the guard lies under `env!("CARGO_TARGET_TMPDIR")` when set); (c') `tmp_outside_repo` without its ancestor check: the fixture test fails; (d) `Drop` removing a same-prefix sibling, tried on a private sub-root the test makes itself, never the real root.

## T-2 Call-site migration (Gen, one reviewed batch per category; Sonnet, not Haiku: I-2)

The migration is judgment work (guard lifetimes). Each batch: a Sonnet coder with the rules of RG-ST218-8 and the list below, then a review of every changed helper signature, then the detector and scan. No assertion line changes (`git diff` shows none). Use `.to_path_buf()`, never `.clone()`/`.to_owned()`, on a guard.

Categories, one PR each (a small one may join another):

1. **Chained sites (27, I-1)** per `grep -nE 'tmp\([^)]*\)\.' crates/cli/tests`: `serve.rs:17,115`, `repo_reads.rs:49`, `pilot.rs:20`, `plan.rs:20,376`, `signals.rs:10`, `items.rs:22`, `agents_report.rs:16`, `conformance.rs:34,61` (frozen), `calendar.rs:644`, `sandbox.rs:27,37,97,118,121`, `gate_repo_reads.rs:52`, `diff_excerpt.rs:44`, `mcp.rs:17,54,70,103,129,144,207,356`. Each binds the guard first. The binary rebuilds a deleted store parent (`store.rs:55`), so a missed site is a green test that leaks.
2. **Fixture structs with a path field** (guard field `_dir: Tmp` declared last): `modules.rs` `Dev`, `diff.rs` `Repo`, `diff_base.rs` `Repo`, `diff_summary.rs` `R`, `serve_agent.rs` `Rig`, `calendar.rs` `Rig`.
3. **Helpers returning a bare `PathBuf`/`Env`/`Ctx`** (return `(Tmp, X)`, callers bind `let (_dir, x)`): `pilot::store`, `signals::setup`, `mcp::enabled` (11 callers), `serve::env` (34), `sandbox::{real, sandbox}` (23), `conformance::{fresh, copy}` (13, frozen), `plan.rs ctx` (12), `items.rs` (9), `agents_report.rs` (9), `repo_reads.rs` (7), `pilot.rs` (6), `signals.rs` (6).
4. **Helpers that bind `tmp()` and return a struct without a `home` field** (nothing fails to compile): `source.rs ctx_in`, `support/agents.rs ctx_bare` (used by every `agents_*` test, frozen path).
5. **Plain `let home = tmp("..")` bindings** (the rest, about 40 lines): mechanical, but still reviewed by the detector.
6. **The two outside-a-repository tests (RG-ST218-13):** `diff.rs:197` `tmp("a8-outside")` becomes `tmp_outside_repo("a8-outside")`; `agents_exec.rs:491` `ctx("git")` becomes `ctx_outside_repo("git")` (`agents_exec.rs` joins `zones.toml` Gen). Before the PR is opened, run both inside the checkout with `tmp_guard` once to confirm they fail there (otherwise the list entry is dropped), and say so in the PR.
7. **Threads:** any guard moved into a `thread::spawn` closure (`let (_, e)` and `move` traps are found by the detector).

## T-3 Child audit (review, Gen; list completed by I-8)

- Rules: RG-ST218-7, 10. For each spawn the child is waited or killed before the test ends (also on the panic path), or the guard is declared before the child.
- Files: `serve.rs` (also line 798: `kill` is off the panic path, `unwrap` on the port line), `status_line.rs`, `agents_chantier.rs`, `agents_exec.rs`, `agents_report.rs:261`, `agents_deposit.rs:147` (through `support/agents.rs`), `calendar.rs:466` (panics "the command hung" with the child running), `support/surfaces/mcp.rs:33` (killed only by a timer thread after `BOUND`: may outlive the guard). Fix in place; the kill-on-drop wrapper `gui::Server` exists and is reused if one line. Otherwise the site is named under RG-ST218-10. `agents_deposit.rs`, `agents_chantier.rs`, `agents_exec.rs` are added to `zones.toml` if edited.
- `location.rs`: no change needed (mode restored at line 88, I-11).

## Follow-up owner (I-14)

When this story merges: one follow-up story for the 13 non-frozen local helpers and the other `temp_dir()` users, id to be asked of the coordinator. Until then the coordinator's sweep covers only `anvil-st03-*`.

## Checks before every code PR

`cargo fmt --check`; `cargo clippy -p anvil --all-targets --all-features -- -D warnings`; `cargo nextest run -p anvil --all-features --status-level fail`; the detector prints nothing; the scripted scan (RG-ST218-12: stamp, run, `find ROOT -maxdepth 1 -name 'anvil-st03-*' -newer STAMP` over both roots, `$CARGO_TARGET_TMPDIR` and the system temp dir) prints nothing, count in the PR body; `git -C "$CARGO_TARGET_TMPDIR" rev-parse --show-toplevel` succeeds (RG-ST218-13, the run is not blind); wrong cases of T-1 reported in PR 1. Mutation testing is suspended (sprint v4.1).
