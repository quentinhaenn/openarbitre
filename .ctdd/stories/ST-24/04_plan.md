# Implementation plan: ST-24, PR check in CI (v2)

v2 folds the devil's advocate review (`05_da_review.md`, F-1 to F-15), marked `[DA F-n]`. Phases 1 to 5 applied by an agent; defaults pending Quentin in `arbitrations.md`.

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md` (RG-ST24-1 to 9, INV-ST24-1 to 6, cases 1 to 27), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 3, order 3 (full cycle, M, about 2.5 h); `AGENTS.md`, `CONTRIBUTING.md`.
- **Start condition**: ST-23 merged (`Rule`, `rule`/`found`, `violations` over facts). T-1 and T-5 do not depend on it and may start earlier; T-2 and T-3 wait `[DA F-10]`.
- **Completion**: `scripts/ci.sh` green (PR 1); the dogfood run `arbitre diff check --base origin/main` prints exit 0 (pasted in the PR body); the PR bodies list the wrong cases tried, the A-1 to A-7 defaults and the mutation catch-up files; PR 2 self-test green on its own PR.

## PR split (one owner of each path)
| PR | Content | Label | Constraint |
|---|---|---|---|
| **PR 1** | T-1 to T-6: `crates/diff`, `crates/cli`, `action.yml`, `action/annotate.jq`, `docs/diff-check.md`, `.ctdd/stories/ST-24/` state | none | no path under `.github/` or `scripts/`: the judge stays green (`action.yml` is not a protected path today, see A-5) |
| **PR 2** | T-7, T-8: `.github/workflows/diff-check.yml`, `scripts/lib/judge.py` + `scripts/lib/test_ci.py` (protect `action.yml`, A-5) | **`ci-change`, set by Quentin only** | must touch no path under `crates/` |
Order: PR 1 then PR 2 (the self-test runs `uses: ./`, which needs `action.yml` on the branch). Merge commits, one at a time. Between the two merges the Action has no CI test of its own: PR 2 is opened the moment PR 1 is green `[DA F-15]`.

## Tasks (state in `state.json` `tasks`, updated at start and end of each)

### T-1: revision reads in `repo.rs` (Full, 0.3 h, deps: none)
`merge_base(root, rev) -> Result<String, ActionError>` (shape check `base_invalid`; `git rev-parse --verify --end-of-options <rev>^{commit}` then `git merge-base`; failure → `base_unreadable`); `read_invariants_at(root, sha) -> Result<Option<String>, Issue>` (`ls-tree -z` mode check, `cat-file blob`); `changed(root, sha) -> Result<Vec<String>, ActionError>` (`diff --name-only --no-renames -z`, sorted, dedup). Constructors `base_invalid`, `base_unreadable` in `report.rs`.
- Completion: temp git repos in `crates/diff/tests/base.rs`: cases 17, 18, 21, 23, 14 (absent), symlinked base file refused, non-UTF-8 refused, a `base` of `-x` never reaches git (assert with a `git` shim that fails the test if called, or by asserting the error before any process), `--end-of-options` present.
- Wrong case tried: drop `--end-of-options`/the `-` check and watch the option-injection test fail; resolve `<rev>` directly instead of merge-base and watch case 23 fail.

### T-2: `compare.rs`, union and weakening (Full, 0.4 h, deps: ST-23 merged)
`union`, `loosened`, `weakened` as RG-ST24-4, 6; unit tests in the module and `crates/diff/tests/compare.rs` with literal expectations.
- Completion: cases 2 (unit part), 7, 8, 9, 10, 11, 12 (via `scope_empty` input), 13, 20; union property: shuffling base and head lists gives the same `Invariants` content after sorting; INV-ST24-2 as a property (random head edits of the file never remove a base invariant from the union unless identical).
- Wrong case tried: compare with `==` instead of `loosened` (case 10 stronger must fail); drop the dedupe-by-equality (a doubled violation must fail); `from.covers` inverted (case 8 must fail).

### T-3: `run_union`, report keys, schema (Full, 0.5 h, deps: T-1, T-2)
`check::run_union`; `Report { base, weakened, changed_files }`, counts, headline part, optional schema keys; suspect sort key `(invariant, no_code_matches)` `[DA F-12]`; the verdict stays `failed()`.
- Completion: no-base output byte-identical (INV-ST24-1: every ST-22/ST-23 test unchanged and passing; a new test compares the two renderings); schema test: a report with one entry of each kind validates against `output_schema()` through the core's check (as ST-23 F-6); headline for 1 violation + 1 weakened; cases 3, 19 at library level on in-memory snapshots.
- Wrong case tried: let a weakening set `failed()` (case 3 must fail); emit `weakened` without `--base` (INV-ST24-1 test must fail).

### T-4: `check_against`, wiring, precedence, conformance (Full lib / Gen wiring, 0.2 h, deps: T-3)
`lib.rs::check_against(cwd, base)` in the order of RG-ST24-8, **head absent or empty does not end the check when a base is given** `[DA F-1]`; `wiring/diff.rs` optional `base` property and summary text. Confirm the conformance suite's input generation copes with an optional property `[DA F-11]`; `diff.check` stays non-mutating with no network.
- Completion: cases 1, 4, 5, 6, 14, 15, 16 (precedence) through the library on temp repos; the conformance suite and `network.rs` green with no edit beyond what they already cover.
- Wrong case tried: restore the early "nothing declared" return (cases 4 to 6 must fail); swap steps 3 and 4 of the precedence (case 16 must fail).

### T-5: `action.yml` and `action/annotate.jq` (Gen, 0.4 h, deps: none for the file; needs T-4 to run end to end)
Composite action as RG-ST24-9; env-only inputs `[DA F-4]`; escaping in the jq filter `[DA F-3]`; `exit-code` output written before exit `[DA F-14]`; the `BASE`-empty notice; docs of the Action in `docs/diff-check.md`.
- Completion (PR 1, local): run the filter with `jq` on four documents (success with weakening, `check_failed`, tool error, hostile text of case 25) and paste input and exact output in the PR body; run the three shell steps by hand against a temp repository built as case 2 (`bash -c` with the env the runner sets) and paste the observed exit codes (1, 0, 3). Automated coverage is PR 2's self-test.
- Wrong case tried: remove one `gsub` of the escape and watch case 25's literal output differ.

### T-6: CLI acceptance, dogfood, docs (Gen tests + doc, 0.3 h, deps: T-4, T-5)
`crates/cli/tests/diff_base.rs` (two-commit fixture over R1): cases 2, 3, 4, 7, 12, 13, 15, 22, 23, 24 through the binary, human and `--json`; the dogfood test keeps asserting only what does not depend on other lanes (ST-22 P-11) and adds `--base HEAD` exit 0; `docs/diff-check.md`: "In CI" (workflow example, exit codes, weakened, **CONFLIT-17 paragraph with the F-23 effect**, no-network wording `[DA F-8]`, untracked-files limit `[DA F-9]`), glossary rows for `CONTRIBUTING.md` (base, union, weakened, changed files, `base_invalid`, `base_unreadable`).
- Completion: all of the above green in `scripts/ci.sh`; the doc names the existing-violations effect in plain words.
- Wrong case tried: run case 2 without `--base` (exit 0) to show the test distinguishes the two modes; flip a kind name in the JSON and watch the exact-value assertion fail.

### T-7: self-test workflow (CI, 0.2 h, deps: PR 1 merged)
`.github/workflows/diff-check.yml`, on `pull_request`, `contents: read`, actions pinned by SHA like `ci.yml`. Job `self`: checkout `fetch-depth: 0`, `uses: ./` with the default base, must pass. Job `fixture`: build a temp git repository as case 2 in a step, run `uses: ./` with `working-directory`, `continue-on-error: true`, assert `steps.<id>.outputs.exit-code == 1`; same for case 3 (`0`) and case 17 (`3`). Step `escaping`: run `jq -f action/annotate.jq` on the hostile document of case 25 and compare to the literal expected text.
- Completion: green on PR 2 itself; a deliberately broken fixture expectation turned red once and reverted (noted in the PR).

### T-8: protect `action.yml` in the judge (CI, 0.2 h, deps: A-5 default)
Add `"action.yml"` to `PROTECTED` in `scripts/lib/judge.py` (exact path, not a prefix of the tuple's directory entries: `startswith` on a file name would also match `action.ymlx`; use a separate exact-match set) and a case in `scripts/lib/test_ci.py`: a PR touching `action.yml` is red without the label, listed with it.
- Completion: `test_ci.py` green; the existing judge cases unchanged.
- Wrong case tried: remove the new entry and watch the new test fail.

## Execution order
T-1 → T-2 → T-3 → T-4 → (T-5 ∥ doc part of T-6) → T-6 → PR 1; then T-7 → T-8 → PR 2. T-1 and T-5 (file only) may start before ST-23 merges.

## Cut line (size M, about 2.5 h)
If T-2 plus T-3 pass 1.2 h, cut in this order, each to a named follow-up: (1) `scope_empty`; (2) `bypass_added`; (3) `loosened` reduced to "same name, head version not equal and not a superset" (coarser, more alerts). **Never cut**: the union with the deleted/emptied-file case (F-1), `removed`, the base-unreadable refusal, escaping (F-3), env-only inputs (F-4), the CONFLIT-17 paragraph.

## Mutation (suspended during sprint v4.1)
Not run in CI or locally. Catch-up files for the end-of-sprint session: `crates/diff/src/compare.rs`, `crates/diff/src/check.rs`, `crates/diff/src/report.rs`, `crates/diff/src/repo.rs`, `crates/diff/src/lib.rs` (Full, threshold 85 %). Kill survivors with an exact-value or boundary test (the `loosened` branches, `merge_base` vs tip, the precedence order, the escape table). Run with `cargo mutants --copy-vcs=true --jobs 1`.

## Follow-ups named (not in this story)
1. Decision summary of a PR (light, epic 3 order 4). 2. Baseline mode for repositories with existing violations. 3. Prebuilt binary for the Action. 4. `fail-on-weakened` input. 5. PR comment (ST-29). 6. `Repo` port extension for revision reads (with ST-53). 7. Cut-line items, if any.

## Risks
| # | Risk | Mitigation |
|---|---|---|
| R-1 | ST-23 slips: T-2 and T-3 blocked | T-1 and T-5 first; `loosened` is written against `Rule`, so no stub is invented |
| R-2 | Action untested in CI between PR 1 and PR 2 | local evidence in PR 1 body (T-5); PR 2 opened at once; Quentin's label is the gate |
| R-3 | Budget: three new surfaces (shell reads, pure core, Action) | cut line above; T-2 is the only subtle logic |
| R-4 | Building from source makes the Action slow (minutes) | accepted (A-6), prebuilt binary is follow-up 3; `Swatinem`-style caching not added (no new third-party action) |
| R-5 | Noise: `scope_empty` fires on every PR in a repository with a typo'd invariant | warning only; first item of the cut line |
