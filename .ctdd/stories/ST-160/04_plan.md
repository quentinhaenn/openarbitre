# ST-160: plan

Light cycle, zone Std; the workflow file needs the `ci-change` label. Tests first (python `unittest`, `scripts/lib/test_ci.py`), one fresh coder. Checks: `python3 -m unittest scripts/lib/test_ci.py`; `scripts/ci.sh 30` (graph, quick); the three jobs on a draft PR.

## T-1 Selection and tool checks
- Rules: RG-160-1, RG-160-2, INV-160-1. Files: `scripts/lib/ci_select.py` (new), `scripts/ci.sh`, `scripts/ci.d/40-st01-secrets.sh` (gitleaks check moved in), `scripts/lib/test_ci.py`.
- Red tests (`TestSelect`, `TestCiSh`):
  - `select_keeps_the_listed_prefixes`: `select(['10-a.sh','20-b.sh','60-c.sh'], ['10','60'])` equals `['10-a.sh','60-c.sh']`.
  - `select_without_prefix_keeps_all`: `select(['10-a.sh','20-b.sh'], [])` equals both.
  - `select_unknown_prefix_raises`: `select(['10-a.sh'], ['99'])` raises `NoMatch` whose message is `99`.
  - `select_matches_the_whole_number`: `select(['10-a.sh','100-b.sh'], ['10'])` equals `['10-a.sh']`.
  - `ci_sh_runs_only_the_selected_stub`: with `CI_DIR` holding `10-x.sh` and `20-y.sh` (each appends its name to a log), `scripts/ci.sh 20` exits 0 and the log is `20-y.sh`.
  - `ci_sh_unknown_prefix_fails`: `scripts/ci.sh 99` exits 2 and stderr contains `no script matches 99`.
  - `ci_sh_red_stub_is_red`: a stub exiting 1 gives exit 1 and `ci: RED` on stderr.
  - `ci_sh_needs_no_tool_for_a_stub`: the three runs above pass with `PATH` lacking `gitleaks` and `cargo-mutants`.

## T-2 One rust script, one wasm script
- Rules: RG-160-3. Files: `scripts/ci.d/10-rust.sh` (replaces `10-st01-tests.sh` and `60-st02-lint.sh`), `scripts/ci.d/62-sta1-wasm.sh` (absorbs `20-st01-browser.sh`, keeps "`arbitre-core` absent fails"), python unittest moved to a `guards` script `70-ci-python.sh`.
- Red tests (`TestScripts`, run against a temporary clone with a stubbed `cargo` first on `PATH` that logs its arguments):
  - `rust_script_runs_fmt_clippy_clippy_test_in_order`: the log lines are `fmt --all --check`, `clippy --workspace --all-features --all-targets --locked -- -D warnings`, `clippy --workspace --all-features --lib --bins --locked -- -D clippy::cognitive_complexity`, `test --workspace --all-features --locked`.
  - `rust_script_stops_red_if_fmt_fails`: stub `cargo fmt` exits 1: the script exits non-zero and still ran clippy and test (all verdicts reported, as `rc=1` accumulation today).
  - `wasm_script_builds_core_memory_plan`: the log has three `build --locked -p <crate> --target wasm32-unknown-unknown` lines for `arbitre-core`, `arbitre-memory`, `arbitre-plan`.
  - `wasm_script_fails_without_core`: stub `cargo pkgid -p arbitre-core` exits 1: the script exits non-zero (the old 20 semantics).

## T-3 Budget checker
- Rules: RG-160-4. Files: `scripts/lib/ci_time.py` (new: pure `budget`, CLI reading `gh run list --json` and `gh run view --json jobs`), `scripts/lib/test_ci.py`.
- Red tests (`TestBudget`):
  - `all_under_the_limit_is_ok`: `budget({'rust':[140,120,149],'guards':[60,70,65],'ui':[50,40,45]}, 150)` equals `Verdict(ok=True, worst=('rust',149))`.
  - `one_over_is_red_and_named`: `budget({'rust':[140,151,120],'guards':[60],'ui':[50]}, 150)` equals `Verdict(ok=False, worst=('rust',151))`.
  - `a_job_without_runs_is_an_error`: `budget({'rust':[],'guards':[60],'ui':[50]}, 150)` raises `ValueError('no runs for rust')`.
  - `the_limit_is_inclusive`: a duration of exactly 150 is ok.
  - `job_seconds_from_timestamps`: `seconds('2026-12-09T10:00:00Z','2026-12-09T10:02:29Z')` is `149`.

## T-4 The workflow
- Rules: RG-160-3. Files: `.github/workflows/ci.yml`. No python test (a workflow is checked by running it: AC-2, AC-3).
- Content: triggers `pull_request` and `push: branches [main]` (the push run warms the cache); `concurrency` cancels a superseded PR run; `env: CARGO_INCREMENTAL: "0"`; three jobs `rust`, `guards`, `ui`, each `scripts/ci.sh <prefixes>`; cache = `actions/cache/restore` on PRs and `actions/cache` (restore and save, key suffixed by `github.sha`, `restore-keys` on the lockfile hash prefix) on `main`; `rust` caches `~/.cargo/registry`, `~/.cargo/git`, `target`, `~/.rustup/toolchains`; `guards` has its own key (wasm target) and `fetch-depth: 0` for gitleaks; `ui` uses `setup-node` with npm cache on `crates/web/ui/package-lock.json`. Actions stay pinned by SHA as today (reuse the existing SHAs; no new action).

Wrong case: put `scripts/ci.sh 99` in a job; the job must go red (`no script matches 99`), not green.

Coder brief: see `refonte-7-epics.md`, E7-A.
