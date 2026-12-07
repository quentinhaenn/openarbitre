# Implementation plan: ST-25, extractor eval harness (v2)

v2 folds the devil's advocate review (`05_da_review.md`, F-1 to F-14), marked `[DA F-n]`. Phases 1 to 5 applied by an agent; defaults pending Quentin in `arbitrations.md`.

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md` (RG-ST25-1 to 10, INV-ST25-1 to 6, cases 1 to 33), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 3, order 5 (full cycle, M, about 3 h) and § Voie D (ST-25, then G-3, then ST-26); sheet `.ctdd/cadre/history/04_plan_v3.md` § ST-25; `AGENTS.md`, `CONTRIBUTING.md`.
- **Dependencies**: T-1 to T-4 and T-6 depend on **neither ST-23 nor ST-24** being merged (they call `prepare`/`run`, whose signatures both stories keep; the only contact is a one-line `pub mod eval;` in `lib.rs` a trivial textual merge; `Cargo.toml` is not touched). **T-5 depends on ST-23 merged** (F-19: labels come from the verification with all its rule families; the openarbitre probe file then includes ST-23's `never_calls` rule). **No dependency on ST-24** (head-only verification, no `--base`). **ST-26 depends on T-1 to T-6 and on G-3.**
- **Completion** (the sheet's two criteria, made checkable): (1) `diff-eval status` on `eval/extractor` exits 0 and shows about 40 cases, none refused, every case with `changed`, `split`, and violations pre-filled where the verifier finds any; the guide and the selection record exist. (2) `diff-eval score --predictions <synthetic P1>` prints the table of case 1 of the specs, byte-exact, in `scripts/ci.sh` (`cargo test`). Plus: the wrong cases below, listed in the PR bodies; the defaults A-1 to A-7 and the mutation catch-up files in the PR bodies.

## Quentin's gesture: G-3, the labelling (not an agent task)
- **What**: for each of the about 40 case files in `eval/extractor/cases/`, write below the marker the decisions the pull request makes (`category`, `files`), or `cosmetic = true`, then `labelled = true`. Read `docs/eval-labelling.md` first (10 min). Do not run or read any extractor output while labelling.
- **How long**: about **2 h**: guide 10 min; about 2.5 min per case on average (read title and file list 30 s; open the PR page on about half of them, 2 min; write 1 to 3 decisions, 1 min), 40 cases = 100 min. Two sittings of 20 cases (about 55 min each) is the intended shape. Stopping at 30 cases (about 1 h 20) is acceptable, see the cut line.
- **The command**: from the repository root, `cargo run -q -p arbitre-diff --bin diff-eval -- status` (first build about a minute). It validates every file, lists any refusal with `path:line:column`, shows what is left and the next three cases with their links. Run it after each handful of cases and at the end. When it prints `to label: 0` and no refusal, say "labels done": the session commits the case files as they are and opens the PR (`.ctdd/` and `eval/` only, a plain PR, no `ci-change`).
- **Where in the order**: after PR 2 (the set) is merged and before ST-26 starts its implementation; ST-26's phases 1 to 5 may run before.
- Listed here so the plan shows it: G-3 is **6 points of arbitration** in the cadre plan (`04_plan.md` G-3 row) and counts against the cap (F-29); it is placed, not hidden.

## PR split (one owner of each path) [DA F-12]
| PR | Content | Label | Constraint |
|---|---|---|---|
| **PR 1** | T-1 to T-4, T-6: `crates/diff/{src,tests}`, `docs/eval-labelling.md`, `docs/decisions/ST-25-eval-set.md` (rule only; counts added in PR 2), glossary rows in `CONTRIBUTING.md`, `.ctdd/stories/ST-25/` state | none | no path under `.github/` or `scripts/`: the judge stays green; no CI change at all |
| **PR 2** | T-5: `eval/extractor/{cases,invariants}/**`, the decision record's final counts, state | none | data only; `scripts/ci.sh` run locally before pushing (gitleaks on 40-hex hashes, see R-4) |
| **PR 3** | T-7 (G-3): Quentin's labels | none | his files, committed as he wrote them |
Order: PR 1 then PR 2 then PR 3. Merge commits, one at a time. This planning PR (phases 1 to 5) touches `.ctdd/` only.

## Tasks (state in `state.json` `tasks`, updated at start and end of each)

### T-1: case format, loader, synthetic set (Std, 0.5 h, deps: none)
`eval/case.rs`: `Category`, `Decision`, `Case`, `Problem`, `parse_case`, `load_set` (RG-ST25-1, positions through `Location::at`); `skeleton(&NewCase)`; the synthetic set `crates/diff/tests/fixtures/eval/` (cases c1 to c6 of the specs, two predictions files P1 and P0).
- Completion: specs cases 17 to 22 with literal messages and positions; a good file round-trips (`skeleton` then `parse_case` equal); a stray file and a subdirectory refused by name; several broken files in one run all listed.
- Wrong case tried: accept `labelled = true` with nothing (case 17 must fail); stop at the first problem (case 21/22 must fail); drop the `changed` membership check (case 19 must fail).

### T-2: units, scores, ratios, gates (Std, 0.5 h, deps: T-1)
`eval/score.rs`: `Split`, `Scores`, `score`, `render`, `failures`, `tenths`; unit sets as `BTreeSet`s.
- Completion: specs cases 1 to 12 and 16 against the synthetic set with literal expected rows (the `render` output of case 1 pasted as the expected string); case 23 table of seven ratios; a property test: for random `(hit, den)` (`0 ≤ hit ≤ den ≤ 200`), `tenths` equals the nearest tenth by exact integer comparison and is `1000` iff `hit = den` (INV-ST25-3); a test that shuffling the order of cases and of decisions gives identical bytes (INV-ST25-1); an unlabelled case's predictions never move a number (INV-ST25-2).
- Wrong case tried: compute precision with `gold` as denominator (row 1 must fail); round down instead of half up (the 1/16 and 5/7 rows must fail); `>` instead of `>=` in the gate (case 8 boundary must fail); count `other` as scored (case 1 module/other rows must fail).

### T-3: predictions, `status`, `score` commands (Gen binary, 0.4 h, deps: T-1, T-2)
`eval/case.rs` predictions parse and cross-check (RG-ST25-3); `src/bin/diff-eval.rs`: hand-rolled arguments, `status`, `score`, exit codes (0, 1, 2, 3), `main` returns `ExitCode`.
- Completion: specs cases 13 to 15, 24, 25, 33 and gates (8 to 12) through the binary on the synthetic set: exact stdout and exit code; INV-ST25-6 (a refused set scores nothing, no table printed); `--min-recall abc` and `--min-recall 101` exit 2; a missing `--predictions` exit 2.
- Wrong case tried: print the table despite a refused case (case 22 must fail); treat a missing scored case as "predicted nothing" (case 14 must fail).

### T-4: materialise, `add`, `prelabel` (Std library, Gen binary, 0.6 h, deps: T-1)
`eval/prelabel.rs`: `violations_of` (calls `prepare`, `repo::list`, `repo::snapshot`, `run`), `with_violations` (toml_edit, region rewrite); binary: cache clone, fetch, worktree, `add`, `prelabel`, error ids `commit_unreachable` and `git_failed`; `tests/eval_tools.rs` building temporary local git repositories (as `repo.rs` tests do).
- Completion: specs cases 26 to 32 through the binary; byte-identical second run of `prelabel`; a label region with comments and a hand-written decision unchanged byte for byte; `--commit -x` never reaches git (asserted: the command fails before any `git` process, checked with a `PATH` that has no `git`).
- Wrong case tried: keep violations outside `changed` (case 28 must fail); let `prelabel` rewrite a `labelled = true` file (case 30 must fail); resolve `base` as the tip of the default branch instead of the first parent (case 26 must fail).
- Constraint: nothing network under `src/eval/`; `grep -rn "clone\|fetch" crates/diff/src --include=*.rs` outside `src/bin/` returns nothing, run and pasted in the PR body (INV-ST25-5).

### T-5: candidate selection, skeletons, pre-labelling (agent, network, 0.5 h, deps: T-4; **ST-23 merged**)
Apply the selection rule of `docs/decisions/ST-25-eval-set.md` (below) with `gh` by hand: list merged PRs of each repository, apply filters and strata, resolve each merge commit, run `diff-eval add` per case; write the probe files in `eval/extractor/invariants/`; run `diff-eval prelabel`; run `diff-eval status`.
- Completion: about 40 cases; the strata minimums met (counts pasted, computed from `changed` and titles, never from labels); at least 8 cases carry a violation in a changed file (else reported, not blocked); for every case, `changed` equals the host's file list for the PR [DA F-3] (a mismatch drops the candidate, the next qualifying one is taken, the drop count is in the PR body); `status` exit 0; `scripts/ci.sh` green locally.
- Wrong case tried: none applicable (data). Instead: one case's `changed` is edited by hand, `status` still passes (it does not re-derive `changed`); recorded as a known limit, `add --check` is a follow-up.

### T-6: labelling guide, selection record, glossary (doc, 0.3 h, deps: T-1 format)
`docs/eval-labelling.md` as the outline in `01b_ux.md`, with the three worked examples from real PRs of this repository (a dependency bump, a refactor that moves a module, a typo fix) [DA F-8]; `docs/decisions/ST-25-eval-set.md` (the selection rule and its reasons, strata, freeze date, exclusions, why units, why held-out, why not a baseline here); glossary rows in `CONTRIBUTING.md` (case, label, gold, prediction, unit, set, category).
- Completion: every term of the guide is a category or key of the format; a dry reading of the guide on two PRs not in the set, by the agent, gives a decision list a human would accept (noted, not scored).

### T-7: G-3, Quentin labels (his gesture)
See "Quentin's gesture". Completion: `status` prints `to label: 0`, no refusal; at least 4 cosmetic cases and at least 5 gold units in each of the five categories, else ST-26 is told which categories are too thin to measure [DA F-9].

## Selection rule (summary; the record is T-6) [DA F-3, F-10]
- **Repositories (40 cases)**: this repository (agent-written, merged PRs), 16; `tokio-rs/tokio`, 8; `BurntSushi/ripgrep`, 5; `rust-lang/regex`, 5; `LemmyNet/lemmy`, 6 (the only one of these with SQL migrations: 9 of its last 100 merged PRs touch `migrations/`). The first three were already read in ST-22's trials.
- **Case** = a merged PR as `base` = first parent of its merge commit, `head` = the merge commit (a squash or merge-commit PR; a rebase-merged PR is detected by the host file list not matching `changed`, and dropped).
- **Filters**: at least one `.rs` or `Cargo.toml` file changed; at most 40 changed files; not touching `crates/diff/` or `eval/` in this repository (the harness and the extractor must not be measured on their own construction); at most 3 dependency-bot PRs in all.
- **Strata, computed from `changed` and titles, never from reading the diff**: at least 6 touching a `Cargo.toml`; at least 5 touching `migrations/` or a `.sql` file; at least 6 adding a source file named `mod.rs` or `lib.rs`, or a new `Cargo.toml`; at least 6 touching a config file (`.yml`, `.yaml`, `.toml` other than `Cargo.toml`, or under `.github/`); at least 5 whose title announces formatting, typo, docs, rename or clippy.
- **Sampling**: merged PRs in reverse merge order, systematic (every k-th qualifying one) until the repository's quota is met, then top up a short stratum with the next qualifying older PRs. No choosing by interest.
- **Freeze**: the date of the T-5 run is recorded; the set is not extended afterwards without a new decision record.

## Execution order
T-1 → T-2 → T-3 → T-4 (T-6 in parallel after T-1) → PR 1; then T-5 (after ST-23 is merged) → PR 2; then T-7 (Quentin) → PR 3. T-1 to T-4 may start now.

## Cut line (size M, about 3 h of agent work) [DA F-11]
If T-1 + T-2 + T-3 pass 1.6 h, cut in this order, each to a named follow-up: (1) `--min-recall` and `--min-precision` gates (ST-26 adds them when it has its targets); (2) the "next three" lines of `status`; (3) violations pre-labelling for the four external repositories (keep this repository's, pre-labelling `prelabel` still ships); (4) Lemmy and the migration stratum (migration reported unmeasured). **Never cut**: strict format with line-exact refusals, the unit scorer with literal-tested numbers and integer ratios, the synthetic set, `status`, the guide, the `dev`/`test` split, the selection record.
Labelling side: Quentin may stop at 30 labelled cases; ST-26 then states in its PR which categories are thin.

## Mutation (suspended during sprint v4.1)
Not run in CI or locally. Catch-up files for the end-of-sprint session: `crates/diff/src/eval/case.rs`, `crates/diff/src/eval/score.rs`, `crates/diff/src/eval/prelabel.rs` (Std, threshold 70 %). Kill survivors with exact-value or boundary tests (the `tenths` rounding, the gate comparison, the split filter, the cosmetic false-alarm count). Run with `cargo mutants --copy-vcs=true --jobs 1 -f 'crates/diff/src/eval/**'`. The binary (Gen) is not mutated.

## Follow-ups named (not in this story)
1. Baseline extractor and `diff-eval run` over ST-26's `extract` (ST-26 first task). 2. Decision-level and line-level matching (A-3). 3. `--json` output. 4. Labeller-consistency check: relabel 8 cases after a week. 5. A Python set. 6. `add --check` re-deriving `changed` from the hashes. 7. Cut-line items, if any.

## Risks
| # | Risk | Mitigation |
|---|---|---|
| R-1 | Quentin's time (R-12 of the v3 plan: "annotation sous-estimée") | guide, `status`, two sittings, 30-case floor; set prepared with title, link, changed files so nothing is looked up by hand |
| R-2 | ST-26 tunes on the labels and reports an inflated number | `dev`/`test` split, `test` run once at ST-26's end (RG-ST25-6) |
| R-3 | Thin categories (migration, config) give unreadable ratios | `gold` and `predicted` printed with every ratio; strata minimums; `unmeasured` listed; T-7 completion states the floor |
| R-4 | gitleaks flags 40-hex hashes in case files | `scripts/ci.sh` run locally before PR 2; a `.gitleaksignore` entry with a justification line is outside `.github/` and `scripts/` (no `ci-change`) |
| R-5 | A repository rewrites history | `commit_unreachable` (exit 3), never a silent rescore; cache keeps the fetched commits |
| R-6 | Network at T-5 (clones of tokio, lemmy) is slow | blobless clones; only T-5 and `prelabel` use the network; CI never does |
| R-7 | ST-23 slips: T-5 blocked | T-1 to T-4, T-6 first; PR 2 waits; the harness is complete and tested without it |
| R-8 | Budget: format, scorer, tools, data, guide | cut line above; T-2 is the only subtle logic |
