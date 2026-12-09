# ST-162: the four workflows back on

Chantier 7, epic E7-B. Audit: "re-enable ci, diff-check, judge, judge-binary in their new form". `ci` comes with ST-160; this story brings back the other three and closes the chantier with a measure. Needs ST-160 (budget checker, warmed cache scheme).

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| diff-check is slow because it builds four times | confirmed | `action.yml` builds `cargo build --release --locked -p arbitre` into `${{ runner.temp }}/arbitre-target` (uncached) for `self` and for each of the three `fixture` matrix jobs (`diff-check.yml:12,21-26`); the last runs still took about 2.4 minutes (22:21 to 22:23 on 2026-12-08), so it is the smallest problem |
| judge-binary rebuilds from scratch | confirmed | `judge-binary.yml:16-18` `cargo build --locked --release -p arbitre` with no cargo cache on every push to `main` |
| judge waits up to 30 minutes for that build | confirmed | `judge.yml` loop `seq 90` with `sleep 20`; the PR opened right after a merge waits for the cold build |
| the judge must stay on `pull_request_target` | by design | it reads the PR as data and runs main's code (`judge.yml:1-2`, R-11); it cannot join `ci.yml`'s `pull_request` jobs, so it runs in parallel as a fourth check (the audit's "job 2 includes Judge" is not possible without running the PR's code) |
| four workflows are disabled | confirmed | `gh workflow list --all`: ci, diff-check, judge, judge-binary are `disabled_manually` |

## Rules
**RG-162-1 Skip when unaffected.** `touches_action(paths)` (`scripts/lib/ci_paths.py`) is true when a changed path is `action.yml`, under `action/`, under `crates/diff/` or equals `.github/workflows/diff-check.yml`; `diff-check` computes the changed paths and ends green with "action unchanged: skipped" when false. The check always reports (a required check never stays pending).
**RG-162-2 Cached build.** The release build of the action restores and saves `${{ runner.temp }}/arbitre-target` (save only on `main` pushes, key on `Cargo.lock` and toolchain); `judge-binary` caches its `target` the same way; `CARGO_INCREMENTAL=0`.
**RG-162-3 Shorter wait.** The judge waits at most 10 minutes (`seq 30`) for `judge-binary` of the base, with the same retry message; no build in the judge.
**RG-162-4 Measure.** Three consecutive warm runs on a draft PR give `ci_time.budget` ok at 150 s for the `ci` jobs, `judge`, and `diff-check` when it runs; the numbers are written into `docs/decisions/ci-solo-fast.md`. When `diff-check` runs because the action changed it may take longer: it is listed, not hidden.
**INV-162-1** Re-enabling is a pilot gesture: the PR body lists `gh workflow enable ci diff-check judge judge-binary`; nothing in code enables a workflow.

## Acceptance criteria
AC-1 python tests; AC-2 a docs-only draft PR: `ci` jobs and `judge` green under 150 s, `diff-check` skipped in under 20 s; AC-3 a PR touching `action.yml` runs the three fixtures and the self test green.
