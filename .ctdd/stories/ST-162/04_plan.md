# ST-162: plan

Light cycle, zone Std; three workflow files (label `ci-change`). Tests first for the pure path function, then one fresh coder. Checks: `python3 -m unittest scripts/lib/test_ci.py`.

## T-1 diff-check
- Rules: RG-162-1, RG-162-2. Files: `scripts/lib/ci_paths.py` (new), `scripts/lib/test_ci.py`, `.github/workflows/diff-check.yml` (a first step prints the changed paths and `touches_action`; later steps `if:` on it; cache step before the action steps; `CARGO_INCREMENTAL: "0"`).
- Red tests (`TestTouchesAction`):
  - `action_files`: `touches_action(['action.yml'])` and `touches_action(['action/annotate.jq'])` are `True`.
  - `diff_crate`: `touches_action(['crates/diff/src/lib.rs'])` is `True`.
  - `its_own_workflow`: `touches_action(['.github/workflows/diff-check.yml'])` is `True`.
  - `unrelated_paths`: `touches_action(['crates/web/ui/src/api.ts'])` and `touches_action([])` are `False`.
  - `prefix_boundary`: `touches_action(['crates/diffusion/x.rs'])` is `False` and `touches_action(['action.yml.bak'])` is `False`.
  - `one_match_is_enough`: `touches_action(['README.md','crates/diff/Cargo.toml'])` is `True`.

## T-2 judge-binary and judge
- Rules: RG-162-2, RG-162-3. Files: `.github/workflows/judge-binary.yml` (cache of `~/.cargo/registry`, `~/.cargo/git`, `target`, `~/.rustup/toolchains`, same key family as `ci`'s `rust` job, `CARGO_INCREMENTAL: "0"`), `.github/workflows/judge.yml` (`seq 90` to `seq 30`, message "timed out after 10 min"). No new test: `scripts/lib/judge.py` is untouched and keeps its tests; the wait is shell inside the workflow, checked by AC-2.

## T-3 Enable and measure
- Rules: RG-162-4, INV-162-1. Files: `docs/decisions/ci-solo-fast.md` (a "Measured" section: three runs per job in seconds, the `ci_time.py` verdict), the PR body (the `gh workflow enable` line; label `ci-change` asked of the pilot).
- Red tests: the `ci_time` tests of ST-160 T-3 (shared); plus:
  - `measured_section_has_three_runs_per_job`: `docs/decisions/ci-solo-fast.md` contains for `rust`, `guards`, `ui` and `judge` a line `<job>: a, b, c` of three integers, each at most 150 (parsed by `ci_time.read_measured`; the test runs on the committed file, so the ADR cannot claim a measure it does not list).
  - `read_measured_rejects_two_runs`: `read_measured('rust: 120, 130\n')` raises `ValueError('rust: need 3 runs')`.

Wrong case: change the prefix match to a substring match; `prefix_boundary` must fail.

Coder brief: see `refonte-7-epics.md`, E7-B.
