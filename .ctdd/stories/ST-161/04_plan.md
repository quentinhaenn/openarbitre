# ST-161: plan

Light cycle, zone Std; `mutation.yml` is a workflow (label `ci-change`). Tests first, one fresh coder. Checks: `python3 -m unittest scripts/lib/test_ci.py`; `cargo test -q -p arbitre --test docs`.

## T-1 Window, script, guard
- Rules: RG-161-1, RG-161-2, RG-161-3. Files: `scripts/lib/mutation.py` (add `mutation_range`), `scripts/mutation.sh` (moved body), `scripts/ci.d/50-st01-mutation-channels.sh` (new), `scripts/ci.d/50-st01-mutation.sh` (deleted), `Makefile` (`mutants` target), `scripts/lib/test_ci.py`.
- Red tests (`TestMutationWindow`, `TestMutationGuard`); `now = '2026-12-09T03:00:00Z'`, cutoff `2026-12-08T03:00:00Z`:
  - `base_is_the_newest_commit_before_the_window`: commits `[('c3','2026-12-09T01:00:00Z'),('c2','2026-12-08T10:00:00Z'),('c1','2026-12-07T10:00:00Z')]` give `('c1','c3')`.
  - `all_commits_in_the_window_start_from_the_root`: `[('c3','2026-12-09T01:00:00Z'),('c2','2026-12-08T10:00:00Z')]` give `(None,'c3')`.
  - `nothing_new_is_skipped`: `[('c1','2026-12-07T10:00:00Z')]` gives `None`.
  - `a_commit_exactly_at_the_cutoff_is_outside`: `[('c2','2026-12-09T01:00:00Z'),('c1','2026-12-08T03:00:00Z')]` give `('c1','c2')` (the boundary commit is the base).
  - `guard_flags_mutants_toml`: in a temporary git repository holding a `mutants.toml`, `50-st01-mutation-channels.sh` exits 1 and stderr contains `mutants.toml forbidden`.
  - `guard_flags_skip_attribute`: a file `crates/x/src/lib.rs` containing `#[mutants::skip]` gives exit 1 and `mutants::skip forbidden`.
  - `guard_is_green_on_a_clean_repo`: exit 0.

## T-2 Workflow
- Rules: RG-161-4, INV-161-1. Files: `.github/workflows/mutation.yml` (new), `.github/workflows/ci.yml` and `scripts/ci.sh` (no mention of `cargo-mutants`, done with ST-160). No python test: checked by AC-2; the selection logic is `mutation_range`, tested above.

## T-3 Documents
- Rules: ADR. Files: `CONTRIBUTING.md` (the four mentions; mutation is nightly and on demand; the PR gate list loses "mutation testing"), `docs/decisions/ci-solo-fast.md` (new ADR: supersedes "CI is off" and the mutation part of `remote-ci-gate.md`; records the measured times of ST-162).
- Red tests (`TestDocs`):
  - `named_scripts_exist`: every `scripts/...` path written in `CONTRIBUTING.md` and `docs/decisions/ci-solo-fast.md` exists in the repository; the set contains `scripts/mutation.sh`.
  - `old_script_name_is_gone`: neither document contains `50-st01-mutation.sh`.

Wrong case: compare with `<` instead of `<=` at the cutoff; `a_commit_exactly_at_the_cutoff_is_outside` must fail.

Coder brief: see `refonte-7-epics.md`, E7-A.
