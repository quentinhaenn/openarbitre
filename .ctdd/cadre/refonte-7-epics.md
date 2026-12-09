# Refonte, chantier 7: a CI for a solo side project in under 2 min 30

Source: `.ctdd/cadre/audit-2026-12-09.md` Part III "Chantier 7": "3 jobs paralleles caches (`Rust fmt+clippy+test` en 1 passe, `Wasm+Graph+Judge+Gitleaks`, `UI test+build`), et `cargo-mutants` sorti des PRs vers une commande a la demande / nightly"; the engine-first decision "Chantier 7 brings back a CI under 2 min 30" (`docs/decisions/engine-first-refonte.md`, decision 2). Rules: `tests-first-coder.md`. Ids ST-160 to ST-162, all used. Planning only: no code, no workflow touched, no `gh workflow enable` run. Everything is revocable.

## What the CI is today (checked against the code and `gh`, read only)
- Four workflows, all `disabled_manually` (`gh workflow list --all`): `ci`, `diff-check`, `judge`, `judge-binary`.
- `ci` is one job, one `scripts/ci.sh`, nine scripts in order. The last six runs took 14 to 17 minutes (run 48175501342: `scripts/ci.sh` 786 s of a 14 min job; checkout, toolchain 11 s, cache save 20 s). The audit says 25 minutes: not what GitHub shows now; the target of 150 s per job holds either way.
- `diff-check` took about 2.4 minutes per run (22:21 to 22:23 on 2026-12-08); `judge` and `judge-binary` durations were not measured here (planning only, no run triggered).

## Verdicts
| Claim | Verdict | Evidence | Story |
|---|---|---|---|
| 25-minute CI | false today (14 to 17 min measured) | `gh run list --workflow ci.yml` | 160 |
| one serial job | confirmed | `ci.yml:9-52`, `scripts/ci.sh:62-90` | 160 |
| fmt, clippy, test not in one pass | confirmed, and clippy runs twice | `scripts/ci.d/60-st02-lint.sh` (all targets, then lib/bins complexity), `10-st01-tests.sh` | 160 |
| wasm built twice | confirmed | `20-st01-browser.sh` (core, plan check) and `62-sta1-wasm.sh` (core, memory, plan build) | 160 |
| cache shared badly | confirmed | `ci.yml:42-49`: one `target` cache keyed on `Cargo.lock`, saved by each PR run | 160 |
| tools installed and checked for nothing | confirmed | `ci.yml:26-33`, `scripts/ci.sh:16-26` (`cargo-mutants`, `gitleaks` demanded before any job) | 160, 161 |
| mutation in PRs | false today, true when un-suspended | `50-st01-mutation.sh` exits "suspended (sprint v4.1)" before `cargo mutants`; the in-diff run is designed for the PR job | 161 |
| `judge` can join the 2nd job | false by design | `pull_request_target` reading the PR as data (`judge.yml:1-2`, R-11) cannot share a job that runs `pull_request` code | 162 |
| diff-check heavy | confirmed, minor | four uncached release builds through `action.yml` (self plus three fixtures) | 162 |
| judge-binary uncached | confirmed | `judge-binary.yml:16-18` | 162 |
| judge waits 30 min on a cold base | confirmed | `judge.yml` `seq 90`, `sleep 20` | 162 |
| under 2 min 30 is reachable | plausible, unproven | needs a warm cache restore under about 40 s and an incremental-free build; ST-160 T-3 and ST-162 T-3 measure it and the ADR records the numbers | 160, 162 |

## Epics and stories
Order: E7-A then E7-B. One coder per epic after the owner's red-test commit.

### E7-A Fast `ci` and mutation off the PR path
- ST-160 three cached parallel jobs (light, M): T-1 `ci.sh` selection and tool checks per script, T-2 one rust script and one wasm script, T-3 budget checker `ci_time.py`, T-4 `ci.yml`.
- ST-161 mutation out of PRs (light, S): T-1 `mutation_range`, `scripts/mutation.sh`, `make mutants`, forbidden-channel guard kept, T-2 `mutation.yml` nightly and on demand, T-3 `CONTRIBUTING.md` and the ADR `docs/decisions/ci-solo-fast.md`.

**Coder brief E7-A.** You receive: the red commit (`scripts/lib/test_ci.py` additions: `TestSelect`, `TestCiSh`, `TestScripts`, `TestBudget`, `TestMutationWindow`, `TestMutationGuard`, `TestDocs`), the plans of ST-160 and ST-161, and `scripts/ci.sh`, `scripts/ci.d/*`, `.github/workflows/ci.yml`, `scripts/lib/mutation.py`, `CONTRIBUTING.md`. Order ST-160 T-1..T-4, then ST-161 T-1..T-3. Make the python tests green, touch no test, add no action beyond the SHA-pinned ones already used, no new tool (no sccache). The workflows are judge-protected: do not enable anything; the PR carries the `ci-change` label from the pilot. A workflow cannot be unit tested: the PR body lists the three warm `ci_time.py` runs. Checks: `python3 -m unittest scripts/lib/test_ci.py`, `scripts/ci.sh 30`, `cargo test -q -p arbitre --test docs`. Model: Sonnet medium (judgement on the cache scheme), Haiku for a second pass of renames.

### E7-B The other three workflows and the measure
- ST-162 diff-check, judge, judge-binary back on, measured (light, M): T-1 diff-check skip and cache with `touches_action`, T-2 judge-binary cache and shorter judge wait, T-3 enable gesture and the measured numbers in the ADR.

**Coder brief E7-B.** You receive: the red commit (`TestTouchesAction`, `measured_section_has_three_runs_per_job`, `read_measured_rejects_two_runs`), the plan, the three workflow files, `action.yml`, `scripts/lib/ci_time.py` from ST-160. Make the tests green, touch no test, do not run `gh workflow enable` (a pilot gesture, written in the PR body). Fill the "Measured" section only from real runs of the draft PR, never estimated. Model: Haiku/Sonnet low.

## Dependencies
| Story | Needs |
|---|---|
| ST-160 | nothing (free to start now; the UI job needs the `ui` plan of chantier 6 only through `63-st46-web-build.sh`, unchanged) |
| ST-161 | ST-160 T-1 (`ci.sh` no longer demands `cargo-mutants`) |
| ST-162 | ST-160 (`ci_time.py`, the warmed cache scheme) |
| all | the `ci-change` label from the pilot on each PR touching a workflow; merge only after the pilot's go on that label (memory: `PR ci-change: label de Quentin d'abord`) |

New crates of chantiers 2 to 4 (`codegraph`, `ctdd`) join the `rust` job and the `guards` crate-edge script with no change to this plan; if `scripts/lib/graph.py` needs their edges, that is those chantiers' stories.

## Risks stated, not hidden
- A cold cache (first run, lockfile change) is slower than 150 s; the budget counts warm runs only (the second run after a cache change). The ADR says so.
- `cargo test --workspace` compiles the test profile after `cargo clippy` compiled the check profile; two builds of the workspace are unavoidable without another tool. If the `rust` job misses 150 s warm, the first cut is moving `cognitive_complexity` into the `guards` job; a second is splitting `test` from `fmt+clippy`, which the three-job shape already allows without redesign.
- Merging `20` into `62` drops nothing: the old rule "`arbitre-core` absent fails" is kept and tested (`wasm_script_fails_without_core`).
- The `judge` cannot be a step of `ci`: it runs as a fourth, parallel check, so "three jobs" is three plus the trust-boundary judge.

## Open questions for the pilot
1. Accept the judge as a separate fourth check (it must not run the PR's code), instead of the audit's "job 2 includes Judge"?
2. Nightly at 03:00 UTC for mutation, window of 24 h: fine, or on demand only (no schedule)? The catch-up session after sprint v4.1 can also run `make mutants` by hand.
3. Do you want `ci` to also run on `push` to `main` (needed to warm the cache, costs a few GitHub minutes), or warm it by a nightly instead?
4. Is any of the four workflows a required status check on `main` today? If `diff-check` is required, the "skip when unaffected" step must still report (it does) and the rule must stay.
5. The audit's 25 minutes and what GitHub shows (14 to 17) differ: was the 25 minutes measured with mutation on? It does not change the plan.
