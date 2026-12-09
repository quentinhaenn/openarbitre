# ST-160: three cached parallel jobs

Chantier 7, epic E7-A. Audit Part III chantier 7: "3 jobs paralleles caches (Rust fmt+clippy+test en 1 passe, Wasm+Graph+Judge+Gitleaks, UI test+build)". Rules: `docs/decisions/engine-first-refonte.md` (CI comes back, fast), `docs/decisions/tests-first-coder.md`. A workflow file is a judge-protected path: the PR carries the `ci-change` label from the pilot.

## Need
`ci` is one serial job: `scripts/ci.sh` ran 786 s on the last green run (run 48175501342), the whole job about 14 minutes; the last six runs took 14 to 17 minutes (the audit's 25 minutes is not what GitHub shows today). The target is 150 s per job, jobs in parallel.

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| one serial job runs nine scripts | confirmed | `.github/workflows/ci.yml:9-52` one job, one `scripts/ci.sh`; `scripts/ci.sh:62-90` runs `scripts/ci.d/*.sh` in order |
| clippy runs twice | confirmed | `60-st02-lint.sh` runs `cargo clippy --all-targets` then a second pass on `--lib --bins` for `cognitive_complexity` |
| wasm is built twice | confirmed | `20-st01-browser.sh` checks `arbitre-core` and `arbitre-plan` for wasm32; `62-sta1-wasm.sh` builds `arbitre-core`, `-memory`, `-plan` for wasm32 |
| tools installed for nothing | confirmed | `ci.yml:26-33` installs `cargo-mutants` on every run while `50-st01-mutation.sh` is suspended (exits before running) |
| cache is shared poorly | confirmed | `ci.yml:42-49` one cache for `target` keyed on `Cargo.lock`, saved by every PR run (scoped to the PR ref), restored from the first matching prefix |
| `scripts/ci.sh` checks tools for every run | confirmed | `scripts/ci.sh:16-26` demands `cargo-mutants` and `gitleaks` before any job; a `ui` job would fail without them |
| 25 minutes | false today | measured 14 to 17 minutes (see Need); the target stays 150 s per job |

## Rules
**RG-160-1 Selection.** `scripts/ci.sh <prefix>...` runs only the `scripts/ci.d` files whose numeric prefix equals one of the arguments; no argument runs all (local use unchanged); an argument matching nothing is an error (`no script matches 99`, exit 2). `CI_DIR` overrides `scripts/ci.d` (for tests).
**RG-160-2 Tools per script.** Each script that needs a tool checks it itself (gitleaks in `40`); `ci.sh` checks none.
**RG-160-3 Jobs.** `rust` = `10` (fmt, clippy all targets, complexity on lib and bins, tests); `guards` = wasm (`62`, absorbing `20`), graph (`30`), crate edges (`61`), secrets (`40`), forbidden mutation channels (ST-161), python tests; `ui` = `63`. Each job restores a main-warmed cache and never saves it unless the run is on `main`.
**RG-160-4 Budget.** `ci_time.budget(jobs, limit)` is `ok` when every duration of every job is at most `limit` seconds; it names the worst job. Warm means the second run after a cache change onwards.
**INV-160-1** `scripts/ci.sh` without arguments still runs everything, so the local full run equals the union of the three jobs.

## Acceptance criteria
AC-1 the python tests below; AC-2 three consecutive warm runs on a draft PR give `ci_time.py` verdict `ok` with limit 150 (recorded in the PR body); AC-3 a deliberate clippy warning turns the `rust` job red and leaves `guards` and `ui` green (wrong case, done once, noted in the PR).

## Out of scope
The judge and diff-check workflows (ST-162); mutation (ST-161); sccache or any new tool (YAGNI until a measure fails).
