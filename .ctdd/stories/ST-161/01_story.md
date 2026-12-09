# ST-161: mutation testing out of the PR path

Chantier 7, epic E7-A. Audit Part III chantier 7: "`cargo-mutants` sorti des PRs vers une commande a la demande / nightly". The gate is suspended during sprint v4.1 (`AGENTS.md`, `project_mutation_suspendue`); this story gives it a home that costs no PR time and that the catch-up session can use.

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| mutation runs in every PR | false today, true by design | `scripts/ci.d/50-st01-mutation.sh` prints "suspended (sprint v4.1)" and exits before the `cargo mutants` line; when un-suspended it would run `--in-diff` with `--jobs 3` inside the PR job |
| the forbidden-channel guard must stay on PRs | by design | the same script greps `mutants::skip` and `mutants.toml` (cheap, `CONTRIBUTING.md:85`); it moves to its own script |
| `cargo-mutants` installed on every PR run | confirmed | `ci.yml:26-33`; removed with ST-160 |
| docs name the old script | confirmed | `CONTRIBUTING.md:9,49,73,85` cite `50-st01-mutation.sh` and "mutation testing in `ci`" |

## Rules
**RG-161-1 Window.** `mutation_range(now, commits)` (`scripts/lib/mutation.py`) takes the commits of `main`, newest first, as `(sha, iso_time)`; it returns `(base, head)`: `head` the newest commit, `base` the newest commit older than 24 h before `now`, or `None` when every commit is inside the window (the script then starts from the root commit); `None` for the whole result when the head itself is older than 24 h (nothing new to mutate).
**RG-161-2 Script.** `scripts/mutation.sh [base]` = the body of the old mutation script (diff, `--gen-files` exclusions, `cargo mutants --in-diff`, `mutation.py` verdict), base defaulting to the nightly window; `make mutants` runs it, `make mutants C=<crate>` restricts to a crate's files.
**RG-161-3 Guard stays.** `scripts/ci.d/50-st01-mutation-channels.sh` keeps the two greps and fails on `mutants::skip` or a `mutants.toml`.
**RG-161-4 Workflow.** `mutation.yml` runs on `schedule` (03:00 UTC) and `workflow_dispatch` (input `base`), installs `cargo-mutants` at `CARGO_MUTANTS_VERSION`, restores the main cache, runs `scripts/mutation.sh`, uploads `mutants.out`; red when `mutation.py` says so.
**INV-161-1** Nothing in `ci.yml`, `scripts/ci.sh` or the `ci.d` scripts needs `cargo-mutants`.

## Acceptance criteria
AC-1 python tests; AC-2 `gh workflow run mutation.yml` finishes and lists survivors or none (pilot gesture, noted in the PR); AC-3 `grep -rn cargo-mutants .github/workflows/ci.yml scripts/ci.sh scripts/ci.d` finds nothing.
