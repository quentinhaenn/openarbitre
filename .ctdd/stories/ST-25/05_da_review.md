# Devil's Advocate review: ST-25 plan, iteration 1

Adversarial pass on plan v1 and the specs against the code (`crates/diff/{src,tests}`, `Cargo.toml` of the crate, `.arbitre/invariants.toml`, `scripts/ci.d`, `CONTRIBUTING.md` zones and judge), the ST-22 trials, and the hosts' real data (`gh` queries on this repository, tokio, ripgrep, regex, lemmy: merge commits present, files per PR, counts of `Cargo.toml` and `migrations/` PRs).

## Verdict: PASSES WITH RESERVATIONS
No finding breaks the design; every major one is folded into specs, architecture or plan v2 (marked `[DA F-n]`). No iteration 2.

## Findings

### [MAJOR] F-1 : The extractor will be tuned on the very labels that grade it
**Axis**: validity of the measure. ST-26 reads the labelled cases while writing its triggers; a number measured on them is a training score. With 40 cases it overfits in one afternoon.
**Fix (folded, RG-ST25-6, T-2, T-3)**: each case carries `split` (`dev` 75 %, `test` 25 %, from the last hex digit of `head`, written once); `score --split`; ST-26 runs `test` once for its completion run. Cases 2 and 3 pin the filter.

### [MAJOR] F-2 : Decision-to-decision matching scores the labeller's granularity, not the extractor
**Axis**: correctness of recall and precision. The first spec matched a predicted decision to a gold decision one to one. Two dependencies added to one `Cargo.toml`: Quentin writes one decision, the extractor emits two (or the reverse); precision or recall drops by a convention no one agreed on. It also needs an assignment algorithm for ties.
**Fix (folded, RG-ST25-2, story AC-2.2, archi)**: the counted object is the unit `(case, category, file)` in a `BTreeSet`; no matching algorithm; decision counts and summaries are not scored. Cases 5, 6, 7 pin duplicates, a file in two categories, a cosmetic false alarm. Decision-level scoring is follow-up 2.

### [MAJOR] F-3 : "base = first parent of the merge commit" is wrong for rebase-merged PRs
**Axis**: ground truth. The hosts return `mergeCommit` for every merged PR (100 of 100 on each repository), but for a rebase-and-merge PR the merge commit is only the last rebased commit: `M^1..M` then covers one commit of the PR, and the labels would describe a fragment. Ripgrep and regex are the likely cases.
**Fix (folded, plan T-5, selection rule)**: for every candidate, `changed` is compared with the host's own file list for the PR; a mismatch drops the candidate (the next qualifying one is taken, drops counted in the PR body). Follow-up 6 (`add --check`) automates it later.

### [MAJOR] F-4 : Putting `git clone` in `arbitre-diff` makes the crate network-capable
**Axis**: a promise already made. RG-15.1 and the conformance suite's network test say `diff.check` makes no network connection; the sheet puts the harness in the same crate. A library function that clones is one import away from the check path and one reading away from an auditor's doubt.
**Fix (folded, archi "Boundaries", INV-ST25-5, T-4)**: all network `git` lives in the dev binary `src/bin/diff-eval.rs`; the library only reads local files and runs the verifier on a directory it is handed. A grep (`clone`, `fetch` outside `src/bin/`) is run and pasted in PR 1. The binary is tested against local temporary repositories, so CI stays offline.

### [MAJOR] F-5 : Regenerating the skeleton can destroy a label
**Axis**: data loss, the worst failure of this story: an hour of Quentin's labelling overwritten by `prelabel` or a re-run of `add`.
**Fix (folded, RG-ST25-8, RG-ST25-9, INV-ST25-4, T-4)**: `add` creates new files only (create-new, never overwrite); `prelabel` skips `labelled = true` files by name, rewrites only the `[[violation]]` tables through `toml_edit`, and leaves every other byte untouched (cases 29 and 30 pin it, with comments and a hand-written decision in the fixture).

### [MAJOR] F-6 : Pre-labelling by violations yields nothing on merged pull requests
**Axis**: the sheet's completion criterion ("pré-étiqueté par les violations de `verifier`"). A merged PR of this repository passed the repository's own check once it existed, so its own `.arbitre/invariants.toml` finds no violation on its head; the three OSS repositories have no invariants file at all. As specified in v1 the pre-labelling would have produced an empty column and no data for ST-26's coverage status (RG-16.2, AMB-18).
**Fix (folded, RG-ST25-9, archi, T-5)**: the set carries an invariants file per repository (this repository's current file applied retroactively to older heads; probe rules for the others, as the ST-22 trials). Only violations located in changed files are recorded (a repository-wide violation would repeat on every case and say nothing about the PR). T-5 completion asks for at least 8 cases with a violation, reported not blocking if short. `viole` data for ST-26 is therefore thin by construction; recorded in R-3.

### [MINOR] F-7 : The dev binary and the repository's own rules
**Axis**: dogfood. `.arbitre/invariants.toml` is checked on every PR; ST-23 adds a `never_calls` dogfood rule that may forbid `std::process::exit` in `arbitre_diff`, and the binary lives under that crate; floats in the scorer would meet the `values_named` family if it targets ratios.
**Fix (folded, archi)**: `main` returns `ExitCode`; ratios are integers; T-3 runs the dogfood test after adding the binary and records the result.

### [MINOR] F-8 : A guide nobody has tried
**Axis**: Quentin's time. A labelling guide written in the abstract is where the two hours turn into four.
**Fix (folded, T-6)**: three worked examples from real PRs of this repository (dependency bump, module move, typo fix), and the agent applies the guide to two PRs outside the set before PR 1 is opened; ambiguities found become guide text.

### [MINOR] F-9 : Thin categories and no cosmetic case make the numbers unreadable
**Axis**: statistical honesty. With 40 cases a category can hold 2 gold units; `100.0%` of 2 is noise. Without enough cosmetic cases the cosmetic false-alarm count is zero by luck.
**Fix (folded, selection strata, T-7 completion, UX)**: strata minimums at selection; `gold` and `predicted` printed beside every ratio; `unmeasured` listed; T-7 completion states the floor (at least 4 cosmetic cases, 5 gold units per category) and ST-26 says which categories are thin if the floor is missed.

### [MAJOR] F-10 : Measuring the extractor on the code that built it
**Axis**: circularity. This repository's recent merged pull requests include ST-22 to ST-26's own code in `crates/diff/` and the set itself.
**Fix (folded, selection filters)**: no PR touching `crates/diff/` or `eval/` in this repository; freeze date recorded; extending the set later needs a new decision record.

### [MAJOR] F-11 : Four surfaces in M (format, scorer, tools with git, curated data plus guide) with no cut line
**Axis**: scope. About 3 h of agent work; T-4 (git) and T-5 (network, data) are where time disappears.
**Fix (folded, plan "Cut line")**: ordered cuts (gates, next-three lines, external pre-labelling, Lemmy stratum); never-cut list (format, scorer, synthetic set, `status`, guide, split, record); Quentin's floor of 30 cases.

### [MINOR] F-12 : CI-change and path ownership
**Axis**: process. The judge is red on any `.github/` or `scripts/` path; the plan must keep both PRs clear of them and say who labels what.
**Fix (folded, PR split)**: no CI change at all: the synthetic set runs under `cargo test` in the existing `10-st01-tests.sh`; the real set never runs in CI. PR 1 (code, doc), PR 2 (data), PR 3 (his labels) own disjoint paths. `.gitleaksignore`, if needed (R-4), is a root file and not protected.

### [MINOR] F-13 : Anchoring of the labeller
**Axis**: bias. If Quentin sees an extractor's output, or a suggested category per file, his labels drift toward it.
**Fix (folded, guide step 4, no baseline in this story)**: skeletons carry no suggested category; the guide says not to look at any extractor output; a baseline extractor is deliberately not built here (it would also be the first thing to anchor him).

### [MINOR] F-14 : A plan assumption that the code contradicts
**Axis**: facts. Plan v1 and the architecture listed `[[test]]` and `[[bin]]` entries in `crates/diff/Cargo.toml`. That file declares none (the explicit lists are in `crates/cli/Cargo.toml`); `tests/*.rs` and `src/bin/diff-eval.rs` are auto-discovered, and a `tests/fixtures/eval/` directory without `main.rs` is not a test target.
**Fix (folded, archi, plan)**: `Cargo.toml` is not touched; one fewer file in PR 1.

## Checked and found sound
- `tenths = (2000·hit + den) / (2·den)` is half up and exact for `den ≤ 2^20`; `u64` arithmetic everywhere.
- Gate comparison by cross-multiplication has no division; the boundary (equal passes) is a test.
- Units in `BTreeSet`s give determinism without sorting code; a predicted file outside `changed` is a false positive, which is the extractor's fault, not a refusal.
- `labelled = false` files may hold partial work and are parsed but never scored, so resuming mid-case is safe.
- TOML for both labels and predictions: one parser, `toml_edit` already local to the crate, no new dependency (a new one would be a foundation amendment).
